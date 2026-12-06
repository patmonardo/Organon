//! Typed pattern structure and constructor binding.

use super::CaseResult;
use crate::ml::hol::{
    hol_0::PairRules,
    term::{Term, Variable},
    types::Type,
};
use std::collections::BTreeSet;

#[derive(Clone, Debug)]
pub enum Pattern {
    Bind(Variable),
    Wildcard(Type),
    Pair(Box<Pattern>, Box<Pattern>),
}

pub type Binding = (Variable, Term);

impl Pattern {
    pub fn pair(left: Self, right: Self) -> Self {
        Self::Pair(Box::new(left), Box::new(right))
    }

    pub(super) fn check(
        &self,
        pairs: &PairRules,
        variables: &mut BTreeSet<Variable>,
    ) -> CaseResult<Type> {
        Ok(match self {
            Self::Bind(variable) => {
                if !variables.insert(variable.clone())
                    || variables
                        .iter()
                        .any(|bound| bound.name == variable.name && bound != variable)
                {
                    return Err(format!("duplicate pattern binding {}", variable.name).into());
                }
                variable.ty.clone()
            }
            Self::Wildcard(ty) => ty.clone(),
            Self::Pair(left, right) => {
                let left = left.check(pairs, variables)?;
                let right = right.check(pairs, variables)?;
                pairs.product_type(left, right)
            }
        })
    }

    pub(in crate::ml::hol) fn bind(
        &self,
        pairs: &PairRules,
        term: &Term,
        bindings: &mut Vec<Binding>,
    ) -> bool {
        match self {
            Self::Bind(variable) => {
                bindings.push((variable.clone(), term.clone()));
                true
            }
            Self::Wildcard(_) => true,
            Self::Pair(left, right) => pairs.dest_pair(term).is_some_and(|(a, b)| {
                left.bind(pairs, a, bindings) && right.bind(pairs, b, bindings)
            }),
        }
    }
}
