//! Typed patterns, ordered case programs, and goal-directed tactics.

pub mod case_program;
pub mod guard;
pub mod pattern;
pub mod tactics;

pub use case_program::{CaseEvaluation, CaseProgram, Clause, ClauseOutcome};
pub use guard::decide_boolean_guard;
pub use pattern::{Binding, Pattern};
pub use tactics::{
    conj_tac, conv_tac, disch_tac, prove_imp_conj, prove_propositional, simp_tac, ConversionGoal,
    GoalRefinement,
};

pub use super::hol_0::{boolean, conjunction};
pub use super::hol_1::conditional::ConditionalRules;
pub(super) use case_program::{equality, instantiate};

pub(super) type CaseResult<T> = super::hol_0::RuleResult<T>;

#[cfg(test)]
mod tests;
