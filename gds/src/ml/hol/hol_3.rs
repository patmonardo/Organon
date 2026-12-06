//! Logical case denotation, lowering, and coverage.

pub mod case_theory;
pub mod coverage;
pub mod lowering;

pub use case_theory::CaseTheory;

#[cfg(test)]
mod tests;
