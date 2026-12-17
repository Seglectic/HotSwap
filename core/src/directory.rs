//! KDE `.directory` metadata. Reading uses only the `Icon` value of `[Desktop Entry]`; nothing
//! in the file is ever executed. The one write is [`set_icon`]: it changes that single key
//! (the folder colour) and keeps every other line as it was.

use serde::Serialize;
use std::fs;
use std::path::Path;

/// Shell colour for a cartridge. `Neutral` is the fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Shell {
    Neutral,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Grey,
    Brown,
    Magenta,
    Cyan,
}

impl Shell {
    pub fn as_str(self) -> &'static str {
        match self {
            Shell::Neutral => "neutral",
            Shell::Red => "red",
            Shell::Orange => "orange",
            Shell::Yellow => "yellow",
            Shell::Green => "green",
            Shell::Blue => "blue",
            Shell::Violet => "violet",
            Shell::Grey => "grey",
            Shell::Brown => "brown",
            Shell::Magenta => "magenta",
            Shell::Cyan => "cyan",
        }
    }
}

impl Shell {
    pub const ALL: [Shell; 11] = [
        Shell::Neutral, Shell::Red, Shell::Orange, Shell::Yellow, Shell::Green, Shell::Blue,
        Shell::Violet, Shell::Grey, Shell::Brown, Shell::Magenta, Shell::Cyan,
    ];

    /// `red` → `Shell::Red`; `None` for unknown names.
    pub fn from_name(name: &str) -> Option<Shell> {
        Shell::ALL.into_iter().find(|s| s.as_str() == name)
    }
}

/// Map a KDE folder icon name such as `folder-red` to a shell colour.
/// Unknown or missing names map to `Neutral`.
pub fn shell_for_icon(icon: &str) -> Shell {
    match icon.trim() {
        "folder-red" => Shell::Red,
        "folder-orange" => Shell::Orange,
        "folder-yellow" => Shell::Yellow,
        "folder-green" => Shell::Green,
        "folder-blue" => Shell::Blue,
        "folder-violet" | "folder-purple" => Shell::Violet,
        "folder-grey" | "folder-gray" => Shell::Grey,
        "folder-brown" => Shell::Brown,
        "folder-magenta" => Shell::Magenta,
        "folder-cyan" => Shell::Cyan,
        _ => Shell::Neutral,
    }
}

/// KDE icon name for a shell colour: `Red` → `folder-red`. `None` for neutral (no colour).
pub fn icon_for(shell: Shell) -> Option<String> {
    (shell != Shell::Neutral).then(|| format!("folder-{}", shell.as_str()))
}

/// Set (or with `None`, remove) the folder colour in `<dir>/.directory`.
/// Only the `Icon=` key of `[Desktop Entry]` changes; other keys and groups stay. A file that
/// would be left with no keys at all is removed. Returns the new file text (`None` = removed).
pub fn set_icon(dir: &Path, shell: Option<Shell>) -> std::io::Result<Option<String>> {
    let path = dir.join(".directory");
    let old = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let new = with_icon(&old, shell.and_then(icon_for).as_deref());
    let has_keys = new.lines().any(|l| {
        let t = l.trim();
        !t.is_empty() && !t.starts_with('[') && !t.starts_with('#')
    });
    if !has_keys {
        if path.exists() {
            fs::remove_file(&path)?;
        }
        return Ok(None);
    }
    if new != old {
        fs::write(&path, &new)?; // in place, so the file keeps its owner and permissions
    }
    Ok(Some(new))
}

/// `text` with `Icon=` in `[Desktop Entry]` set to `icon`, or removed when `None`.
pub fn with_icon(text: &str, icon: Option<&str>) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut in_entry = false;
    let mut seen_entry = false;
    let mut done = false;
    for raw in text.lines() {
        let t = raw.trim();
        if t.starts_with('[') && t.ends_with(']') {
            // Leaving [Desktop Entry] without an Icon line: add it at the end of the group.
            if in_entry && !done {
                if let Some(i) = icon {
                    while out.last().is_some_and(|l| l.trim().is_empty()) { out.pop(); }
                    out.push(format!("Icon={i}"));
                    out.push(String::new());
                }
                done = true;
            }
            in_entry = t == "[Desktop Entry]";
            seen_entry |= in_entry;
            out.push(raw.to_string());
            continue;
        }
        if in_entry && t.starts_with("Icon=") {
            if !done {
                if let Some(i) = icon {
                    out.push(format!("Icon={i}"));
                }
                done = true;
            }
            continue; // drop the old line (and any duplicates)
        }
        out.push(raw.to_string());
    }
    if !done {
        if let Some(i) = icon {
            if !seen_entry {
                if !out.is_empty() && !out.last().unwrap().trim().is_empty() { out.push(String::new()); }
                out.push("[Desktop Entry]".into());
            } else {
                while out.last().is_some_and(|l| l.trim().is_empty()) { out.pop(); }
            }
            out.push(format!("Icon={i}"));
        }
    }
    let mut s = out.join("\n");
    s.push('\n');
    s
}

