// Usage: cargo run --example scan -- [ROOT]   (default ~/Projects). Read-only.
use std::path::PathBuf;

fn main() {
    let root = std::env::args().nth(1).map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(std::env::var("HOME").unwrap()).join("Projects")
    });
    for e in hotswap_core::scan(&root).expect("scan failed") {
        let g = &e.git;
        let git = if g.is_checkout {
            format!(
                "{} · {} · {}{}",
                g.branch.as_deref().unwrap_or("?"),
                g.last_commit.as_deref().unwrap_or("no commits"),
                if g.dirty { "dirty" } else { "clean" },
                if g.linked_worktree { " · worktree" } else { "" }
            )
        } else {
            "no git".into()
        };
        println!("{:<28} {:<8} {}", e.name, e.shell.as_str(), git);
    }
}
