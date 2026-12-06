//! Typed conversions, rewriting, and contextual simplification.

pub mod conditional;
pub mod conversion;
pub mod rewrite;
pub mod simplify;
pub mod theorem_match;

// Preserve the original public paths for goal-directed operations.
pub use super::hol_2::tactics;
pub use conversion::{
    abs_conv, depth_conv, imp_conv, once_depth_conv, rand_conv, rator_conv, then_conv,
};
pub use rewrite::{
    first_contextual_rewrite, first_rewrite, rewr_conv, try_conditional_rewr_conv, try_rewr_conv,
    RewriteIndex,
};
pub use tactics::{
    conj_tac, conv_tac, disch_tac, prove_imp_conj, prove_propositional, simp_tac, ConversionGoal,
    GoalRefinement,
};

pub(super) use conversion::{convert_children, depth_conv_observed};
pub(super) type ConvResult =
    Result<crate::ml::hol::theorem::Theorem, Box<dyn std::error::Error + Send + Sync>>;
pub(super) type OptionalConvResult =
    Result<Option<crate::ml::hol::theorem::Theorem>, Box<dyn std::error::Error + Send + Sync>>;

#[cfg(test)]
mod tests;
