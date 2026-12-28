//! Transport adapters and application services used by the Kernel server.

pub mod applications_dispatch;
pub mod collections_dispatch;
#[cfg(feature = "node")]
pub mod directory_node;
pub mod context;
pub(super) mod form_dispatch;
pub mod logging;
#[cfg(feature = "rest")]
pub mod rest;
pub mod task_monitor;

// Preserve existing Rust hosts while new callers import applications::server.
pub use super::server::{AppDaemon, ApplicationServer, GraphDaemon};
pub use context as tsjson_support;

#[path = "tsjson_napi.rs"]
pub mod tsjson;
#[cfg(feature = "node")]
pub mod tsjson_node;
