//! SigmaOS-aurweb — AUR RPC server CLI.

use sigmaos_aurweb::{serve, AurPackage, AurStore};

fn main() {
    let mut store = AurStore::new();
    // Demo package so the server has data.
    let mut p = AurPackage::new("linux-cachyos");
    p.version = "6.1-1".into();
    p.description = "CachyOS kernel".into();
    p.votes = 100;
    p.maintainers = vec!["Alice <a@b>".into()];
    store.add(p);
    let addr = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "127.0.0.1:8080".into());
    println!("aurweb: serving AUR RPC v5 on http://{}", addr);
    if let Err(e) = serve(store, &addr) {
        eprintln!("aurweb: {e}");
        std::process::exit(1);
    }
}
