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

//! Derived forward inference rules from OpenTheory's Rule.sml.

use std::collections::{btree_map::Entry, BTreeMap, BTreeSet};
use std::fmt;

use super::{
    name::Name,
    sequent::Sequent,
    term::{Constant, Term, TermKind, Variable},
    term_subst::TermSubst,
    theorem::{InferenceError, Theorem, TypeDefinition},
};

/// Apply an equality of functions to a fixed operand.
pub fn rator(theorem: &Theorem, operand: Term) -> Result<Theorem, InferenceError> {
    Theorem::app(theorem, &Theorem::refl(operand)?)
}

/// Apply a fixed function to an equality of operands.
pub fn rand(function: Term, theorem: &Theorem) -> Result<Theorem, InferenceError> {
    Theorem::app(&Theorem::refl(function)?, theorem)
}

pub fn sym(theorem: &Theorem) -> Result<Theorem, RuleError> {
    let (applied, _) = as_application(theorem.conclusion())?;
    let (operator, left) = as_application(applied)?;
    let reflexivity = Theorem::refl(left.clone())?;
    let equality = Theorem::app(&rand(operator.clone(), theorem)?, &reflexivity)?;
    Ok(Theorem::eq_mp(&equality, &reflexivity)?)
}

pub fn trans(first: &Theorem, second: &Theorem) -> Result<Theorem, RuleError> {
    let (function, _) = as_application(first.conclusion())?;
    let equality = rand(function.clone(), second)?;
    Ok(Theorem::eq_mp(&equality, first)?)
}

pub fn prove_hyp(proof: &Theorem, theorem: &Theorem) -> Result<Theorem, InferenceError> {
    Theorem::eq_mp(&Theorem::deduct_antisym(proof, theorem)?, proof)
}

/// Convert the assertion to the requested alpha-equivalent spelling.
pub fn alpha(sequent: &Sequent, theorem: &Theorem) -> Result<Theorem, RuleError> {
    if sequent != theorem.sequent() {
        return Err(RuleError::NotAlphaEquivalent);
    }
    let mut theorem = if sequent.conclusion() == theorem.conclusion() {
        theorem.clone()
    } else {
        Theorem::eq_mp(&Theorem::refl(sequent.conclusion().clone())?, theorem)?
    };

    for hypothesis in sequent.hypotheses() {
        if !theorem.hypotheses().contains(hypothesis) {
            theorem = prove_hyp(&Theorem::assume(hypothesis.clone())?, &theorem)?;
        }
    }

    if theorem.conclusion() != sequent.conclusion() || theorem.hypotheses() != sequent.hypotheses()
    {
        return Err(RuleError::NotAlphaEquivalent);
    }
    Ok(theorem)
}

pub fn find_alpha(
    theorems: &BTreeSet<Theorem>,
    sequent: &Sequent,
) -> Result<Option<Theorem>, RuleError> {
    let key = Theorem::axiom(sequent.clone());
    theorems
        .get(&key)
        .map(|theorem| alpha(sequent, theorem))
        .transpose()
}

pub fn define_const_list(
    names: impl IntoIterator<Item = (Name, Variable)>,
    theorem: &Theorem,
) -> Result<(Vec<Constant>, Theorem), RuleError> {
    let mut assumptions = BTreeMap::new();
    for hypothesis in theorem.hypotheses() {
        let (left, right) = as_equality(hypothesis)?;
        let TermKind::Variable(variable) = left.kind() else {
            return Err(RuleError::ExpectedDefinitionVariable);
        };
        match assumptions.entry(variable.clone()) {
            Entry::Vacant(entry) => {
                entry.insert(right);
            }
            Entry::Occupied(_) => return Err(RuleError::RepeatedDefinitionVariable),
        }
    }
    if theorem
        .conclusion()
        .free_variables()
        .iter()
        .any(|var| !assumptions.contains_key(var))
    {
        return Err(RuleError::AdditionalFreeVariables);
    }

    let mut constants = Vec::new();
    let mut replacements = Vec::new();
    let mut definitions = Vec::new();
    for (name, var) in names {
        let rhs = assumptions
            .remove(&var)
            .ok_or(RuleError::MissingDefinitionVariable)?;
        let (constant, definition) = Theorem::define_const(name, rhs.clone())?;
        let replacement = Term::constant(constant.clone(), var.ty.clone());
        replacements.push((var, replacement));
        constants.push(constant);
        definitions.push(definition);
    }
    if !assumptions.is_empty() {
        return Err(RuleError::AdditionalAssumptions);
    }

    let substitution = TermSubst::monomorphic(replacements).map_err(InferenceError::from)?;
    let mut theorem = theorem.subst(&substitution)?;
    for definition in definitions {
        theorem = prove_hyp(&definition, &theorem)?;
    }
    Ok((constants, theorem))
}

