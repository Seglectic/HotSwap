// Usage: cargo run --example sessions -- [ROOT]. Lists live agent sessions. Read-only.
use std::path::PathBuf;

fn main() {
    let root = std::env::args().nth(1).map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var("HOME").unwrap()).join("Projects"));
    for s in hotswap_core::sessions::list(&root, 3) {
        println!("{} {:<12} {:<8} {:<36} pane {:<4} {}", s.agent, s.kind, s.status,
            format!("{}{}", s.working_in.as_deref().unwrap_or("-"), if s.working_in != s.project { format!(" (started in {})", s.project.as_deref().unwrap_or("-")) } else { String::new() }), s.pane.as_ref().map(|p| p.label.as_str()).unwrap_or("-"),
            s.name.as_deref().unwrap_or(""));
        for f in &s.feed { println!("    {:<6} {}", f.who, f.text.chars().take(110).collect::<String>()); }
    }
}
