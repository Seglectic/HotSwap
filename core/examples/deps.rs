//! Read-only probe: which of tmux, git, the agents, Ollama and Python are installed, and the PATH
//! Hot Swap ends up with after `fix_path` (run it with a bare PATH to mimic a desktop launch).
fn main() {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_default();
    println!("PATH before: {}", std::env::var("PATH").unwrap_or_default());
    hotswap_core::deps::fix_path(&home);
    println!("PATH after:  {}", std::env::var("PATH").unwrap_or_default());
    for d in hotswap_core::deps::check(&home).deps {
        println!("{:8} {}", d.id, d.path.map(|p| p.display().to_string()).unwrap_or_else(|| "missing".into()));
    }
}
