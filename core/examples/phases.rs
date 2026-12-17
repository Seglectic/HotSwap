// Usage: cargo run --example phases -- <project dir>. Lists phases and items as Hot Swap reads them.
fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("project dir"));
    let r = hotswap_core::records::read(&dir);
    for p in &r.phases { println!("{} {} ({} open, {} done)", if p.active { "●" } else { " " }, p.name, p.open, p.done); }
    for i in r.items.iter().filter(|i| i.id.starts_with('U')) { println!("  {:?} {} [{}]", i.status, i.id, i.phase.as_deref().unwrap_or("-")); }
}
