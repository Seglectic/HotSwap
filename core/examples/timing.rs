// Times the core calls the app makes (twice each: cold, then cached). Read-only.
use std::time::Instant;
fn main() {
    let root = std::path::PathBuf::from(std::env::var("HOME").unwrap()).join("Projects");
    let tmp = std::env::temp_dir().join("hotswap-timing");
    let mut store = hotswap_core::Store::open(&tmp).unwrap();
    let t = Instant::now(); let n = hotswap_core::build_board(&mut store, &root).unwrap().len();
    println!("build_board ({n} cards): {:?}", t.elapsed());
    for _ in 0..2 {
        let t = Instant::now(); let s = hotswap_core::sessions::list(&root, 12); println!("sessions::list ({}): {:?}", s.len(), t.elapsed());
        let t = Instant::now(); hotswap_core::usage::read_all(&tmp); println!("usage::read_all: {:?}", t.elapsed());
    }
}
