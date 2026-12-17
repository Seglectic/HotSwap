// Usage: cargo run --example records -- [ROOT]. Prints what the adapters read per project. Read-only.
use std::path::PathBuf;

fn main() {
    let root = std::env::args().nth(1).map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var("HOME").unwrap()).join("Projects"));
    for e in hotswap_core::scan(&root).expect("scan failed") {
        let r = hotswap_core::records::read(&e.path);
        if r.sources.is_empty() { continue; }
        let open = r.items.iter().filter(|i| i.status.is_open()).count();
        let short = |s: &str| s.chars().take(46).collect::<String>();
        println!("{:<20} {} items {:>3}/{:<3} phase: {:<48} log {:>2} dec {:>2} next: {}",
            e.name, if r.template { "T" } else { " " }, open, r.items.len(),
            short(r.active_phase.as_deref().unwrap_or("-")), r.log.len(), r.decisions.len(),
            short(&r.suggested_next().unwrap_or_default()));
        println!("{:<22} {}", "", r.description.as_deref().unwrap_or("(no description)").chars().take(150).collect::<String>());
    }
}
