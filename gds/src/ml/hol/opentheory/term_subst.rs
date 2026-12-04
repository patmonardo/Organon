// Original OpenTheory source copyright (c) 2004 Joe Leslie-Hurd.
// Copyright (c) 2012 Joe Leslie-Hurd
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
// THE SOFTWARE.

//! Capture-avoiding simultaneous substitutions from TermSubst.sml.

use std::collections::{btree_map::Entry, BTreeMap, BTreeSet};
use std::fmt;

use super::{
    name::Name,
    term::{Term, TermError, TermKind, Variable},
    type_subst::TypeSubst,
};

#[derive(Clone, Debug, Default)]
pub struct TermSubst {
    types: TypeSubst,
    replacements: BTreeMap<Variable, Term>,
}

impl TermSubst {
    /// Replacement keys use the instantiated type, as in the OpenTheory subst command.
    pub fn new(
        types: TypeSubst,
        replacements: impl IntoIterator<Item = (Variable, Term)>,
    ) -> Result<Self, TermSubstError> {
        let mut replacements: BTreeMap<_, _> = replacements.into_iter().collect();
        for (var, replacement) in &replacements {
            if &var.ty != replacement.ty() {
                return Err(TermSubstError::ReplacementType(var.clone()));
            }
        }
        replacements
            .retain(|var, term| !matches!(term.kind(), TermKind::Variable(other) if var == other));
        Ok(Self {
            types,
            replacements,
        })
    }

    pub fn monomorphic(
        replacements: impl IntoIterator<Item = (Variable, Term)>,
    ) -> Result<Self, TermSubstError> {
        Self::new(TypeSubst::default(), replacements)
    }

    pub fn type_subst(&self) -> &TypeSubst {
        &self.types
    }

    pub fn replacements(&self) -> &BTreeMap<Variable, Term> {
        &self.replacements
    }

    pub fn is_empty(&self) -> bool {
        self.types.is_empty() && self.replacements.is_empty()
    }

    pub fn apply_variable(&self, var: &Variable) -> Option<Variable> {
        self.types
            .apply(&var.ty)
            .map(|ty| Variable::new(var.name.clone(), ty))
    }

    pub fn apply(&self, term: &Term) -> Result<Option<Term>, TermSubstError> {
        if self.is_empty() {
            return Ok(None);
        }
        self.apply_with(term, &mut Vec::new())
    }

    pub fn apply_replacement_map(
        &self,
        replacements: &BTreeMap<Variable, Term>,
    ) -> Result<BTreeMap<Variable, Term>, TermSubstError> {
        let mut output = BTreeMap::new();
        for (var, term) in replacements {
            let var = self.apply_variable(var).unwrap_or_else(|| var.clone());
            match output.entry(var) {
                Entry::Vacant(entry) => {
                    entry.insert(self.apply(term)?.unwrap_or_else(|| term.clone()));
                }
                Entry::Occupied(entry) => {
                    return Err(TermSubstError::VariableCollision(entry.key().clone()));
                }
            }
        }
        Ok(output)
    }

    fn instantiate(&self, var: &Variable) -> Variable {
        self.apply_variable(var).unwrap_or_else(|| var.clone())
    }

    fn apply_with(
        &self,
        term: &Term,
        binders: &mut Vec<(Variable, Variable)>,
    ) -> Result<Option<Term>, TermSubstError> {
        match term.kind() {
            TermKind::Constant(constant, ty) => Ok(self
                .types
                .apply(ty)
                .map(|ty| Term::constant(constant.clone(), ty))),
            TermKind::Variable(var) => {
                if let Some(bound) = renamed_binder(var, binders) {
                    return Ok((var != bound).then(|| Term::variable(bound.clone())));
                }
                let instantiated = self.instantiate(var);
                if let Some(replacement) = self.replacements.get(&instantiated) {
                    return Ok(Some(replacement.clone()));
                }
                Ok((&instantiated != var).then(|| Term::variable(instantiated)))
            }
            TermKind::Application(function, argument) => {
                let next_function = self.apply_with(function, binders)?;
                let next_argument = self.apply_with(argument, binders)?;
                if next_function.is_none() && next_argument.is_none() {
                    return Ok(None);
                }
                Ok(Some(Term::apply(
                    next_function.unwrap_or_else(|| function.clone()),
                    next_argument.unwrap_or_else(|| argument.clone()),
                )?))
            }
            TermKind::Abstraction(var, body) => {
                let instantiated = self.instantiate(var);
                let avoid = self.avoid_names(var, &instantiated, body, binders);
                let binder = fresh_binder(instantiated, &avoid);
                binders.push((var.clone(), binder.clone()));
                let next_body = self.apply_with(body, binders);
                binders.pop();
                let next_body = next_body?;
                if &binder == var && next_body.is_none() {
                    return Ok(None);
                }
                Ok(Some(Term::abstract_over(
                    binder,
                    next_body.unwrap_or_else(|| body.clone()),
                )))
            }
        }
    }

