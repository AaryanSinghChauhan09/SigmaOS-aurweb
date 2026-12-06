//! Minimal AUR RPC v5 HTTP server.
//!
//! Upstream aurweb serves `/rpc/v5/{info,search,multiinfo}` returning
//! JSON. This port implements a dependency-free HTTP/1.1 server over
//! `std::net::TcpListener` serving the same JSON envelope from an
//! in-memory package store.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpListener;

use crate::package::AurPackage;
use crate::rpc::{info_response, search_packages, search_response};

/// In-memory AUR store.
#[derive(Debug, Default)]
pub struct AurStore {
    /// Packages by name.
    pub packages: BTreeMap<String, AurPackage>,
}

impl AurStore {
    /// New empty store.
    pub fn new() -> Self {
        Self::default()
    }
    /// Add a package.
    pub fn add(&mut self, pkg: AurPackage) {
        self.packages.insert(pkg.name.clone(), pkg);
    }
    /// All packages as slice refs.
    pub fn all(&self) -> Vec<&AurPackage> {
        self.packages.values().collect()
    }
    /// Lookup by name.
    pub fn get(&self, name: &str) -> Option<&AurPackage> {
        self.packages.get(name)
    }
}

/// RPC v5 JSON response envelope.
#[derive(Debug)]
pub struct RpcResponse {
    /// JSON body.
    pub body: String,
    /// HTTP status.
    pub status: u16,
}

/// Handle an RPC v5 request: `(method, path, query_args)`.
///
/// `args` is a map of query params (multi-valued flattened).
pub fn handle_rpc(store: &AurStore, method: &str, query: &str) -> RpcResponse {
    let params = parse_query(query);
    let op = path_op(method);
    match op {
        RpcOp::Info => {
            let names = params.get("arg[]").cloned().unwrap_or_default();
            let mut results = Vec::new();
            for n in names {
                if let Some(p) = store.get(&n) {
                    results.push(info_json(p));
                }
            }
            json_response("info", results)
        }
        RpcOp::MultiInfo => {
            let names = params.get("arg[]").cloned().unwrap_or_default();
            let mut results = Vec::new();
            for n in names {
                if let Some(p) = store.get(&n) {
                    results.push(info_json(p));
                }
            }
            json_response("multiinfo", results)
        }
        RpcOp::Search => {
            let q = params
                .get("arg")
                .and_then(|v| v.first())
                .cloned()
                .unwrap_or_default();
            let all: Vec<AurPackage> = store.all().into_iter().cloned().collect();
            let hits = search_packages(&all, &q);
            let results: Vec<String> = hits.iter().map(|p| search_json(p)).collect();
            json_response("search", results)
        }
        RpcOp::Unknown => RpcResponse {
            body: "{\"error\":\"unknown method\"}".into(),
            status: 400,
        },
    }
}

#[derive(Debug, Clone, Copy)]
enum RpcOp {
    Info,
    MultiInfo,
    Search,
    Unknown,
}

fn path_op(method: &str) -> RpcOp {
    let m = method.trim_start_matches('/').trim_end_matches('/');
    match m {
        "rpc/v5/info" => RpcOp::Info,
        "rpc/v5/multiinfo" => RpcOp::MultiInfo,
        "rpc/v5/search" => RpcOp::Search,
        _ => RpcOp::Unknown,
    }
}

/// Parse `a=1&b=2&arg[]=x&arg[]=y` into map (values joined for arg[]).
fn parse_query(query: &str) -> BTreeMap<String, Vec<String>> {
    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for pair in query.split('&') {
        let mut it = pair.splitn(2, '=');
        let k = url_decode(it.next().unwrap_or(""));
        let v = url_decode(it.next().unwrap_or(""));
        map.entry(k).or_default().push(v);
    }
    map
}

fn url_decode(s: &str) -> String {
    let mut out = String::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("00");
                if let Ok(b) = u8::from_str_radix(hex, 16) {
                    out.push(b as char);
                    i += 3;
                    continue;
                }
                out.push('%');
                i += 1;
            }
            b'+' => {
                out.push(' ');
                i += 1;
            }
            c => {
                out.push(c as char);
                i += 1;
            }
        }
    }
    out
}