pub fn define_type_op_legacy(
    name: Name,
    abs: Name,
    rep: Name,
    variables: Vec<Name>,
    existence: &Theorem,
) -> Result<TypeDefinition, RuleError> {
    let mut definition = Theorem::define_type_op(name, abs, rep, variables, existence)?;
    let (_, abs_rep_right) = as_equality(definition.abs_rep.conclusion())?;
    let a = abstraction_body(abs_rep_right)?.clone();
    definition.abs_rep = reduce_equality_application(&definition.abs_rep, a)?;

    let (rep_abs_left, _) = as_equality(definition.rep_abs.conclusion())?;
    let (_, r) = as_equality(abstraction_body(rep_abs_left)?)?;
    definition.rep_abs = sym(&reduce_equality_application(
        &definition.rep_abs,
        r.clone(),
    )?)?;
    Ok(definition)
}

fn reduce_equality_application(theorem: &Theorem, argument: Term) -> Result<Theorem, RuleError> {
    let applied = rator(theorem, argument)?;
    let (operator_left, right) = as_application(applied.conclusion())?;
    let (operator, left) = as_application(operator_left)?;
    let left = rand(operator.clone(), &Theorem::beta_conv(left.clone())?)?;
    let right = Theorem::beta_conv(right.clone())?;
    let equality = Theorem::app(&left, &right)?;
    Ok(Theorem::eq_mp(&equality, &applied)?)
}

fn as_application(term: &Term) -> Result<(&Term, &Term), RuleError> {
    match term.kind() {
        TermKind::Application(function, operand) => Ok((function, operand)),
        _ => Err(RuleError::ExpectedApplication),
    }
}

fn as_equality(term: &Term) -> Result<(&Term, &Term), RuleError> {
    term.as_equality()
        .ok_or(InferenceError::ExpectedEquality.into())
}

fn abstraction_body(term: &Term) -> Result<&Term, RuleError> {
    match term.kind() {
        TermKind::Abstraction(_, body) => Ok(body),
        _ => Err(RuleError::ExpectedAbstraction),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuleError {
    Inference(InferenceError),
    ExpectedApplication,
    ExpectedAbstraction,
    NotAlphaEquivalent,
    ExpectedDefinitionVariable,
    RepeatedDefinitionVariable,
    MissingDefinitionVariable,
    AdditionalFreeVariables,
    AdditionalAssumptions,
}

impl From<InferenceError> for RuleError {
    fn from(error: InferenceError) -> Self {
        Self::Inference(error)
    }
}

impl fmt::Display for RuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Inference(error) => error.fmt(f),
            Self::ExpectedApplication => f.write_str("expected an application"),
            Self::ExpectedAbstraction => f.write_str("expected an abstraction"),
            Self::NotAlphaEquivalent => f.write_str("sequents are not alpha-equivalent"),
            Self::ExpectedDefinitionVariable => {
                f.write_str("definition hypothesis must equate a variable")
            }
            Self::RepeatedDefinitionVariable => {
                f.write_str("repeated variable in definition hypotheses")
            }
            Self::MissingDefinitionVariable => {
                f.write_str("requested variable is absent from definition hypotheses")
            }
            Self::AdditionalFreeVariables => {
                f.write_str("definition theorem has additional free variables")
            }
            Self::AdditionalAssumptions => {
                f.write_str("definition theorem has additional assumptions")
            }
        }
    }
}

