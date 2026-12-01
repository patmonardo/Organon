//! The Form: the Root Frame of GraphFrame and TaskFrame.
//!
//! A Form is given as a `ProgramSpec`. The linker lowers it into typed FormVM
//! operations, and the FormVM governs one run of it as a lifecycle. When a
//! Form names graph work, the Form Server decides its GraphFrame plan; the
//! Form Server and its GraphFrame are one. TaskFrame constitutes the plan,
//! the TaskDaemon runs it with the Shell, and the Form Server takes the return
//! back as its own activity, persisting the resulting graph when the plan
//! names one. It then judges the returned evidence against the Form's return
//! contract. `FormServer` holds the runs and their reports.
//!
//! - `program`: the given Form, its principle, ApplicationForms and features.
//! - `link`, `operation`, `vm`: the linked executable and its lifecycle.
//! - `graph`: the Form Server's GraphFrame; graph work leaves and returns here.
//! - `runtime`: the Form's plan, its TaskFrame and the recorded return.
//! - `evaluation`: compiling a Form into its plan, contract and given forms.
//! - `judgment`: operator outcomes, return contract and organic unity.
//! - `server`, `service`, `evidence`: managed runs, the Form Server, evidence.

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
