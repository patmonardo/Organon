//! Which Language modules does the evidence in this Corpus admit?
//!
//! Admission checks the modules in order against the current Corpus.
//! The result keeps the admitted Logic and the grounds of refusal.

use super::{Logic, LogicAdmission, LogicSpec, ModuleRefusal};
use crate::collections::dataset::core::frame::{Concept, Grounded, Judgment};
use crate::collections::dataset::core::graph::Graph;
use crate::collections::dataset::corpus::{Corpus, CorpusError};
use crate::collections::dataset::language::{Language, Structure, UnaryInterpretation};
use crate::collections::dataset::model::{unify_under, Inappropriate, MeaningSchema};
use crate::ml::nlp::sem::{
    evaluate::{Assignment, EvalError},
    logic::{parse, Expression, Variable as LogicVariable},
};

impl<'s, 'p> Judgment<'s, 'p> for Logic {
    type Subject = &'s Language;
    type Predicate = &'p Corpus;
    type Standing = LogicAdmission;
    type Error = CorpusError;

    fn judge(
        subject: Self::Subject,
        predicate: Self::Predicate,
    ) -> Result<Self::Standing, Self::Error> {
        Self::evaluate(predicate, subject)
    }
}

impl<'a> Grounded<'a> for LogicAdmission {
    type Scope = &'a LogicSpec;
    type Ground = AdmissionGround<'a>;

    fn scope(&'a self) -> Self::Scope {
        self.logic.conceive().spec
    }

    fn ground(&'a self) -> Self::Ground {
        AdmissionGround {
            dependencies: self.logic.conceive().dependencies,
            refused: &self.refused,
        }
    }
}

/// The providers for admitted modules and the reason for each refusal.
pub struct AdmissionGround<'a> {
    pub dependencies: &'a Graph<String>,
    pub refused: &'a [ModuleRefusal],
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StructureRefusal {
    #[error("Structure violates the Model Form: {0:?}")]
    Inappropriate(Vec<Inappropriate>),
    #[error("the Structures cannot be unified")]
    Conflict,
    #[error("Structure has no feature structure to evaluate")]
    MissingFeatStruct,
}

impl Logic {
    /// Check a closed sentence in the language of one unary predicate and equality.
    pub fn satisfies_unary(
        interpretation: &UnaryInterpretation<'_>,
        sentence: &str,
    ) -> Result<bool, EvalError> {
        let sentence = parse(sentence).map_err(|error| EvalError::ParseError(error.to_string()))?;
        if !sentence.free().is_empty() {
            return Err(EvalError::NotApplicable(
                "expected a closed sentence".into(),
            ));
        }
        if !in_unary_language(&sentence, interpretation.predicate()) {
            return Err(EvalError::NotApplicable(format!(
                "expected a first-order sentence over unary predicate `{}` and equality",
                interpretation.predicate()
            )));
        }
        let model = interpretation.model();
        model
            .satisfy(&sentence, &Assignment::new(model.domain().clone()))?
            .as_bool()
            .ok_or_else(|| EvalError::NotApplicable("expected a truth value".into()))
    }

    /// Evaluate the compatibility of two Structures under the Model's Form.
    pub fn evaluate_structure(
        form: &MeaningSchema,
        target: &Structure,
        candidate: &Structure,
    ) -> Result<Structure, StructureRefusal> {
        let target_value = target
            .featstruct()
            .ok_or(StructureRefusal::MissingFeatStruct)?;
        let candidate_value = candidate
            .featstruct()
            .ok_or(StructureRefusal::MissingFeatStruct)?;
        let mut violations = form.check(target_value);
        violations.extend(form.check(candidate_value));
        if !violations.is_empty() {
            return Err(StructureRefusal::Inappropriate(violations));
        }

        let unified = unify_under(Some(form), target_value, candidate_value)
            .ok_or(StructureRefusal::Conflict)?;
        let violations = form.check(&unified);
        if violations.is_empty() {
            Ok(target.with_featstruct(unified))
        } else {
            Err(StructureRefusal::Inappropriate(violations))
        }
    }

    /// Judge a submitted Language against the evidence of this Corpus.
    pub fn evaluate(corpus: &Corpus, language: &Language) -> Result<LogicAdmission, CorpusError> {
        Self::admit_all(language.conceive().modules.to_vec(), Some(corpus))
    }
}

fn in_unary_language(sentence: &Expression, predicate: &str) -> bool {
    use Expression::*;

    let individual = |term: &Expression| matches!(term, Variable(v) if LogicVariable::is_individual_name(v.name()));
    match sentence {
        Application(head, term) => {
            matches!(head.as_ref(), Constant(name) if name == predicate) && individual(term)
        }
        Equality(left, right) => individual(left) && individual(right),
        All(var, body) | Exists(var, body) => {
            LogicVariable::is_individual_name(var.name()) && in_unary_language(body, predicate)
        }
        Negated(body) => in_unary_language(body, predicate),
        And(left, right) | Or(left, right) | Imp(left, right) | Iff(left, right) => {
            in_unary_language(left, predicate) && in_unary_language(right, predicate)
        }
        _ => false,
    }
}