/// The `Icon=` value from `[Desktop Entry]` in `<dir>/.directory`, if any.
pub fn icon_in(dir: &Path) -> Option<String> {
    let text = fs::read_to_string(dir.join(".directory")).ok()?;
    parse_icon(&text)
}

/// Parse the `Icon=` key inside the `[Desktop Entry]` group only.
pub fn parse_icon(text: &str) -> Option<String> {
    let mut in_entry = false;
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('[') && line.ends_with(']') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_entry || line.starts_with('#') {
            continue;
        }
        if let Some(value) = line.strip_prefix("Icon=") {
            return Some(value.trim().to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_icon_from_desktop_entry_only() {
        let text = "[Desktop Entry]\nIcon=folder-red\n\n[Other]\nIcon=folder-blue\n";
        assert_eq!(parse_icon(text).as_deref(), Some("folder-red"));
    }

    #[test]
    fn ignores_icon_outside_desktop_entry() {
        let text = "[Other]\nIcon=folder-blue\n";
        assert_eq!(parse_icon(text), None);
    }

    #[test]
    fn with_icon_sets_replaces_and_removes_only_that_key() {
        assert_eq!(with_icon("", Some("folder-blue")), "[Desktop Entry]\nIcon=folder-blue\n");
        let kde = "[Desktop Entry]\nIcon=folder-red\n\n[Settings]\nHiddenFilesShown=true\n";
        assert_eq!(with_icon(kde, Some("folder-green")), "[Desktop Entry]\nIcon=folder-green\n\n[Settings]\nHiddenFilesShown=true\n");
        assert_eq!(with_icon(kde, None), "[Desktop Entry]\n\n[Settings]\nHiddenFilesShown=true\n");
        let no_icon = "[Dolphin]\nViewMode=1\n\n[Desktop Entry]\nComment=x\n\n[Other]\nA=1\n";
        assert_eq!(with_icon(no_icon, Some("folder-cyan")), "[Dolphin]\nViewMode=1\n\n[Desktop Entry]\nComment=x\nIcon=folder-cyan\n\n[Other]\nA=1\n");
        assert_eq!(with_icon("[Dolphin]\nViewMode=1\n", Some("folder-red")), "[Dolphin]\nViewMode=1\n\n[Desktop Entry]\nIcon=folder-red\n");
        // The colour reads back the same way it was written.
        assert_eq!(parse_icon(&with_icon(no_icon, Some("folder-cyan"))).as_deref(), Some("folder-cyan"));
    }

    #[test]
    fn set_icon_creates_and_removes_the_file() {
        let dir = std::env::temp_dir().join("hotswap-tests-directory");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        set_icon(&dir, Some(Shell::Blue)).unwrap();
        assert_eq!(icon_in(&dir).as_deref(), Some("folder-blue"));
        set_icon(&dir, None).unwrap();
        assert!(!dir.join(".directory").exists(), "nothing left but the group header");
        fs::write(dir.join(".directory"), "[Desktop Entry]\nIcon=folder-red\n[Dolphin]\nViewMode=1\n").unwrap();
        set_icon(&dir, None).unwrap();
        assert!(fs::read_to_string(dir.join(".directory")).unwrap().contains("ViewMode=1"));
    }

    #[test]
    fn unknown_icon_is_neutral() {
        assert_eq!(shell_for_icon("folder-red"), Shell::Red);
        assert_eq!(shell_for_icon("folder-mystery"), Shell::Neutral);
        assert_eq!(shell_for_icon(""), Shell::Neutral);
    }
}
