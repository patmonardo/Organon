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

//! Primitive HOL theorem construction from Thm.sml.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::fmt;
use std::sync::Arc;

use super::{
    command::Command,
    name::Name,
    object_data::ObjectData as Data,
    proof::{self, ProofStep},
    sequent::{NonBooleanSequent, Sequent},
    term::{Constant, ConstantProvenance, Term, TermError, TermKind, Variable},
    term_subst::{TermSubst, TermSubstError},
    types::{Type, TypeOp},
};

#[derive(Clone, Debug)]
pub struct Theorem {
    axioms: BTreeSet<Sequent>,
    sequent: Sequent,
    pub(super) proof: Option<Arc<ProofStep>>,
}

impl Theorem {
    fn new(
        axioms: BTreeSet<Sequent>,
        hypotheses: impl IntoIterator<Item = Term>,
        conclusion: Term,
    ) -> Result<Self, InferenceError> {
        Ok(Self {
            axioms,
            sequent: Sequent::new(hypotheses, conclusion)?,
            proof: None,
        })
    }

    pub fn axioms(&self) -> &BTreeSet<Sequent> {
        &self.axioms
    }

    pub fn sequent(&self) -> &Sequent {
        &self.sequent
    }

    pub fn hypotheses(&self) -> &[Term] {
        self.sequent.hypotheses()
    }

    pub fn conclusion(&self) -> &Term {
        self.sequent.conclusion()
    }

    pub fn axiom(sequent: Sequent) -> Self {
        Self {
            axioms: BTreeSet::from([sequent.clone()]),
            sequent,
            proof: None,
        }
    }

    pub fn assume(term: Term) -> Result<Self, InferenceError> {
        Ok(Self::new(BTreeSet::new(), [term.clone()], term.clone())?
            .record(Command::Assume, || vec![Data::Term(term)]))
    }

    pub fn refl(term: Term) -> Result<Self, InferenceError> {
        Ok(Self::new(
            BTreeSet::new(),
            [],
            Term::equality(term.clone(), term.clone())?,
        )?
        .record(Command::Refl, || vec![Data::Term(term)]))
    }

    pub fn abs(variable: Variable, theorem: &Self) -> Result<Self, InferenceError> {
        let (left, right) = theorem.equality_terms()?;
        if theorem
            .hypotheses()
            .iter()
            .any(|term| term.free_variables().contains(&variable))
        {
            return Err(InferenceError::FreeInHypothesis);
        }
        let conclusion = Term::equality(
            Term::abstract_over(variable.clone(), left.clone()),
            Term::abstract_over(variable.clone(), right.clone()),
        )?;
        Ok(Self::new(
            theorem.axioms.clone(),
            theorem.hypotheses().iter().cloned(),
            conclusion,
        )?
        .record(Command::AbsThm, || {
            vec![Data::Var(variable), Data::Thm(theorem.clone())]
        }))
    }

    pub fn app(function: &Self, argument: &Self) -> Result<Self, InferenceError> {
        let (left_function, right_function) = function.equality_terms()?;
        let (left_argument, right_argument) = argument.equality_terms()?;
        let conclusion = Term::equality(
            Term::apply(left_function.clone(), left_argument.clone())?,
            Term::apply(right_function.clone(), right_argument.clone())?,
        )?;
        Ok(Self::new(
            function.union_axioms(argument),
            function
                .hypotheses()
                .iter()
                .chain(argument.hypotheses())
                .cloned(),
            conclusion,
        )?
        .record(Command::AppThm, || {
            vec![Data::Thm(function.clone()), Data::Thm(argument.clone())]
        }))
    }

    pub fn beta_conv(term: Term) -> Result<Self, InferenceError> {
        let TermKind::Application(function, argument) = term.kind() else {
            return Err(InferenceError::ExpectedBetaRedex);
        };
        let TermKind::Abstraction(variable, body) = function.kind() else {
            return Err(InferenceError::ExpectedBetaRedex);
        };
        let substitution = TermSubst::monomorphic([(variable.clone(), argument.clone())])?;
        let reduced = substitution.apply(body)?.unwrap_or_else(|| body.clone());
        Ok(
            Self::new(BTreeSet::new(), [], Term::equality(term.clone(), reduced)?)?
                .record(Command::BetaConv, || vec![Data::Term(term)]),
        )
    }

