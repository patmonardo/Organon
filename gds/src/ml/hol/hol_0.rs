//! Shared theories and elementary derived rules over OpenTheory.

pub mod bool;
pub mod definition;
pub mod equal;
pub mod natural;
pub mod natural_eval;
pub mod natural_laws;
pub mod option;
pub mod pair;
pub mod recursion;

pub use bool::{
    boolean, conjunction, mk_bin_rule, ConjunctionRules, CoreTheory, ImplicationRules,
    UniversalRules,
};
pub use definition::{surjective_definition, ConstantSpecification, FunctionDefinition};
pub use equal::{
    alpha_conv, alpha_link_conv, app_beta_rhs_rule, app_beta_rule, conv_rule,
    list_app_beta_rhs_rule, list_app_beta_rule, list_eq_trans_rule, subs_conv, subs_rule,
    subst_conv, subst_rule,
};
pub use natural::{NaturalNumbers, NaturalNumerals, NaturalOp, NaturalOperations};
pub use natural_eval::NaturalEvaluation;
pub use natural_laws::NaturalLaws;
pub use option::OptionDatatype;
pub use pair::PairRules;
pub use recursion::RecursiveFunctionDefinition;

pub(in crate::ml::hol) type RuleResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[cfg(test)]
mod tests;