/// Serialize an RpcInfo to JSON (hand-rolled, matching upstream field names).
fn info_json(p: &AurPackage) -> String {
    let info = info_response(p);
    format!(
        "{{\"Name\":\"{}\",\"PackageBase\":\"{}\",\"Version\":\"{}\",\"Description\":\"{}\",\"URL\":\"{}\",\"NumVotes\":{},\"Popularity\":{},\"OutOfDate\":{},\"Maintainer\":\"{}\",\"License\":{},\"Depends\":{},\"OptDepends\":{},\"FirstSubmitted\":{},\"LastModified\":{}}}",
        json_str(&info.name),
        json_str(&info.package_base),
        json_str(&info.version),
        json_str(&info.description),
        json_str(&info.url),
        info.num_votes,
        info.popularity,
        info.out_of_date,
        json_str(&info.maintainer),
        json_arr(&info.license),
        json_arr(&info.depends),
        json_arr(&info.optdepends),
        info.first_submitted,
        info.last_modified,
    )
}

/// Serialize an RpcSearch to JSON.
fn search_json(p: &AurPackage) -> String {
    let s = search_response(p);
    format!(
        "{{\"Name\":\"{}\",\"PackageBase\":\"{}\",\"Version\":\"{}\",\"Description\":\"{}\",\"URL\":\"{}\",\"NumVotes\":{},\"Popularity\":{},\"OutOfDate\":{},\"Maintainer\":\"{}\"}}",
        json_str(&s.name),
        json_str(&s.package_base),
        json_str(&s.version),
        json_str(&s.description),
        json_str(&s.url),
        s.num_votes,
        s.popularity,
        s.out_of_date,
        json_str(&s.maintainer),
    )
}

fn json_response(r#type: &str, results: Vec<String>) -> RpcResponse {
    let body = format!(
        "{{\"resultcount\":{},\"results\":[{}],\"type\":\"{}\",\"version\":5}}",
        results.len(),
        results.join(","),
        r#type
    );
    RpcResponse { body, status: 200 }
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn json_arr(items: &[String]) -> String {
    let inner: Vec<String> = items.iter().map(|s| json_str(s)).collect();
    format!("[{}]", inner.join(","))
}

/// Serve the AUR store over HTTP on `addr` (e.g. `127.0.0.1:8080`).
///
/// Blocks forever; spawn in a thread for tests.
pub fn serve(store: AurStore, addr: &str) -> std::io::Result<()> {
    let listener = TcpListener::bind(addr)?;
    for stream in listener.incoming() {
        let mut stream = stream?;
        let mut buf = [0u8; 8192];
        let n = stream.read(&mut buf)?;
        if n == 0 {
            continue;
        }
        let req = String::from_utf8_lossy(&buf[..n]);
        let (_method, path_query) = parse_request_line(&req);
        let (path, query) = path_query
            .split_once('?')
            .unwrap_or((path_query.as_str(), ""));
        let resp = handle_rpc(&store, path, query);
        let status_text = if resp.status == 200 {
            "OK"
        } else {
            "Bad Request"
        };
        let http = format!(
            "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            resp.status,
            status_text,
            resp.body.len(),
            resp.body
        );
        stream.write_all(http.as_bytes())?;
    }
    Ok(())
}

fn parse_request_line(req: &str) -> (String, String) {
    let line = req.lines().next().unwrap_or("");
    // "GET /rpc/v5/info?arg[]=x HTTP/1.1"
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() >= 2 {
        (parts[0].to_string(), parts[1].to_string())
    } else {
        (String::new(), String::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::package::AurPackage;

    fn store() -> AurStore {
        let mut s = AurStore::new();
        let mut p = AurPackage::new("testpkg");
        p.version = "1.0-1".into();
        p.votes = 5;
        s.add(p);
        s
    }

    #[test]
    fn test_info_rpc() {
        let resp = handle_rpc(&store(), "/rpc/v5/info", "arg[]=testpkg");
        assert_eq!(resp.status, 200);
        assert!(resp.body.contains("\"resultcount\":1"));
        assert!(resp.body.contains("testpkg"));
    }

    #[test]
    fn test_search_rpc() {
        let resp = handle_rpc(&store(), "/rpc/v5/search", "arg=test");
        assert!(resp.body.contains("\"type\":\"search\""));
        assert!(resp.body.contains("testpkg"));
    }

    #[test]
    fn test_unknown_op() {
        let resp = handle_rpc(&store(), "/rpc/v5/bad", "");
        assert_eq!(resp.status, 400);
    }
}
