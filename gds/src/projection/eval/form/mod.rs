//! Eval/Form: execute a Form spec through the Form.
//!
//! As Eval/Algorithm executes an `AlgorithmSpec` through `ProcedureExecutor`,
//! Eval/Form executes a `ProgramSpec`. The Form's logic (linking, its runtime
//! through GraphFrame and TaskFrame, judgment and run management) lives in
//! `crate::form`; this executor only makes the call.

pub mod executor;

pub use executor::*;
