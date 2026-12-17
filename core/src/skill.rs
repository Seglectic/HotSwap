//! The `hotswap` agent skill: Hot Swap's conventions for agents (posting back, asking, review),
//! kept in `skills/hotswap/SKILL.md` and installed on request the way this machine shares
//! skills: the file in `~/.agents/skills/hotswap/`, linked from `~/.claude/skills` and
//! `~/.codex/skills`. Installing writes only those; an existing `hotswap` skill that isn't
//! this link is left alone.

use serde::Serialize;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const SOURCE: &str = include_str!("../../skills/hotswap/SKILL.md");
const NAME: &str = "hotswap";

/// The skill with the `hotswap` command's path filled in (the app binary, often not on PATH).
pub fn render(cli: &str) -> String {
    SOURCE.replace("{cli}", cli).replace("{template}", &template_path())
}

const TEMPLATE: &str = include_str!("../../docs/plan-template.md");

/// Hot Swap's plan format, for agents setting up a plan. The text is built into the app and
/// written to `plan-template.md` in the data folder (see `ensure_template`), so it's there
/// for a downloaded release as well as a checkout.
pub fn template_path() -> String {
    crate::store::default_data_dir().join("plan-template.md").display().to_string()
}

/// Write the plan format where `template_path` says, if it isn't already that text.
pub fn ensure_template() -> io::Result<()> {
    let path = PathBuf::from(template_path());
    if fs::read_to_string(&path).is_ok_and(|t| t == TEMPLATE) {
        return Ok(());
    }
    fs::create_dir_all(path.parent().expect("has a parent"))?;
    fs::write(path, TEMPLATE)
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SkillStatus {
    /// Claude Code / Codex will find it.
    pub claude: bool,
    pub codex: bool,
    /// The installed text matches this build (same conventions, same command path).
    pub current: bool,
    pub path: PathBuf,
}

fn shared(home: &Path) -> PathBuf {
    home.join(".agents/skills").join(NAME)
}

fn links(home: &Path) -> [(PathBuf, bool); 2] {
    // Codex only when it's set up on this machine.
    [(home.join(".claude/skills").join(NAME), true), (home.join(".codex/skills").join(NAME), home.join(".codex").is_dir())]
}

fn ours(link: &Path, home: &Path) -> bool {
    matches!((fs::canonicalize(link), fs::canonicalize(shared(home))), (Ok(a), Ok(b)) if a == b)
}

pub fn status(home: &Path, cli: &str) -> SkillStatus {
    let [(claude, _), (codex, _)] = links(home);
    let file = shared(home).join("SKILL.md");
    SkillStatus {
        claude: ours(&claude, home),
        codex: ours(&codex, home),
        current: fs::read_to_string(&file).is_ok_and(|t| t == render(cli)),
        path: file,
    }
}

pub fn install(home: &Path, cli: &str) -> io::Result<SkillStatus> {
    ensure_template()?;
    let dir = shared(home);
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("SKILL.md"), render(cli))?;
    for (link, wanted) in links(home) {
        if !wanted || ours(&link, home) {
            continue;
        }
        if link.symlink_metadata().is_ok() {
            return Err(io::Error::other(format!("{} already exists and isn't Hot Swap's: left as is", link.display())));
        }
        fs::create_dir_all(link.parent().expect("has a parent"))?;
        // Relative, like the other shared skills here: ~/.claude/skills/x -> ../../.agents/skills/x
        #[cfg(unix)]
        std::os::unix::fs::symlink(Path::new("../../.agents/skills").join(NAME), &link)?;
        #[cfg(not(unix))]
        {
            fs::create_dir_all(&link)?;
            fs::write(link.join("SKILL.md"), render(cli))?;
        }
    }
    Ok(status(home, cli))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installs_once_links_both_agents_and_leaves_others_alone() {
        let home = std::env::temp_dir().join("hotswap-tests-skill");
        let _ = fs::remove_dir_all(&home);
        fs::create_dir_all(home.join(".codex")).unwrap();
        assert!(!status(&home, "/x/hotswap").claude);
        let s = install(&home, "/x/hotswap").unwrap();
        assert!(s.claude && s.codex && s.current);
        let text = fs::read_to_string(home.join(".claude/skills/hotswap/SKILL.md")).unwrap();
        assert!(text.contains("\n/x/hotswap log --tried") && !text.contains("{cli}") && text.starts_with("---\nname: hotswap"));
        // A new command path makes it stale until reinstalled; reinstalling is fine.
        assert!(!status(&home, "/y/hotswap").current);
        assert!(install(&home, "/y/hotswap").unwrap().current);
        // Someone else's `hotswap` skill isn't replaced.
        let other = std::env::temp_dir().join("hotswap-tests-skill-other");
        let _ = fs::remove_dir_all(&other);
        fs::create_dir_all(other.join(".claude/skills/hotswap")).unwrap();
        assert!(install(&other, "/x/hotswap").is_err());
    }
}
