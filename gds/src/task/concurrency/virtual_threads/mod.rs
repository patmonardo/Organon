//! Virtual threads abstraction for graph algorithms.
//!
//! This module provides a high-level abstraction over Rayon's work-stealing parallelism
//! that's specifically designed for iterative graph algorithms like Pregel.
//!
//! ## Design Philosophy
//!
//! Java GDS has complex thread management with ExecutorService, WorkerPools, ThreadFactories,
//! and manual synchronization. This is necessary in Java because:
//! - Thread creation is expensive
//! - Manual lifecycle management is required
//! - Synchronization primitives are heavy
//!
//! Rust + Rayon gives us:
//! - **Work-stealing**: Automatic load balancing across CPU cores
//! - **Scoped work**: Structured parallelism with clear join points
//! - **Type safety**: Rust helps avoid many accidental data races, but correctness
//!   still depends on using thread-safe data structures and synchronization
//!
//! ## What We Provide
//!
//! Instead of mimicking Java's complexity, we provide clean abstractions for:
//! - **Executor**: High-level parallel execution with termination support
//! - **Scope**: Synchronization boundary (supersteps in Pregel)
//! - **WorkerContext**: Per-thread state management

mod executor;
mod run_with_concurrency;
mod scope;
mod worker_context;

pub use executor::*;
pub use run_with_concurrency::*;
pub use scope::*;
pub use worker_context::*;
