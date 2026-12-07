//! SigmaOS-aurweb — AUR RPC server CLI.
//!
//! Serves the AUR RPC v5 interface over the persisted package store
//! (`$XDG_DATA_HOME/sigmaos-aurweb/packages.jsonl`). Packages are managed
//! via the RPC `search`/`info` methods and the store file; an empty store
//! simply yields empty results.

use sigmaos_aurweb::{default_store_path, load_store, serve, AurStore};

fn main() {
    let store_path = default_store_path();
    let store = match load_store(&store_path) {
        Ok(s) => {
            eprintln!(
                "aurweb: loaded {} package(s) from {}",
                s.all().len(),
                store_path.display()
            );
            s
        }
        Err(e) => {
            eprintln!(
                "aurweb: no readable store at {} ({e}); starting empty",
                store_path.display()
            );
            AurStore::new()
        }
    };
    let addr = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "127.0.0.1:8080".into());
    println!("aurweb: serving AUR RPC v5 on http://{}", addr);
    if let Err(e) = serve(store, &addr) {
        eprintln!("aurweb: {e}");
        std::process::exit(1);
    }
}