    pub fn deduct_antisym(left: &Self, right: &Self) -> Result<Self, InferenceError> {
        let hypotheses = left
            .hypotheses()
            .iter()
            .filter(|term| !term.alpha_eq(right.conclusion()))
            .chain(
                right
                    .hypotheses()
                    .iter()
                    .filter(|term| !term.alpha_eq(left.conclusion())),
            )
            .cloned();
        Ok(Self::new(
            left.union_axioms(right),
            hypotheses,
            Term::equality(left.conclusion().clone(), right.conclusion().clone())?,
        )?
        .record(Command::DeductAntisym, || {
            vec![Data::Thm(left.clone()), Data::Thm(right.clone())]
        }))
    }

    pub fn eq_mp(equality: &Self, premise: &Self) -> Result<Self, InferenceError> {
        let (left, right) = equality.equality_terms()?;
        if !left.alpha_eq(premise.conclusion()) {
            return Err(InferenceError::PremiseMismatch);
        }
        Ok(Self::new(
            equality.union_axioms(premise),
            equality
                .hypotheses()
                .iter()
                .chain(premise.hypotheses())
                .cloned(),
            right.clone(),
        )?
        .record(Command::EqMp, || {
            vec![Data::Thm(equality.clone()), Data::Thm(premise.clone())]
        }))
    }

    /// Instantiate the asserted sequent while retaining the original axiom dependencies.
    pub fn subst(&self, substitution: &TermSubst) -> Result<Self, InferenceError> {
        let mut changed = false;
        let hypotheses = self
            .hypotheses()
            .iter()
            .map(|term| {
                Ok(match substitution.apply(term)? {
                    Some(term) => {
                        changed = true;
                        term
                    }
                    None => term.clone(),
                })
            })
            .collect::<Result<Vec<_>, TermSubstError>>()?;
        let conclusion = substitution.apply(self.conclusion())?;
        if !changed && conclusion.is_none() {
            return Ok(self.clone());
        }
        Ok(Self::new(
            self.axioms.clone(),
            hypotheses,
            conclusion.unwrap_or_else(|| self.conclusion().clone()),
        )?
        .record(Command::Subst, || {
            vec![
                proof::substitution_data(substitution),
                Data::Thm(self.clone()),
            ]
        }))
    }

    pub fn define_const(name: Name, term: Term) -> Result<(Constant, Self), InferenceError> {
        if !term.free_variables().is_empty() {
            return Err(InferenceError::OpenDefinition);
        }
        if !term.type_variables().is_subset(&term.ty().variables()) {
            return Err(InferenceError::ExtraTypeVariables);
        }
        let constant =
            Constant::with_provenance(name, ConstantProvenance::Definition(term.clone()));
        let lhs = Term::constant(constant.clone(), term.ty().clone());
        let theorem = Self::new(BTreeSet::new(), [], Term::equality(lhs, term.clone())?)?
            .record(Command::DefineConst, || {
                vec![Data::Name(constant.name().clone()), Data::Term(term)]
            });
        Ok((constant, theorem))
    }

    pub fn define_type_op(
        name: Name,
        abs_name: Name,
        rep_name: Name,
        type_variables: Vec<Name>,
        existence: &Self,
    ) -> Result<TypeDefinition, InferenceError> {
        if !existence.hypotheses().is_empty() {
            return Err(InferenceError::ExistenceHasHypotheses);
        }
        let TermKind::Application(predicate, witness) = existence.conclusion().kind() else {
            return Err(InferenceError::ExpectedExistenceApplication);
        };
        if !predicate.free_variables().is_empty() {
            return Err(InferenceError::OpenDefinition);
        }
        let supplied: BTreeSet<_> = type_variables.iter().cloned().collect();
        if supplied.len() != type_variables.len() || supplied != predicate.type_variables() {
            return Err(InferenceError::TypeVariableMismatch);
        }

        let abstract_arguments = type_variables.iter().cloned().map(Type::variable).collect();
        let operator = TypeOp::defined(name, predicate.clone(), type_variables);
        let abstract_type = Type::operator(operator.clone(), abstract_arguments);
        let representation_type = witness.ty().clone();
        let abs =
            Constant::with_provenance(abs_name, ConstantProvenance::Abstraction(operator.clone()));
        let rep = Constant::with_provenance(
            rep_name,
            ConstantProvenance::Representation(operator.clone()),
        );
        let abs_term = Term::constant(
            abs.clone(),
            Type::function(representation_type.clone(), abstract_type.clone()),
        );
        let rep_term = Term::constant(
            rep.clone(),
            Type::function(abstract_type.clone(), representation_type.clone()),
        );

        let a = Variable::new(Name::global("a"), abstract_type);
        let a_term = Term::variable(a.clone());
        let abs_rep = Term::apply(
            abs_term.clone(),
            Term::apply(rep_term.clone(), a_term.clone())?,
        )?;
        let abs_rep = Self::new(
            existence.axioms.clone(),
            [],
            Term::equality(
                Term::abstract_over(a.clone(), abs_rep),
                Term::abstract_over(a, a_term),
            )?,
        )?;

        let r = Variable::new(Name::global("r"), representation_type);
        let r_term = Term::variable(r.clone());
        let rep_abs = Term::apply(rep_term, Term::apply(abs_term, r_term.clone())?)?;
        let equation = Term::equality(rep_abs, r_term.clone())?;
        let predicate = Term::apply(predicate.clone(), r_term)?;
        let rep_abs = Self::new(
            existence.axioms.clone(),
            [],
            Term::equality(
                Term::abstract_over(r.clone(), equation),
                Term::abstract_over(r, predicate),
            )?,
        )?;

        Ok(TypeDefinition {
            operator,
            abs,
            rep,
            abs_rep,
            rep_abs,
        })
    }

