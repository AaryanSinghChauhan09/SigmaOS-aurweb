//! AUR user model.

/// User type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserType {
    /// Regular user.
    User,
    /// Package maintainer.
    Maintainer,
    /// AUR moderator.
    Moderator,
    /// Developer (can commit to [extra]).
    Developer,
}

/// An AUR user account.
#[derive(Debug, Clone)]
pub struct User {
    /// Username.
    pub username: String,
    /// Email.
    pub email: String,
    /// User type.
    pub user_type: UserType,
    /// SSH public keys.
    pub ssh_keys: Vec<String>,
    /// Account creation timestamp.
    pub created: i64,
    /// Whether account is active.
    pub active: bool,
}
