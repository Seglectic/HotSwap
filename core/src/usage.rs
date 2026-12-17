//! Plan usage (5-hour and weekly windows).
//! - Claude: as last reported by Claude Code to the Hot Swap status line
//!   (`tools/statusline.py` writes `usage.json` in the data dir).
//! - Codex: asked live (`codex app-server`, `account/rateLimits/read`; no session is
//!   started). If that fails, the newest `rate_limits` snapshot in its session logs
//!   (`~/.codex/sessions/YYYY/MM/DD/rollout-*.jsonl`, `token_count` events).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// How often Codex is asked again, and how long it gets to answer.
const LIVE_EVERY: Duration = Duration::from_secs(60);
const LIVE_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Window {
    /// 0–100, share of the window's limit used.
    pub used_percentage: f64,
    /// Unix seconds when the window resets.
    pub resets_at: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Usage {
    pub five_hour: Option<Window>,
    pub seven_day: Option<Window>,
    /// Unix seconds when Claude Code last reported these numbers.
    pub updated_at: i64,
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

impl Usage {
    /// Windows whose reset time has passed are back to 0% used (with an unknown next reset).
    pub fn settled(mut self, now: i64) -> Usage {
        for w in [&mut self.five_hour, &mut self.seven_day].into_iter().flatten() {
            if w.resets_at > 0 && w.resets_at <= now {
                w.used_percentage = 0.0;
                w.resets_at = 0;
            }
        }
        self
    }
}

/// Both agents' usage, for the meters.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct AllUsage {
    pub claude: Option<Usage>,
    pub codex: Option<Usage>,
}

pub fn read_all(data_dir: &Path) -> AllUsage {
    AllUsage { claude: read(data_dir), codex: codex() }
}

fn codex_home() -> Option<PathBuf> {
    std::env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".codex")))
}

/// The most recently written rollout files, newest first. By modification time, not by the
/// dated folders: a resumed session keeps appending to the file from the day it began.
fn recent_rollouts(limit: usize) -> Vec<PathBuf> {
    fn walk(dir: &Path, depth: u8, out: &mut Vec<(SystemTime, PathBuf)>) {
        for e in fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = e.path();
            if path.is_dir() && depth > 0 {
                walk(&path, depth - 1, out);
            } else if path.extension().is_some_and(|x| x == "jsonl") {
                if let Ok(t) = e.metadata().and_then(|m| m.modified()) {
                    out.push((t, path));
                }
            }
        }
    }
    let mut out = Vec::new();
    if let Some(home) = codex_home() {
        walk(&home.join("sessions"), 3, &mut out);
    }
    out.sort();
    out.into_iter().rev().take(limit).map(|(_, p)| p).collect()
}

/// A Codex `rate_limits` object → windows matched by length (300 min, 10080 min).
/// Takes both spellings: snake_case from the logs, camelCase from the app-server.
pub fn parse_codex_limits(v: &Value) -> Option<(Option<Window>, Option<Window>)> {
    let mut five = None;
    let mut week = None;
    for key in ["primary", "secondary"] {
        let Some(w) = v.get(key) else { continue };
        let field = |a: &str, b: &str| w.get(a).or_else(|| w.get(b));
        let (Some(used), Some(mins)) = (field("used_percent", "usedPercent").and_then(Value::as_f64), field("window_minutes", "windowDurationMins").and_then(Value::as_i64)) else { continue };
        let win = Window { used_percentage: used, resets_at: field("resets_at", "resetsAt").and_then(Value::as_i64).unwrap_or(0) };
        match mins {
            m if m <= 360 => five = Some(win),
            m if m >= 7 * 24 * 60 - 60 => week = Some(win),
            _ => {}
        }
    }
    (five.is_some() || week.is_some()).then_some((five, week))
}

/// Ask Codex what the account has used. Takes about a second, so not for the UI thread.
pub fn codex_live() -> Option<Usage> {
    let mut child = Command::new("codex")
        .arg("app-server")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let reply = ask_rate_limits(&mut child);
    let _ = child.kill();
    let _ = child.wait();
    let (five, week) = parse_codex_limits(reply?.pointer("/result/rateLimits")?)?;
    Some(Usage { five_hour: five, seven_day: week, updated_at: now() })
}

