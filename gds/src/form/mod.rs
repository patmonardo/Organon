//! The Form: the Root Frame of GraphFrame and TaskFrame.
//!
//! FormVM links a GivenForm. For each run the FormServer prepares one
//! AppFrame, which coordinates GraphFrame and TaskFrame under the Form's
//! selected Logic. The server hosts TaskDaemon, publishes named graph
//! returns, judges evidence and retains the run report.
//!
//! - `app_frame`: one prepared Form and its execution through the two Frames.
//! - `program`: the given Form, its principle, ApplicationForms and features.
//! - `link`, `operation`, `vm`: the linked executable and its lifecycle.
//! - `graph`: the Form Server's GraphFrame; graph work leaves and returns here.
//! - `runtime`: the Form's plan, its TaskFrame and the recorded return.
//! - `evaluation`: compiling a Form into its plan, contract and given forms.
//! - `judgment`: operator outcomes, return contract and organic unity.
//! - `server`, `service`, `evidence`: managed runs, the Form Server, evidence.

pub mod app_frame;
pub mod evaluation;
pub mod evidence;
pub mod graph;
pub mod judgment;
pub mod link;
pub mod operation;
pub mod program;
pub mod runtime;
pub mod server;
pub mod service;
pub mod vm;

#[cfg(test)]
mod tests;

pub use app_frame::*;
pub use evaluation::*;
pub use evidence::*;
pub use graph::*;
pub use judgment::*;
pub use link::*;
pub use operation::*;
pub use program::*;
pub use runtime::*;
pub use server::*;
pub use service::*;
pub use vm::*;
