//! FormServer manages Forms. AppFrame controls one application execution.
//!
//! FormServer uses FormVM to link the GivenForm and binds the caller's inputs.
//! Within AppFrame, GraphFrame determines the Execution Intent that becomes
//! TaskFrame's program. The server hosts TaskDaemon, publishes named graph
//! returns, judges evidence and retains the run report.
//!
//! - `catalog`: bind the live providers for a Form and describe them for inspection.
//! - `frame`: GraphFrame, Execution Intent and TaskFrame under one controller.
//! - `preparation`: FormServer prepares a Form and issues a single-use PreparedForm.
//! - `program`: the given Form, its principle, ApplicationForms and features.
//! - `link`, `operation`, `vm`: the linked executable and its lifecycle.
//! - `graph`: the Form Server's GraphFrame; graph work leaves and returns here.
//! - `runtime`: relate the AppFrame and its return to the FormVM instructions.
//! - `evaluation`: compiling a Form into its plan, contract and given forms.
//! - `judgment`: operator outcomes, return contract and organic unity.
//! - `server`, `service`, `evidence`: managed runs, the Form Server, evidence.

pub mod catalog;
pub mod evaluation;
pub mod evidence;
pub mod frame;
pub mod graph;
pub mod judgment;
pub mod link;
pub mod operation;
pub mod preparation;
pub mod program;
pub mod runtime;
pub mod server;
pub mod service;
pub mod vm;

#[cfg(test)]
mod tests;

pub use catalog::{FormCatalog, FormCatalogSnapshot};
pub use evaluation::*;
pub use evidence::*;
pub use frame::*;
pub use graph::*;
pub use judgment::*;
pub use link::*;
pub use operation::*;
pub use preparation::PreparedForm;
pub use program::*;
pub use runtime::*;
pub use server::*;
pub use service::*;
pub use vm::*;