    fn avoid_names(
        &self,
        old_binder: &Variable,
        new_binder: &Variable,
        body: &Term,
        binders: &[(Variable, Variable)],
    ) -> BTreeSet<Name> {
        let mut avoid = BTreeSet::new();
        for free in body.free_variables() {
            if &free == old_binder {
                continue;
            }
            if let Some(bound) = renamed_binder(&free, binders) {
                if bound.ty == new_binder.ty {
                    avoid.insert(bound.name.clone());
                }
            } else {
                let free = self.instantiate(&free);
                if let Some(replacement) = self.replacements.get(&free) {
                    avoid.extend(
                        replacement
                            .free_variables()
                            .into_iter()
                            .filter(|var| var.ty == new_binder.ty)
                            .map(|var| var.name),
                    );
                } else if free.ty == new_binder.ty {
                    avoid.insert(free.name);
                }
            }
        }
        avoid
    }
}

fn renamed_binder<'a>(var: &Variable, binders: &'a [(Variable, Variable)]) -> Option<&'a Variable> {
    binders
        .iter()
        .rev()
        .find(|(old, _)| old == var)
        .map(|(_, new)| new)
}

fn fresh_binder(var: Variable, avoid: &BTreeSet<Name>) -> Variable {
    if !avoid.contains(&var.name) {
        return var;
    }
    let base = var
        .name
        .component()
        .trim_end_matches(|ch: char| ch == '\'' || ch.is_ascii_digit());
    for index in 0usize.. {
        let name = Name::new(var.name.namespace().to_vec(), format!("{base}{index}"));
        if !avoid.contains(&name) {
            return Variable::new(name, var.ty);
        }
    }
    unreachable!("finite set of names to avoid")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TermSubstError {
    ReplacementType(Variable),
    VariableCollision(Variable),
    Term(TermError),
}

impl From<TermError> for TermSubstError {
    fn from(error: TermError) -> Self {
        Self::Term(error)
    }
}

impl fmt::Display for TermSubstError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReplacementType(var) => {
                write!(f, "replacement has the wrong type for {}", var.name)
            }
            Self::VariableCollision(var) => {
                write!(f, "substitution creates a collision for {}", var.name)
            }
            Self::Term(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for TermSubstError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::hol::opentheory::{sequent::Sequent, theorem::Theorem, types::Type};

    fn variable(name: &str, ty: Type) -> Variable {
        Variable::new(Name::global(name), ty)
    }

    #[test]
    fn type_instantiation_keeps_a_same_named_variable_free() {
        let a = Name::global("A");
        let binder = variable("x", Type::variable(a.clone()));
        let free = variable("x", Type::bool());
        let term = Term::abstract_over(binder, Term::variable(free.clone()));

        let types = TypeSubst::new([(a, Type::bool())]);
        let result = TermSubst::new(types, [])
            .unwrap()
            .apply(&term)
            .unwrap()
            .unwrap();
        let expected = Term::abstract_over(
            variable("fresh", Type::bool()),
            Term::variable(free.clone()),
        );

        assert!(result.alpha_eq(&expected));
        assert_eq!(result.free_variables(), BTreeSet::from([free]));
    }

    #[test]
    fn term_replacements_use_instantiated_keys_and_are_simultaneous() {
        let a = Name::global("A");
        let original = variable("x", Type::variable(a.clone()));
        let x = variable("x", Type::bool());
        let y = variable("y", Type::bool());
        let z = variable("z", Type::bool());
        let term = Term::abstract_over(y.clone(), Term::variable(original));

        let types = TypeSubst::new([(a, Type::bool())]);
        let substitution = TermSubst::new(
            types,
            [
                (x, Term::variable(y.clone())),
                (y.clone(), Term::variable(z)),
            ],
        )
        .unwrap();
        let result = substitution.apply(&term).unwrap().unwrap();
        let expected =
            Term::abstract_over(variable("fresh", Type::bool()), Term::variable(y.clone()));

        assert!(result.alpha_eq(&expected));
        assert_eq!(result.free_variables(), BTreeSet::from([y]));
    }

    #[test]
    fn theorem_substitution_preserves_original_axiom_dependencies() {
        let p = variable("p", Type::bool());
        let q = Term::variable(variable("q", Type::bool()));
        let original = Term::variable(p.clone());
        let axiom = Sequent::new([original.clone()], original).unwrap();
        let theorem = Theorem::axiom(axiom.clone());

        let subst = TermSubst::monomorphic([(p, q.clone())]).unwrap();
        let instantiated = theorem.subst(&subst).unwrap();

        assert_eq!(instantiated.hypotheses(), &[q.clone()]);
        assert_eq!(instantiated.conclusion(), &q);
        assert_eq!(instantiated.axioms(), &BTreeSet::from([axiom]));
    }
}
