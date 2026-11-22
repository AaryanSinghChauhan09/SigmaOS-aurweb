//! Error types for the aurweb component.

/// Errors in AUR operations.
#[derive(Debug, thiserror::Error)]
pub enum AurError {
    /// Package not found in AUR.
    #[error("package not found: {0}")]
    NotFound(String),

    /// Invalid RPC argument.
    #[error("invalid arg: {0}")]
    InvalidArg(String),

    /// I/O error.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
