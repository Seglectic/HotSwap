//! Project Check: read-only git state for one project folder.
//!
//! Uses only git's documented read commands. It never fetches, runs project code,
//! or writes to the checkout. A folder only counts as a checkout when git's own
//! top-level directory is that folder, so a non-git folder never inherits a parent's state.

use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct GitState {
    /// False = not a git checkout root (no git, or nested inside another repo).
    pub is_checkout: bool,
    pub branch: Option<String>,
    /// Commit date of HEAD, `YYYY-MM-DD`.
    pub last_commit: Option<String>,
    pub dirty: bool,
    /// Dirty, but only under `plan/`: Hot Swap's own plan writes (cards, statuses, phases)
    /// rather than work waiting to be committed (D48).
    pub plan_only: bool,
    /// Linked worktree (`.git` is a pointer file).
    pub linked_worktree: bool,
}

pub(crate) fn git(dir: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim_end().to_string())
}

fn same_path(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

/// HEAD's full hash, if `dir` is a checkout root with at least one commit.
pub fn head(dir: &Path) -> Option<String> {
    let top = git(dir, &["rev-parse", "--show-toplevel"])?;
    if !same_path(Path::new(&top), dir) {
        return None;
    }
    git(dir, &["rev-parse", "--verify", "-q", "HEAD"]).filter(|h| !h.is_empty())
}

const MAX_LISTED: usize = 40;

/// What a run would start from: shown before Start (D4) so the user knows the base commit and
/// what isn't committed yet. The agent works in the checkout, so uncommitted files mix with its
/// changes; a worktree (Squad, 0013) starts from `head` and won't have them at all.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Base {
    pub branch: Option<String>,
    /// Full and short hash of HEAD.
    pub head: String,
    pub short: String,
    pub subject: String,
    /// Commit date, `YYYY-MM-DD`.
    pub date: String,
    /// Uncommitted changes as `git status --porcelain` lines, at most 40.
    pub uncommitted: Vec<String>,
    /// How many there are in all.
    pub uncommitted_total: usize,
}

/// The path in a `git status --porcelain` line (`XY path`, or `XY old -> new` for a rename).
pub fn porcelain_path(line: &str) -> &str {
    let p = line.get(3..).unwrap_or("");
    p.rsplit_once(" -> ").map_or(p, |(_, new)| new)
}

/// Paths with uncommitted changes (tracked or untracked), if `dir` is a checkout root.
pub fn uncommitted_paths(dir: &Path) -> Vec<String> {
    if head(dir).is_none() {
        return Vec::new();
    }
    git(dir, &["status", "--porcelain"]).unwrap_or_default().lines().map(|l| porcelain_path(l).to_string()).collect()
}

/// The base a run would start from. None if `dir` isn't a checkout root with a commit.
pub fn base(dir: &Path) -> Option<Base> {
    let head = head(dir)?;
    let log = git(dir, &["log", "-1", "--format=%h%x00%cs%x00%s"])?;
    let mut parts = log.splitn(3, '\0');
    let (short, date, subject) = (parts.next()?.to_string(), parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("").to_string());
    let branch = git(dir, &["branch", "--show-current"]).filter(|b| !b.is_empty());
    let all: Vec<String> = git(dir, &["status", "--porcelain"]).unwrap_or_default().lines().map(str::to_string).collect();
    let total = all.len();
    Some(Base { branch, head, short, subject, date, uncommitted: all.into_iter().take(MAX_LISTED).collect(), uncommitted_total: total })
}

/// The path a `git status --porcelain=v2` entry is about (the new one for a rename).
fn changed_path(line: &str) -> Option<&str> {
    let fields = match line.as_bytes().first()? {
        b'1' => 9,
        b'2' => 10,
        b'u' => 11,
        b'?' | b'!' => 2,
        _ => return None,
    };
    let path = line.splitn(fields, ' ').nth(fields - 1)?;
    Some(path.split('\t').next().unwrap_or(path))
}

