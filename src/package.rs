//! AUR package model — mirrors upstream `Package` + `PackageBase`.

/// Package trust flags (bitfield like upstream).
#[derive(Debug, Clone, Copy, Default)]
pub struct PackageFlag {
    /// Notify on package out-of-date.
    pub out_of_date: bool,
    /// Requires manual build (flagged).
    pub flagged: bool,
    /// Package is a split package member.
    pub split_package: bool,
}

/// Package base state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageState {
    /// Active in AUR.
    Active,
    /// Orphaned (maintainer requested removal).
    Orphan,
    /// Removed.
    Removed,
}

/// An AUR package base (what users search/vote for).
#[derive(Debug, Clone)]
pub struct AurPackage {
    /// Package base name.
    pub name: String,
    /// Latest pkgver.
    pub version: String,
    /// Package description.
    pub description: String,
    /// URL.
    pub url: String,
    /// Number of votes.
    pub votes: u32,
    /// Popularity score (votes weighted by age).
    pub popularity: f64,
    /// First submission timestamp.
    pub first_submitted: i64,
    /// Last modified timestamp.
    pub last_modified: i64,
    /// Package state.
    pub state: PackageState,
    /// Out-of-date flag.
    pub out_of_date: bool,
    /// Maintainer usernames.
    pub maintainers: Vec<String>,
    /// Co-maintainer usernames.
    pub co_maintainers: Vec<String>,
    /// License list.
    pub licenses: Vec<String>,
    /// Depends.
    pub depends: Vec<String>,
    /// Optdepends.
    pub optdepends: Vec<String>,
    /// Checksum (SHA256 of PKGBUILD).
    pub pkgbuild_sha256: String,
}

// Fix name field type.
impl AurPackage {
    /// New package.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: String::new(),
            description: String::new(),
            url: String::new(),
            votes: 0,
            popularity: 0.0,
            first_submitted: 0,
            last_modified: 0,
            state: PackageState::Active,
            out_of_date: false,
            maintainers: Vec::new(),
            co_maintainers: Vec::new(),
            licenses: Vec::new(),
            depends: Vec::new(),
            optdepends: Vec::new(),
            pkgbuild_sha256: String::new(),
        }
    }
}

/// Extract maintainer display names (`Name <email>` → `Name`).
pub fn maintainer_names(maintainers: &[String]) -> Vec<String> {
    maintainers
        .iter()
        .map(|m| {
            m.split('<')
                .next()
                .unwrap_or(m)
                .trim()
                .to_string()
        })
        .collect()
}

/// Whether package is orphaned.
pub fn is_orphan(pkg: &AurPackage) -> bool {
    pkg.state == PackageState::Orphan || pkg.maintainers.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_maintainer_names() {
        let names = maintainer_names(&["Alice <a@b>".to_string(), "bob".to_string()]);
        assert_eq!(names, vec!["Alice", "bob"]);
    }
}