/// The app-server's JSON-RPC over stdio: initialize, then one read.
fn ask_rate_limits(child: &mut std::process::Child) -> Option<Value> {
    let mut stdin = child.stdin.take()?;
    let stdout = child.stdout.take()?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    let deadline = Instant::now() + LIVE_TIMEOUT;
    let reply = |id: i64| loop {
        let line = rx.recv_timeout(deadline.saturating_duration_since(Instant::now())).ok()?;
        let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
        if v.get("id").and_then(Value::as_i64) == Some(id) {
            return Some(v);
        }
    };
    writeln!(stdin, r#"{{"id":1,"method":"initialize","params":{{"clientInfo":{{"name":"hotswap","title":"Hot Swap","version":"0.1.0"}}}}}}"#).ok()?;
    reply(1)?;
    writeln!(stdin, r#"{{"method":"initialized"}}"#).ok()?;
    writeln!(stdin, r#"{{"id":2,"method":"account/rateLimits/read"}}"#).ok()?;
    reply(2)
}

/// The last live answer, refreshed in the background so callers never wait on it.
fn codex_cached_live() -> Option<Usage> {
    static LIVE: Mutex<(Option<Instant>, Option<Usage>)> = Mutex::new((None, None));
    let mut live = LIVE.lock().ok()?;
    if live.0.is_none_or(|asked| asked.elapsed() >= LIVE_EVERY) {
        live.0 = Some(Instant::now());
        std::thread::spawn(|| {
            if let Some(u) = codex_live() {
                if let Ok(mut live) = LIVE.lock() {
                    live.1 = Some(u);
                }
            }
        });
    }
    live.1.clone()
}

/// Codex usage: the live answer or the newest logged snapshot, whichever is more recent.
pub fn codex() -> Option<Usage> {
    let live = codex_cached_live().map(|u| u.settled(now()));
    let logged = codex_logged();
    match (live, logged) {
        (Some(a), Some(b)) => Some(if a.updated_at >= b.updated_at { a } else { b }),
        (a, b) => a.or(b),
    }
}

/// Newest logged snapshot, or `None` if Codex hasn't logged one. Cached until the newest
/// rollout file changes.
fn codex_logged() -> Option<Usage> {
    use std::sync::OnceLock;
    type Key = (PathBuf, u64, Option<std::time::SystemTime>);
    static CACHE: OnceLock<Mutex<Option<(Key, Option<Usage>)>>> = OnceLock::new();
    let newest = recent_rollouts(1).into_iter().next()?;
    let meta = fs::metadata(&newest).ok()?;
    let key: Key = (newest, meta.len(), meta.modified().ok());
    let cache = CACHE.get_or_init(Default::default);
    if let Some((k, u)) = cache.lock().ok()?.as_ref() {
        if *k == key {
            return u.clone().map(|u| u.settled(now()));
        }
    }
    let u = codex_uncached();
    *cache.lock().ok()? = Some((key, u.clone()));
    u
}

fn codex_uncached() -> Option<Usage> {
    for path in recent_rollouts(8) {
        let Ok(mut f) = fs::File::open(&path) else { continue };
        let len = f.metadata().map(|m| m.len()).unwrap_or(0);
        let _ = f.seek(SeekFrom::Start(len.saturating_sub(512 * 1024)));
        let mut buf = Vec::new();
        if f.read_to_end(&mut buf).is_err() {
            continue;
        }
        let text = String::from_utf8_lossy(&buf);
        for line in text.lines().rev().filter(|l| l.contains("\"rate_limits\"")) {
            let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
            let Some(rl) = v.pointer("/payload/rate_limits").or_else(|| v.pointer("/payload/info/rate_limits")).or_else(|| v.get("rate_limits")) else { continue };
            if let Some((five, week)) = parse_codex_limits(rl) {
                let updated_at = fs::metadata(&path)
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);
                return Some(Usage { five_hour: five, seven_day: week, updated_at }.settled(now()));
            }
        }
    }
    None
}

/// `None` until the status line has written something.
pub fn read(data_dir: &Path) -> Option<Usage> {
    let text = std::fs::read_to_string(data_dir.join("usage.json")).ok()?;
    let u: Usage = serde_json::from_str(&text).ok()?;
    Some(u.settled(now()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_resets_expired_windows() {
        let dir = std::env::temp_dir().join("hotswap-tests-usage");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(read(&dir), None);
        std::fs::write(dir.join("usage.json"), r#"{"five_hour":{"used_percentage":23.5,"resets_at":100},"seven_day":{"used_percentage":41.2,"resets_at":99999999999},"updated_at":50}"#).unwrap();
        let u = read(&dir).unwrap();
        assert_eq!(u.five_hour, Some(Window { used_percentage: 0.0, resets_at: 0 }), "past its reset");
        assert_eq!(u.seven_day.unwrap().used_percentage, 41.2);
        std::fs::write(dir.join("usage.json"), r#"{"five_hour":null,"updated_at":1}"#).unwrap();
        assert_eq!(read(&dir).unwrap().five_hour, None);
    }

    #[test]
    fn codex_windows_matched_by_length() {
        let v: Value = serde_json::from_str(r#"{"limit_id":"codex","primary":{"used_percent":22.0,"window_minutes":300,"resets_at":5},"secondary":{"used_percent":11.0,"window_minutes":10080,"resets_at":9}}"#).unwrap();
        let (five, week) = parse_codex_limits(&v).unwrap();
        assert_eq!(five, Some(Window { used_percentage: 22.0, resets_at: 5 }));
        assert_eq!(week, Some(Window { used_percentage: 11.0, resets_at: 9 }));
        assert!(parse_codex_limits(&serde_json::json!({"credits": {}})).is_none());
        let live = serde_json::json!({"primary": {"usedPercent": 3, "windowDurationMins": 300, "resetsAt": 7}, "secondary": null});
        assert_eq!(parse_codex_limits(&live).unwrap().0, Some(Window { used_percentage: 3.0, resets_at: 7 }));
    }
}
