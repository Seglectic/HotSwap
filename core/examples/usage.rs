// Usage: cargo run --example usage. Prints Claude and Codex plan usage. Read-only.
fn main() {
    let u = hotswap_core::usage::read_all(&hotswap_core::default_data_dir());
    println!("codex live: {:?}", hotswap_core::usage::codex_live());
    println!("{}", serde_json::to_string_pretty(&u).unwrap());
}
