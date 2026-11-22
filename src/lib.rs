//! SigmaOS aurweb component.
//!
//! Rust implementation of `archlinux/aurweb`: the Arch User Repository
//! web app + RPC interface (upstream: Ruby on Rails).
//!
//! This port implements the AUR domain model: packages (PKGBUILD
//! metadata, votes, popularity), maintainers, comments, orphan/merge
//! requests, and the RPC v5 `info`/`search` response format — the data
//! layer upstream's Rails models + RPC endpoints expose.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod error;
pub mod package;
pub mod persist;
pub mod rpc;
pub mod server;
pub mod user;

pub use error::AurError;
pub use package::{AurPackage, PackageFlag, PackageState, maintainer_names};
pub use rpc::{RpcInfo, RpcMultiInfo, RpcResult, RpcSearch, info_response, search_packages, search_response};
pub use persist::{default_store_path, load_store, package_from_json, package_to_json, save_store};
pub use server::{AurStore, RpcResponse, handle_rpc, serve};
pub use user::{User, UserType};
