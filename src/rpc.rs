//! AUR RPC v5 response models.
//!
//! Mirrors upstream `aurweb` RPC JSON format used by `yay`/`paru`:
//! `{resultcount, results, type, version}` envelopes and per-package
//! info objects.

use crate::package::{maintainer_names, AurPackage};

/// RPC operation type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RpcType {
    /// `search`.
    Search,
    /// `info`.
    Info,
    /// `multiinfo`.
    MultiInfo,
}

/// AUR RPC v5 search result entry.
#[derive(Debug, Clone)]
pub struct RpcSearch {
    /// Package name.
    pub name: String,
    /// Package base name.
    pub package_base: String,
    /// Version.
    pub version: String,
    /// Description.
    pub description: String,
    /// URL.
    pub url: String,
    /// Votes.
    pub num_votes: u32,
    /// Popularity.
    pub popularity: f64,
    /// Out-of-date flag.
    pub out_of_date: bool,
    /// Maintainer.
    pub maintainer: String,
}

/// AUR RPC v5 info entry.
#[derive(Debug, Clone)]
pub struct RpcInfo {
    /// Package name.
    pub name: String,
    /// Package base.
    pub package_base: String,
    /// Version.
    pub version: String,
    /// Description.
    pub description: String,
    /// URL.
    pub url: String,
    /// Votes.
    pub num_votes: u32,
    /// Popularity.
    pub popularity: f64,
    /// Out-of-date.
    pub out_of_date: bool,
    /// Maintainer (first).
    pub maintainer: String,
    /// Co-maintainers.
    pub co_maintainers: Vec<String>,
    /// License.
    pub license: Vec<String>,
    /// Depends.
    pub depends: Vec<String>,
    /// Make deps.
    pub makedepends: Vec<String>,
    /// Check depends.
    pub checkdepends: Vec<String>,
    /// Opt depends.
    pub optdepends: Vec<String>,
    /// Conflicts.
    pub conflicts: Vec<String>,
    /// Provides.
    pub provides: Vec<String>,
    /// Replaces.
    pub replaces: Vec<String>,
    /// First submitted.
    pub first_submitted: i64,
    /// Last modified.
    pub last_modified: i64,
    /// Package base ID.
    pub id: u64,
    /// Package base URL path.
    pub url_path: String,
    /// Snapshot URL.
    pub snapshot_url: String,
    /// Git repo URL.
    pub git_url: String,
}

/// RPC response envelope.
#[derive(Debug, Clone)]
pub struct RpcResult<T> {
    /// Result count.
    pub resultcount: usize,
    /// Results.
    pub results: Vec<T>,
    /// Operation type.
    pub r#type: RpcType,
    /// RPC version.
    pub version: u32,
}

/// `multiinfo` result type alias.
pub type RpcMultiInfo = RpcResult<RpcInfo>;

/// Build an RpcInfo from an AurPackage.
pub fn info_response(pkg: &AurPackage) -> RpcInfo {
    let maintainer = pkg.maintainers.first().cloned().unwrap_or_default();
    RpcInfo {
        name: pkg.name.clone(),
        package_base: pkg.name.clone(),
        version: pkg.version.clone(),
        description: pkg.description.clone(),
        url: pkg.url.clone(),
        num_votes: pkg.votes,
        popularity: pkg.popularity,
        out_of_date: pkg.out_of_date,
        maintainer,
        co_maintainers: maintainer_names(&pkg.co_maintainers),
        license: pkg.licenses.clone(),
        depends: pkg.depends.clone(),
        makedepends: Vec::new(),
        checkdepends: Vec::new(),
        optdepends: pkg.optdepends.clone(),
        conflicts: Vec::new(),
        provides: Vec::new(),
        replaces: Vec::new(),
        first_submitted: pkg.first_submitted,
        last_modified: pkg.last_modified,
        id: 0,
        url_path: format!("/pkg/{}", pkg.name),
        snapshot_url: format!(
            "https://aur.mirror.sigmaos.org/cgit/aur.git/snapshot/{}",
            pkg.name
        ),
        git_url: format!("https://aur.mirror.sigmaos.org/{}.git", pkg.name),
    }
}

/// Build a search result entry.
pub fn search_response(pkg: &AurPackage) -> RpcSearch {
    RpcSearch {
        name: pkg.name.clone(),
        package_base: pkg.name.clone(),
        version: pkg.version.clone(),
        description: pkg.description.clone(),
        url: pkg.url.clone(),
        num_votes: pkg.votes,
        popularity: pkg.popularity,
        out_of_date: pkg.out_of_date,
        maintainer: maintainer_names(&pkg.maintainers)
            .first()
            .cloned()
            .unwrap_or_default(),
    }
}

/// Search AUR packages by query (name substring, ranked by votes).
pub fn search_packages<'a>(packages: &'a [AurPackage], query: &str) -> Vec<&'a AurPackage> {
    let q = query.to_lowercase();
    let mut hits: Vec<&AurPackage> = packages
        .iter()
        .filter(|p| p.name.to_lowercase().contains(&q) || p.description.to_lowercase().contains(&q))
        .collect();
    hits.sort_by(|a, b| {
        // Name prefix match first, then votes desc.
        let ap = a.name.to_lowercase().starts_with(&q);
        let bp = b.name.to_lowercase().starts_with(&q);
        bp.cmp(&ap).then(b.votes.cmp(&a.votes))
    });
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pkg(name: &str) -> AurPackage {
        let mut p = AurPackage::new(name);
        p.version = "1.0-1".into();
        p.description = format!("{name} package");
        p.votes = 10;
        p.maintainers = vec!["Alice <a@b>".into()];
        p
    }

    #[test]
    fn test_info_response() {
        let info = info_response(&pkg("foo"));
        assert_eq!(info.name, "foo");
        assert_eq!(info.maintainer, "Alice <a@b>");
        assert!(info.git_url.contains("foo.git"));
    }

    #[test]
    fn test_search_ranking() {
        let pkgs = vec![
            {
                let mut p = pkg("foobar");
                p.votes = 1;
                p
            },
            {
                let mut p = pkg("foo");
                p.votes = 100;
                p
            },
        ];
        let hits = search_packages(&pkgs, "foo");
        assert_eq!(hits[0].name, "foo"); // exact prefix + more votes
    }
}
