//! Integration tests for sigmaos-aurweb.

use sigmaos_aurweb::*;

#[test]
fn test_aur_workflow() {
    let mut p = AurPackage::new("testpkg");
    p.version = "2.0-1".into();
    p.votes = 42;
    p.description = "A test package".into();
    p.maintainers = vec!["Bob <b@b>".into()];

    let info = info_response(&p);
    assert_eq!(info.num_votes, 42);
    assert_eq!(info.maintainer, "Bob <b@b>");

    let s = search_response(&p);
    assert_eq!(s.name, "testpkg");

    let pkgs = vec![p];
    let hits = search_packages(&pkgs, "test");
    assert_eq!(hits.len(), 1);
}

#[test]
fn test_rpc_server_endpoints() {
    let mut store = sigmaos_aurweb::AurStore::new();
    let mut p = sigmaos_aurweb::AurPackage::new("srvpkg");
    p.version = "1.0-1".into();
    p.votes = 3;
    store.add(p);

    let info = sigmaos_aurweb::handle_rpc(&store, "/rpc/v5/info", "arg[]=srvpkg");
    assert!(info.body.contains("srvpkg"));

    let search = sigmaos_aurweb::handle_rpc(&store, "/rpc/v5/search", "arg=srv");
    assert!(search.body.contains("srvpkg"));

    let bad = sigmaos_aurweb::handle_rpc(&store, "/nope", "");
    assert_eq!(bad.status, 400);
}