    fn record(mut self, command: Command, arguments: impl FnOnce() -> Vec<Data>) -> Self {
        if proof::recording() {
            self.proof = Some(Arc::new(ProofStep {
                command,
                arguments: arguments(),
            }));
        }
        self
    }

    fn equality_terms(&self) -> Result<(&Term, &Term), InferenceError> {
        self.conclusion()
            .as_equality()
            .ok_or(InferenceError::ExpectedEquality)
    }

    fn union_axioms(&self, other: &Self) -> BTreeSet<Sequent> {
        self.axioms.union(&other.axioms).cloned().collect()
    }
}

/// OpenTheory compares the asserted sequents. The axioms remain available independently.
impl Ord for Theorem {
    fn cmp(&self, other: &Self) -> Ordering {
        self.sequent.cmp(&other.sequent)
    }
}

impl PartialOrd for Theorem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Theorem {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Theorem {}

#[derive(Clone, Debug)]
pub struct TypeDefinition {
    pub operator: TypeOp,
    pub abs: Constant,
    pub rep: Constant,
    pub abs_rep: Theorem,
    pub rep_abs: Theorem,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InferenceError {
    NonBoolean(NonBooleanSequent),
    Term(TermError),
    Substitution(TermSubstError),
    ExpectedEquality,
    FreeInHypothesis,
    ExpectedBetaRedex,
    PremiseMismatch,
    OpenDefinition,
    ExtraTypeVariables,
    ExistenceHasHypotheses,
    ExpectedExistenceApplication,
    TypeVariableMismatch,
}

impl From<NonBooleanSequent> for InferenceError {
    fn from(error: NonBooleanSequent) -> Self {
        Self::NonBoolean(error)
    }
}

impl From<TermError> for InferenceError {
    fn from(error: TermError) -> Self {
        Self::Term(error)
    }
}

impl From<TermSubstError> for InferenceError {
    fn from(error: TermSubstError) -> Self {
        Self::Substitution(error)
    }
}

impl fmt::Display for InferenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonBoolean(error) => error.fmt(f),
            Self::Term(error) => error.fmt(f),
            Self::Substitution(error) => error.fmt(f),
            Self::ExpectedEquality => f.write_str("expected an equality theorem"),
            Self::FreeInHypothesis => f.write_str("abstraction variable is free in a hypothesis"),
            Self::ExpectedBetaRedex => {
                f.write_str("expected a lambda abstraction applied to an argument")
            }
            Self::PremiseMismatch => {
                f.write_str("premise is not alpha-equivalent to the left side of the equality")
            }
            Self::OpenDefinition => f.write_str("definition has free term variables"),
            Self::ExtraTypeVariables => {
                f.write_str("definition has type variables absent from its result type")
            }
            Self::ExistenceHasHypotheses => {
                f.write_str("type definition requires an existence theorem without hypotheses")
            }
            Self::ExpectedExistenceApplication => {
                f.write_str("expected a predicate applied to its witness")
            }
            Self::TypeVariableMismatch => {
                f.write_str("type parameters must list the predicate type variables exactly once")
            }
        }
    }
}

impl std::error::Error for InferenceError {}