/// Check one project folder. Returns the default (not a checkout) if git is absent.
pub fn check(dir: &Path) -> GitState {
    let mut state = GitState::default();

    let top = match git(dir, &["rev-parse", "--show-toplevel"]) {
        Some(t) => PathBuf::from(t),
        None => return state,
    };
    if !same_path(&top, dir) {
        return state; // inside a parent repo: not this folder's checkout
    }
    state.is_checkout = true;
    state.linked_worktree = dir.join(".git").is_file();

    if let Some(status) = git(dir, &["status", "--porcelain=v2", "--branch"]) {
        let mut plan_only = true;
        for line in status.lines() {
            if let Some(head) = line.strip_prefix("# branch.head ") {
                state.branch = Some(head.to_string());
            } else if !line.starts_with('#') && !line.is_empty() {
                state.dirty = true;
                plan_only &= changed_path(line).is_some_and(|p| p.starts_with("plan/"));
            }
        }
        state.plan_only = state.dirty && plan_only;
    }

    // No commits yet: `log` fails, so last_commit stays None.
    state.last_commit = git(dir, &["log", "-1", "--format=%cs"]).filter(|s| !s.is_empty());

    state
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command as Cmd;

    fn tmp(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join("hotswap-tests-check").join(name);
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    fn run(dir: &Path, args: &[&str]) {
        let ok = Cmd::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@t")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@t")
            .status()
            .unwrap()
            .success();
        assert!(ok, "git {args:?} failed");
    }

    #[test]
    fn folder_without_git_is_not_a_checkout() {
        let d = tmp("plain");
        let s = check(&d);
        assert!(!s.is_checkout);
        assert_eq!(s, GitState::default());
    }

    #[test]
    fn regular_repo_reports_branch_commit_and_dirty() {
        let d = tmp("regular");
        run(&d, &["init", "-q", "-b", "main"]);
        fs::write(d.join("a.txt"), "a").unwrap();
        run(&d, &["add", "."]);
        run(&d, &["commit", "-q", "-m", "init"]);
        let clean = check(&d);
        assert!(clean.is_checkout);
        assert_eq!(clean.branch.as_deref(), Some("main"));
        assert!(clean.last_commit.is_some());
        assert!(!clean.dirty);
        fs::write(d.join("a.txt"), "changed").unwrap();
        assert!(check(&d).dirty);
        assert!(!check(&d).plan_only);
        // Only plan files changed (Hot Swap's own writes): dirty, but plan_only.
        run(&d, &["checkout", "-q", "a.txt"]);
        fs::create_dir_all(d.join("plan")).unwrap();
        fs::write(d.join("plan/PLAN.md"), "- [ ] A1 x").unwrap();
        let plan = check(&d);
        assert!(plan.dirty && plan.plan_only);
        run(&d, &["add", "."]);
        run(&d, &["commit", "-q", "-m", "plan"]);
        fs::write(d.join("plan/PLAN.md"), "- [x] A1 x").unwrap();
        assert!(check(&d).plan_only, "a modified (not new) plan file");
    }

    #[test]
    fn nested_folder_does_not_inherit_parent_repo() {
        let parent = tmp("parent");
        run(&parent, &["init", "-q", "-b", "main"]);
        fs::write(parent.join("x"), "x").unwrap();
        run(&parent, &["add", "."]);
        run(&parent, &["commit", "-q", "-m", "p"]);
        let child = parent.join("child");
        fs::create_dir_all(&child).unwrap();
        assert!(!check(&child).is_checkout);
    }

    #[test]
    fn linked_worktree_is_a_checkout() {
        let d = tmp("wt-main");
        run(&d, &["init", "-q", "-b", "main"]);
        fs::write(d.join("a"), "a").unwrap();
        run(&d, &["add", "."]);
        run(&d, &["commit", "-q", "-m", "init"]);
        let wt = std::env::temp_dir().join("hotswap-tests-wt-linked");
        let _ = fs::remove_dir_all(&wt);
        run(&d, &["worktree", "add", "-q", "-b", "feature", wt.to_str().unwrap()]);
        let s = check(&wt);
        assert!(s.is_checkout);
        assert!(s.linked_worktree);
        assert_eq!(s.branch.as_deref(), Some("feature"));
    }

    #[test]
    fn base_lists_head_and_uncommitted_files() {
        let dir = tmp("base");
        assert_eq!(base(&dir), None, "not a checkout");
        let g = |args: &[&str]| assert!(Cmd::new("git").arg("-C").arg(&dir).args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"]).args(args).status().unwrap().success());
        g(&["init", "-q", "-b", "main"]);
        assert_eq!(base(&dir), None, "no commits yet");
        fs::write(dir.join("a"), "1").unwrap();
        g(&["add", "a"]);
        g(&["commit", "-qm", "first commit"]);
        let b = base(&dir).unwrap();
        assert_eq!((b.branch.as_deref(), b.subject.as_str(), b.uncommitted_total), (Some("main"), "first commit", 0));
        assert!(b.head.starts_with(&b.short) && b.date.len() == 10);
        fs::write(dir.join("a"), "2").unwrap();
        fs::write(dir.join("new file"), "x").unwrap();
        g(&["mv", "a", "b"]);
        let b = base(&dir).unwrap();
        assert_eq!(b.uncommitted_total, 2);
        let mut paths = uncommitted_paths(&dir);
        paths.sort();
        assert_eq!(paths, ["\"new file\"", "b"]);
        assert_eq!(porcelain_path("R  a -> b"), "b");
    }
}
