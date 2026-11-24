//! Native execution slices corresponding to FlowQuery's compute modules.
//! Runner currently executes one internal query AST through Polars.
//! Full Operation chaining, the FlowQuery facade and provenance remain pending.

pub mod runner;
pub use runner::Runner;

#[cfg(test)]
mod frame_tests;
