//! Scan a projects root: every immediate child directory becomes a board entry.
//! Loose files are ignored. Nothing is scanned recursively, except the Sandbox case: a child
//! folder named `sandbox` (any case) also lists its own immediate subfolders, as mini
//! projects named `Sandbox/<sub>`, so ids, paths (`root.join(name)`) and runs work unchanged.

use std::fs;
use std::path::{Path, PathBuf};

use crate::check::{check, GitState};
use crate::directory::{icon_in, shell_for_icon, Shell};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Folder name; also the stable key on this machine.
    pub name: String,
    pub path: PathBuf,
    pub shell: Shell,
    /// Raw `Icon=` value, kept so unknown colours can be shown or fixed.
    pub icon: Option<String>,
    pub git: GitState,
    /// The Sandbox case folder itself.
    pub case: bool,
    /// For a mini project, the case folder it sits in (e.g. `Sandbox`).
    pub group: Option<String>,
}

/// Whether a top-level folder name is the Sandbox case.
pub fn is_sandbox(name: &str) -> bool {
    name.eq_ignore_ascii_case("sandbox")
}

fn child_dirs(dir: &Path) -> std::io::Result<Vec<(String, PathBuf)>> {
    let mut dirs = Vec::new();
    for item in fs::read_dir(dir)? {
        let item = item?;
        let name = item.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        // `metadata` follows symlinks, so a symlinked project folder still counts.
        if fs::metadata(item.path()).map(|m| m.is_dir()).unwrap_or(false) {
            dirs.push((name, item.path()));
        }
    }
    Ok(dirs)
}

/// Immediate child directories of `root`, sorted by name (case-insensitive).
/// Hidden (dot) folders are skipped. The Sandbox case's subfolders follow, as `Sandbox/<sub>`.
pub fn scan(root: &Path) -> std::io::Result<Vec<Entry>> {
    let mut dirs: Vec<(String, PathBuf, Option<String>)> = Vec::new();
    for (name, path) in child_dirs(root)? {
        if is_sandbox(&name) {
            for (sub, p) in child_dirs(&path).unwrap_or_default() {
                dirs.push((format!("{name}/{sub}"), p, Some(name.clone())));
            }
        }
        dirs.push((name, path, None));
    }
    // Git checks are independent and some repos are large: run them in parallel.
    let mut out: Vec<Entry> = std::thread::scope(|s| {
        let handles: Vec<_> = dirs
            .into_iter()
            .map(|(name, path, group)| {
                s.spawn(move || {
                    let icon = icon_in(&path);
                    let shell = icon.as_deref().map(shell_for_icon).unwrap_or(Shell::Neutral);
                    let case = group.is_none() && is_sandbox(&name);
                    Entry { git: check(&path), name, path, shell, icon, case, group }
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().expect("scan thread panicked")).collect()
    });
    out.sort_by_key(|e| e.name.to_lowercase());
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join("hotswap-tests-scan").join(name);
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn lists_dirs_skips_files_and_hidden_and_colours_from_directory() {
        let root = tmp("mixed");
        fs::create_dir_all(root.join("alpha")).unwrap();
        fs::create_dir_all(root.join("beta")).unwrap();
        fs::create_dir_all(root.join(".hidden")).unwrap();
        fs::write(root.join("loose.tar.gz"), "x").unwrap();
        fs::write(root.join("beta").join(".directory"), "[Desktop Entry]\nIcon=folder-red\n").unwrap();

        let entries = scan(&root).unwrap();
        let names: Vec<_> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["alpha", "beta"]);
        assert_eq!(entries[0].shell, Shell::Neutral);
        assert_eq!(entries[1].shell, Shell::Red);
        assert_eq!(entries[1].icon.as_deref(), Some("folder-red"));
        assert!(!entries[0].git.is_checkout);
    }

    #[test]
    fn sandbox_subfolders_are_mini_projects() {
        let root = tmp("sandbox");
        fs::create_dir_all(root.join("Sandbox/toy")).unwrap();
        fs::create_dir_all(root.join("Sandbox/.junk")).unwrap();
        fs::write(root.join("Sandbox/notes.txt"), "x").unwrap();
        fs::create_dir_all(root.join("alpha/inner")).unwrap();
        let entries = scan(&root).unwrap();
        let names: Vec<_> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["alpha", "Sandbox", "Sandbox/toy"]);
        assert!(entries[1].case && entries[1].group.is_none());
        assert_eq!(entries[2].group.as_deref(), Some("Sandbox"));
        assert_eq!(entries[2].path, root.join("Sandbox/toy"));
        assert!(!entries[0].case);
    }
}
