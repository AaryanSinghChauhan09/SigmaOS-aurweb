//! Persistent store for the AUR — JSON-lines backend.
//!
//! Upstream aurweb uses SQLite; this port uses a simple JSON-lines file
//! (one package per line) so the RPC server can survive restarts
//! without a database dependency.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use crate::package::{AurPackage, PackageState};
use crate::server::AurStore;

/// Serialize a package to one JSON line.
pub fn package_to_json(p: &AurPackage) -> String {
    let join = |v: &[String]| {
        let inner: Vec<String> = v.iter().map(|s| json_str(s)).collect();
        format!("[{}]", inner.join(","))
    };
    format!(
        "{{\"name\":{},\"version\":{},\"description\":{},\"url\":{},\"votes\":{},\"popularity\":{},\"first_submitted\":{},\"last_modified\":{},\"state\":\"{}\",\"out_of_date\":{},\"maintainers\":{},\"co_maintainers\":{},\"licenses\":{},\"depends\":{},\"optdepends\":{},\"pkgbuild_sha256\":{}}}",
        json_str(&p.name),
        json_str(&p.version),
        json_str(&p.description),
        json_str(&p.url),
        p.votes,
        p.popularity,
        p.first_submitted,
        p.last_modified,
        match p.state {
            PackageState::Active => "active",
            PackageState::Orphan => "orphan",
            PackageState::Removed => "removed",
        },
        p.out_of_date,
        join(&p.maintainers),
        join(&p.co_maintainers),
        join(&p.licenses),
        join(&p.depends),
        join(&p.optdepends),
        json_str(&p.pkgbuild_sha256),
    )
}

/// Parse a package from one JSON line (minimal field extraction).
pub fn package_from_json(line: &str) -> Option<AurPackage> {
    let mut p = AurPackage::new("");
    p.name = json_field(line, "name")?;
    p.version = json_field(line, "version").unwrap_or_default();
    p.description = json_field(line, "description").unwrap_or_default();
    p.url = json_field(line, "url").unwrap_or_default();
    p.votes = json_num(line, "votes").unwrap_or(0);
    p.popularity = json_num(line, "popularity").unwrap_or(0.0);
    p.first_submitted = json_num(line, "first_submitted").unwrap_or(0) as i64;
    p.last_modified = json_num(line, "last_modified").unwrap_or(0) as i64;
    p.out_of_date = json_bool(line, "out_of_date").unwrap_or(false);
    p.state = match json_field(line, "state").as_deref() {
        Some("orphan") => PackageState::Orphan,
        Some("removed") => PackageState::Removed,
        _ => PackageState::Active,
    };
    p.maintainers = json_array(line, "maintainers");
    p.co_maintainers = json_array(line, "co_maintainers");
    p.licenses = json_array(line, "licenses");
    p.depends = json_array(line, "depends");
    p.optdepends = json_array(line, "optdepends");
    p.pkgbuild_sha256 = json_field(line, "pkgbuild_sha256").unwrap_or_default();
    Some(p)
}

/// Save the store to a JSON-lines file.
pub fn save_store(store: &AurStore, path: &Path) -> std::io::Result<()> {
    let mut f = std::fs::File::create(path)?;
    for p in store.packages.values() {
        writeln!(f, "{}", package_to_json(p))?;
    }
    Ok(())
}

/// Load a store from a JSON-lines file (missing file → empty store).
pub fn load_store(path: &Path) -> std::io::Result<AurStore> {
    let mut store = AurStore::new();
    match std::fs::File::open(path) {
        Ok(f) => {
            for line in BufReader::new(f).lines() {
                let line = line?;
                if line.trim().is_empty() {
                    continue;
                }
                if let Some(p) = package_from_json(&line) {
                    store.add(p);
                }
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    Ok(store)
}

/// Default store path (`$XDG_DATA_HOME/sigmaos-aurweb/packages.jsonl`).
pub fn default_store_path() -> PathBuf {
    PathBuf::from(std::env::var("XDG_DATA_HOME").unwrap_or_else(|_| {
        format!(
            "{}/.local/share",
            std::env::var("HOME").unwrap_or_else(|_| "/tmp".into())
        )
    }))
    .join("sigmaos-aurweb/packages.jsonl")
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Extract a string field `"key":"value"` from a JSON object line.
fn json_field(line: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\":\"", key);
    let start = line.find(&pat)? + pat.len();
    let rest = &line[start..];
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(n) = chars.next() {
                    out.push(match n {
                        'n' => '\n',
                        't' => '\t',
                        'r' => '\r',
                        other => other,
                    });
                }
            }
            '"' => return Some(out),
            c => out.push(c),
        }
    }
    None
}

fn json_num<T: std::str::FromStr>(line: &str, key: &str) -> Option<T> {
    let pat = format!("\"{}\":", key);
    let start = line.find(&pat)? + pat.len();
    let rest = line[start..].trim_start();
    let end = rest
        .find(|c: char| [',', '}', ']'].contains(&c))
        .unwrap_or(rest.len());
    rest[..end].trim().parse().ok()
}

fn json_bool(line: &str, key: &str) -> Option<bool> {
    let pat = format!("\"{}\":", key);
    let start = line.find(&pat)? + pat.len();
    let rest = line[start..].trim_start();
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

/// Extract a string array field `"key":["a","b"]`.
fn json_array(line: &str, key: &str) -> Vec<String> {
    let pat = format!("\"{}\":[", key);
    let Some(start) = line.find(&pat) else {
        return Vec::new();
    };
    let rest = &line[start + pat.len()..];
    let end = rest.find(']').unwrap_or(rest.len());
    let inner = &rest[..end];
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_str = false;
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                if in_str {
                    out.push(std::mem::take(&mut cur));
                }
                in_str = !in_str;
            }
            '\\' if in_str => {
                if let Some(n) = chars.next() {
                    cur.push(match n {
                        'n' => '\n',
                        other => other,
                    });
                }
            }
            c if in_str => cur.push(c),
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::package::AurPackage;

    fn pkg() -> AurPackage {
        let mut p = AurPackage::new("testpkg");
        p.version = "1.0-1".into();
        p.votes = 7;
        p.description = "A test".into();
        p.maintainers = vec!["Alice <a@b>".into()];
        p.depends = vec!["dep1".into(), "dep2".into()];
        p
    }

    #[test]
    fn test_roundtrip() {
        let p = pkg();
        let line = package_to_json(&p);
        let p2 = package_from_json(&line).unwrap();
        assert_eq!(p2.name, "testpkg");
        assert_eq!(p2.votes, 7);
        assert_eq!(p2.depends.len(), 2);
        assert_eq!(p2.maintainers, vec!["Alice <a@b>".to_string()]);
    }

    #[test]
    fn test_store_save_load() {
        let dir = std::env::temp_dir().join("aurweb-persist-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("pkgs.jsonl");
        let mut store = AurStore::new();
        store.add(pkg());
        save_store(&store, &path).unwrap();
        let loaded = load_store(&path).unwrap();
        assert_eq!(loaded.packages.len(), 1);
        assert!(loaded.get("testpkg").is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
