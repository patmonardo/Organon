//! Typed term matching after HOL Zero's Utils2.term_match.

use std::{
    collections::{btree_map::Entry, BTreeMap, BTreeSet},
    fmt,
};

use super::{
    term::{Term, TermKind, Variable},
    term_subst::{TermSubst, TermSubstError},
    type_subst::{TypeMatchError, TypeSubst},
    types::Type,
};

/// Find a substitution that makes `pattern` alpha-equivalent to `target`.
///
/// Only free variables of the pattern receive term replacements. Bound
/// variables must refer to corresponding binders, and constants retain their
/// identity. The returned substitution uses the OpenTheory convention of
/// instantiating types before replacing free variables.
pub fn term_match(pattern: &Term, target: &Term) -> Result<TermSubst, TermMatchError> {
    term_match_with_fixed(pattern, target, &BTreeSet::new())
}

pub(super) fn term_match_with_fixed(
    pattern: &Term,
    target: &Term,
    fixed: &BTreeSet<Variable>,
) -> Result<TermSubst, TermMatchError> {
    let mut constraints = MatchConstraints {
        types: Vec::new(),
        replacements: Vec::new(),
        binders: Vec::new(),
        fixed,
    };
    constraints.collect(pattern, target)?;
    let types = TypeSubst::match_types(constraints.types).map_err(TermMatchError::Types)?;

    let mut replacements: BTreeMap<Variable, Term> = BTreeMap::new();
    for (variable, term) in constraints.replacements {
        let ty = types
            .apply(&variable.ty)
            .unwrap_or_else(|| variable.ty.clone());
        let key = Variable::new(variable.name.clone(), ty);
        match replacements.entry(key) {
            Entry::Vacant(entry) => {
                entry.insert(term.clone());
            }
            Entry::Occupied(entry) if entry.get().alpha_eq(term) => {}
            Entry::Occupied(_) => return Err(TermMatchError::InconsistentVariable),
        }
    }
    TermSubst::new(types, replacements).map_err(TermMatchError::Substitution)
}

struct MatchConstraints<'a> {
    types: Vec<(&'a Type, &'a Type)>,
    replacements: Vec<(&'a Variable, &'a Term)>,
    binders: Vec<(&'a Variable, &'a Variable)>,
    fixed: &'a BTreeSet<Variable>,
}

impl<'a> MatchConstraints<'a> {
    fn collect(&mut self, pattern: &'a Term, target: &'a Term) -> Result<(), TermMatchError> {
        match (pattern.kind(), target.kind()) {
            (TermKind::Variable(variable), _) => self.collect_variable(variable, target),
            (TermKind::Constant(left, left_ty), TermKind::Constant(right, right_ty))
                if left == right =>
            {
                self.types.push((left_ty, right_ty));
                Ok(())
            }
            (
                TermKind::Application(left_fn, left_arg),
                TermKind::Application(right_fn, right_arg),
            ) => {
                self.collect(left_fn, right_fn)?;
                self.collect(left_arg, right_arg)
            }
            (TermKind::Abstraction(left, left_body), TermKind::Abstraction(right, right_body)) => {
                self.types.push((&left.ty, &right.ty));
                self.binders.push((left, right));
                let result = self.collect(left_body, right_body);
                self.binders.pop();
                result
            }
            _ => Err(TermMatchError::Structure),
        }
    }

    fn collect_variable(
        &mut self,
        variable: &'a Variable,
        target: &'a Term,
    ) -> Result<(), TermMatchError> {
        if let Some(scope) = self.binders.iter().rposition(|(left, _)| *left == variable) {
            let TermKind::Variable(target_variable) = target.kind() else {
                return Err(TermMatchError::Structure);
            };
            let target_scope = self
                .binders
                .iter()
                .rposition(|(_, right)| *right == target_variable);
            if target_scope != Some(scope) {
                return Err(TermMatchError::Structure);
            }
            return Ok(());
        }

        if !self.binders.is_empty() {
            let free = target.free_variables();
            if self.binders.iter().any(|(_, right)| free.contains(right)) {
                return Err(TermMatchError::EscapingBinder);
            }
        }
        if self.fixed.contains(variable) {
            return match target.kind() {
                TermKind::Variable(actual) if variable == actual => Ok(()),
                _ => Err(TermMatchError::Structure),
            };
        }
        self.types.push((&variable.ty, target.ty()));
        self.replacements.push((variable, target));
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum TermMatchError {
    Structure,
    EscapingBinder,
    InconsistentVariable,
    Types(TypeMatchError),
    Substitution(TermSubstError),
}

impl fmt::Display for TermMatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Structure => f.write_str("term constructors or bound variables do not match"),
            Self::EscapingBinder => f.write_str("a replacement refers to a target binder"),
            Self::InconsistentVariable => f.write_str("inconsistent replacements for a variable"),
            Self::Types(error) => error.fmt(f),
            Self::Substitution(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for TermMatchError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::hol::name::Name;

    fn lambda(binder: &str, body: &str, ty: Type) -> Term {
        Term::abstract_over(
            Variable::new(Name::global(binder), ty.clone()),
            Term::variable(Variable::new(Name::global(body), ty)),
        )
    }

    #[test]
    fn matches_polymorphic_terms_across_renamed_binders() {
        let a = Name::global("A");
        let pattern = lambda("x", "p", Type::variable(a.clone()));
        let target = lambda("y", "q", Type::bool());
        let substitution = term_match(&pattern, &target).unwrap();

        assert_eq!(substitution.type_subst().replacements()[&a], Type::bool());
        assert_eq!(substitution.replacements().len(), 1);
        assert!(substitution
            .apply(&pattern)
            .unwrap()
            .unwrap()
            .alpha_eq(&target));
    }

    #[test]
    fn a_replacement_cannot_refer_to_an_enclosing_target_binder() {
        let pattern = lambda("x", "p", Type::bool());
        let target = lambda("y", "y", Type::bool());
        assert_eq!(
            term_match(&pattern, &target).unwrap_err(),
            TermMatchError::EscapingBinder
        );
        let identity = lambda("x", "x", Type::bool());
        assert!(term_match(&identity, &target).unwrap().is_empty());
    }

    #[test]
    fn conflicting_replacements_after_type_instantiation_are_rejected() {
        let a = Type::variable(Name::global("A"));
        let boolean = Type::bool();
        let first = Term::variable(Variable::new(Name::global("p"), a.clone()));
        let second = Term::variable(Variable::new(Name::global("p"), boolean.clone()));
        let function = Name::global("f");
        let pattern_function = Term::variable(Variable::new(
            function.clone(),
            Type::function(a, Type::function(boolean.clone(), boolean.clone())),
        ));
        let target_function = Term::variable(Variable::new(
            function,
            Type::function(
                boolean.clone(),
                Type::function(boolean.clone(), boolean.clone()),
            ),
        ));
        let different = Term::variable(Variable::new(Name::global("q"), boolean));
        let pattern = Term::apply(
            Term::apply(pattern_function, first).unwrap(),
            second.clone(),
        )
        .unwrap();
        let target = Term::apply(Term::apply(target_function, second).unwrap(), different).unwrap();
        assert_eq!(
            term_match(&pattern, &target).unwrap_err(),
            TermMatchError::InconsistentVariable
        );
    }
}
