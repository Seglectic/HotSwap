//! Messages from Hot Swap to running agent sessions (layer 2).
//!
//! Hot Swap appends to `<data>/inbox/<session_id>.jsonl`. The Claude Code hook
//! `tools/inbox_hook.py` claims that file when the session next stops or uses a tool (or with
//! your next prompt) and logs each delivery to `<data>/delivered.jsonl`.

use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    /// UTC, `YYYY-MM-DDTHH:MM:SSZ`.
    pub at: String,
    pub text: String,
}

/// A message as the UI shows it: waiting in the inbox, or delivered (and how).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MessageStatus {
    pub id: String,
    pub text: String,
    pub sent_at: String,
    /// `None` while waiting.
    pub delivered_at: Option<String>,
    /// `Stop`, `PostToolUse`, `UserPromptSubmit` (hook) or `tmux` (typed into the pane).
    pub via: Option<String>,
}

/// Session ids are UUIDs; anything else is refused so it can't name another path.
pub fn valid_session_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 100 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn inbox_path(data_dir: &Path, session_id: &str) -> PathBuf {
    data_dir.join("inbox").join(format!("{session_id}.jsonl"))
}

fn check(session_id: &str) -> io::Result<()> {
    if valid_session_id(session_id) {
        Ok(())
    } else {
        Err(io::Error::new(io::ErrorKind::InvalidInput, "not a session id"))
    }
}

/// A new message with an id and the current time. Empty text is refused.
pub fn compose(text: &str) -> io::Result<Message> {
    let text = text.trim();
    if text.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "empty message"));
    }
    Ok(Message { id: uuid::Uuid::new_v4().to_string(), at: crate::store::now_utc(), text: text.to_string() })
}

/// Queue a message for a session. Returns it with its id and time.
pub fn send(data_dir: &Path, session_id: &str, text: &str) -> io::Result<Message> {
    check(session_id)?;
    let msg = compose(text)?;
    let path = inbox_path(data_dir, session_id);
    fs::create_dir_all(path.parent().unwrap())?;
    let mut f = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(f, "{}", serde_json::to_string(&msg).map_err(io::Error::other)?)?;
    Ok(msg)
}

/// Record a message delivered another way (typed into the session's tmux pane).
pub fn log_delivered(data_dir: &Path, session_id: &str, msg: &Message, via: &str) -> io::Result<()> {
    check(session_id)?;
    fs::create_dir_all(data_dir)?;
    let rec = serde_json::json!({
        "id": msg.id, "session_id": session_id, "text": msg.text,
        "sent_at": msg.at, "delivered_at": crate::store::now_utc(), "via": via,
    });
    let mut f = OpenOptions::new().create(true).append(true).open(data_dir.join("delivered.jsonl"))?;
    writeln!(f, "{rec}")
}

/// Still waiting in the inbox, oldest first.
pub fn pending(data_dir: &Path, session_id: &str) -> Vec<Message> {
    if !valid_session_id(session_id) {
        return Vec::new();
    }
    fs::read_to_string(inbox_path(data_dir, session_id))
        .map(|t| t.lines().filter_map(|l| serde_json::from_str(l).ok()).collect())
        .unwrap_or_default()
}

/// Pending messages plus the latest `delivered` deliveries for a session, oldest first.
pub fn status(data_dir: &Path, session_id: &str, delivered: usize) -> Vec<MessageStatus> {
    #[derive(Deserialize)]
    struct Rec {
        id: Option<String>,
        session_id: String,
        text: Option<String>,
        sent_at: Option<String>,
        delivered_at: Option<String>,
        via: Option<String>,
    }
    let mut done: Vec<MessageStatus> = fs::read_to_string(data_dir.join("delivered.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Rec>(l).ok())
        .filter(|r| r.session_id == session_id)
        .map(|r| MessageStatus {
            id: r.id.unwrap_or_default(),
            text: r.text.unwrap_or_default(),
            sent_at: r.sent_at.unwrap_or_default(),
            delivered_at: r.delivered_at,
            via: r.via,
        })
        .collect();
    let skip = done.len().saturating_sub(delivered);
    let mut out = done.split_off(skip);
    out.extend(pending(data_dir, session_id).into_iter().map(|m| MessageStatus {
        id: m.id, text: m.text, sent_at: m.at, delivered_at: None, via: None,
    }));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn send_pending_and_status() {
        let dir = std::env::temp_dir().join("hotswap-tests-inbox");
        let _ = fs::remove_dir_all(&dir);
        let sid = "09855dae-841d-4da5-a7df-dc5cd7523cd4";
        assert!(send(&dir, "../../etc/passwd", "x").is_err());
        assert!(send(&dir, sid, "   ").is_err());
        let a = send(&dir, sid, "first").unwrap();
        let b = send(&dir, sid, "second").unwrap();
        assert_eq!(pending(&dir, sid), vec![a.clone(), b.clone()]);
        // The hook claims the file and logs deliveries; tmux deliveries are logged by Hot Swap.
        fs::remove_file(dir.join("inbox").join(format!("{sid}.jsonl"))).unwrap();
        log_delivered(&dir, sid, &a, "Stop").unwrap();
        let c = send(&dir, sid, "third").unwrap();
        let st = status(&dir, sid, 5);
        assert_eq!(st.len(), 2);
        assert_eq!((st[0].text.as_str(), st[0].via.as_deref()), ("first", Some("Stop")));
        assert_eq!((st[1].id.as_str(), st[1].delivered_at.is_none()), (c.id.as_str(), true));
        assert!(status(&dir, "other-session", 5).is_empty());
    }
}