impl std::error::Error for RuleError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ml::hol::opentheory::{term::ConstantProvenance, types::Type};

    fn variable(name: &str) -> Variable {
        Variable::new(Name::global(name), Type::bool())
    }

    fn axiom(term: Term) -> Theorem {
        Theorem::axiom(Sequent::new([], term).unwrap())
    }

    #[test]
    fn symmetry_and_transitivity_retain_their_axioms() {
        let p = Term::variable(variable("p"));
        let q = Term::variable(variable("q"));
        let r = Term::variable(variable("r"));
        let pq = axiom(Term::equality(p.clone(), q.clone()).unwrap());
        let qr = axiom(Term::equality(q.clone(), r.clone()).unwrap());

        let qp = sym(&pq).unwrap();
        assert_eq!(qp.conclusion().as_equality(), Some((&q, &p)));
        assert_eq!(qp.axioms(), pq.axioms());

        let pr = trans(&pq, &qr).unwrap();
        assert_eq!(pr.conclusion().as_equality(), Some((&p, &r)));
        assert_eq!(pr.axioms().len(), 2);
        assert!(trans(&pq, &pq).is_err());
    }

    #[test]
    fn proving_a_hypothesis_discharges_it_and_retains_the_proof_axiom() {
        let p = Term::variable(variable("p"));
        let proof = axiom(p.clone());
        let theorem = Theorem::assume(p.clone()).unwrap();
        let result = prove_hyp(&proof, &theorem).unwrap();

        assert_eq!(result.conclusion(), &p);
        assert!(result.hypotheses().is_empty());
        assert_eq!(result.axioms(), proof.axioms());
    }

    #[test]
    fn alpha_lookup_uses_requested_spelling_for_hypothesis_and_conclusion() {
        let x = variable("x");
        let y = variable("y");
        let lhs = Term::abstract_over(x.clone(), Term::variable(x));
        let rhs = Term::abstract_over(y.clone(), Term::variable(y));
        let old = Term::equality(lhs.clone(), lhs).unwrap();
        let new = Term::equality(rhs.clone(), rhs).unwrap();
        let target = Sequent::new([new.clone()], new.clone()).unwrap();
        let theorems = BTreeSet::from([Theorem::assume(old).unwrap()]);

        let result = find_alpha(&theorems, &target).unwrap().unwrap();
        assert_eq!(result.conclusion(), &new);
        assert_eq!(result.hypotheses(), &[new]);
        assert!(result.axioms().is_empty());
    }

    #[test]
    fn constant_list_replaces_inputs_and_discharges_the_definition_hypotheses() {
        let x = variable("x");
        let x = Term::abstract_over(x.clone(), Term::variable(x));
        let rhs = Term::equality(x.clone(), x).unwrap();
        let input = variable("input");
        let hypothesis = Term::equality(Term::variable(input.clone()), rhs.clone()).unwrap();
        let theorem = Theorem::assume(hypothesis).unwrap();

        let (constants, result) =
            define_const_list([(Name::global("c"), input)], &theorem).unwrap();
        let (lhs, result_rhs) = result.conclusion().as_equality().unwrap();
        assert_eq!(lhs, &Term::constant(constants[0].clone(), Type::bool()));
        assert_eq!(result_rhs, &rhs);
        assert_eq!(
            constants[0].provenance(),
            &ConstantProvenance::Definition(rhs)
        );
        assert!(result.hypotheses().is_empty());
        assert!(result.axioms().is_empty());
        assert_eq!(
            define_const_list([], &theorem),
            Err(RuleError::AdditionalAssumptions)
        );
    }

    #[test]
    fn legacy_type_definition_beta_reduces_the_rules_and_reverses_rep_abs() {
        let variable = variable("x");
        let identity = Term::abstract_over(variable.clone(), Term::variable(variable.clone()));
        let truth = Term::equality(identity.clone(), identity).unwrap();
        let predicate = Term::abstract_over(variable, truth.clone());
        let existence = axiom(Term::apply(predicate.clone(), truth).unwrap());

        let definition = define_type_op_legacy(
            Name::global("test_type"),
            Name::global("abs"),
            Name::global("rep"),
            vec![],
            &existence,
        )
        .unwrap();
        let (_, abs_rep_rhs) = definition.abs_rep.conclusion().as_equality().unwrap();
        assert!(matches!(abs_rep_rhs.kind(), TermKind::Variable(_)));
        let (rep_abs_lhs, rep_abs_rhs) = definition.rep_abs.conclusion().as_equality().unwrap();
        let (_, representation) = rep_abs_rhs.as_equality().unwrap();
        assert!(matches!(representation.kind(), TermKind::Variable(_)));
        assert!(rep_abs_lhs.alpha_eq(&Term::apply(predicate, representation.clone()).unwrap()));
        assert_eq!(definition.abs_rep.axioms(), existence.axioms());
        assert_eq!(definition.rep_abs.axioms(), existence.axioms());
    }
}
