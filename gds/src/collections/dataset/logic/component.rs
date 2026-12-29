//! The Logic component of a LogicFrame: admitted Language modules and their relations.
//!
//! `system` owns the rules that admit modules and determine their typed edges.

use super::{Calculus, ConsequenceError, FirstOrder, Formula, LogicAdmission, ProofTrace};
use crate::collections::dataset::core::graph::Graph;
use crate::collections::dataset::corpus::{Corpus, CorpusError};
use crate::collections::dataset::language::module::LanguageModule;
use crate::collections::dataset::language::{Language, Structure, UnaryInterpretation};
use crate::collections::dataset::model::appropriateness::{unify_under, Inappropriate, MeaningSchema};
use crate::ml::nlp::sem::{
    evaluate::{Assignment, EvalError},
    logic::{parse, Expression, LogicParser, Variable as LogicVariable},
};

/// The basis for module admission, fixed before any module is judged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogicSpec {
    Dependencies,
    OverCorpus { corpus_id: String },
}

impl LogicSpec {
    /// Local to a saved LogicFrame. Changing admission results leaves the declaration intact.
    pub fn id(&self) -> String {
        match self {
            Self::Dependencies => "logic:dependencies".into(),
            Self::OverCorpus { corpus_id } => format!("logic:over_corpus:{corpus_id}"),
        }
    }

    pub fn corpus_id(&self) -> Option<&str> {
        match self {
            Self::Dependencies => None,
            Self::OverCorpus { corpus_id } => Some(corpus_id),
        }
    }
}

/// The modules admitted in dependency order, and the typed edges among them.
#[derive(Debug, Clone)]
pub struct Logic {
    pub(super) spec: LogicSpec,
    pub(super) modules: Vec<LanguageModule>,
    /// `module -> module it takes something from`.
    pub(super) dag: Graph<String>,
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
    pub fn spec(&self) -> &LogicSpec {
        &self.spec
    }

    /// Check a closed sentence in the language of one unary predicate and equality.
    pub fn satisfies_unary(
        interpretation: &UnaryInterpretation<'_>,
        sentence: &str,
    ) -> Result<bool, EvalError> {
        let sentence = parse(sentence).map_err(|error| EvalError::ParseError(error.to_string()))?;
        if !sentence.free().is_empty() {
            return Err(EvalError::NotApplicable("expected a closed sentence".into()));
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
        let target_value = target.featstruct().ok_or(StructureRefusal::MissingFeatStruct)?;
        let candidate_value = candidate.featstruct().ok_or(StructureRefusal::MissingFeatStruct)?;
        let mut violations = form.check(target_value);
        violations.extend(form.check(candidate_value));
        if !violations.is_empty() {
            return Err(StructureRefusal::Inappropriate(violations));
        }

        let unified = unify_under(Some(form), target_value, candidate_value).ok_or(StructureRefusal::Conflict)?;
        let violations = form.check(&unified);
        if violations.is_empty() {
            Ok(target.with_featstruct(unified))
        } else {
            Err(StructureRefusal::Inappropriate(violations))
        }
    }

    /// Judge a submitted Language against the evidence of this Corpus.
    pub fn evaluate(corpus: &Corpus, language: &Language) -> Result<LogicAdmission, CorpusError> {
        Self::admit_all(language.modules().to_vec(), Some(corpus))
    }

    /// Parse submitted formulas, retaining each parse result or refusal.
    pub fn parse_formulas(formulas: &mut [Formula]) -> usize {
        let parser = LogicParser::new();
        let mut parsed = 0;
        for formula in formulas {
            match parser.parse(&formula.text) {
                Ok(expr) => {
                    formula.expr = Some(expr);
                    formula.error = None;
                    parsed += 1;
                }
                Err(error) => {
                    formula.expr = None;
                    formula.error = Some(error.to_string());
                }
            }
        }
        parsed
    }

    /// Return a proof attempt for each successfully parsed formula.
    pub fn prove_formulas(
        reading: &FirstOrder,
        formulas: &[Formula],
        calculus: Calculus,
    ) -> Result<Vec<ProofTrace>, ConsequenceError> {
        formulas
            .iter()
            .filter(|formula| formula.parsed())
            .map(|formula| reading.prove(formula, &[], calculus))
            .collect()
    }
}

fn in_unary_language(sentence: &Expression, predicate: &str) -> bool {
    use Expression::*;

    let individual = |term: &Expression| {
        matches!(term, Variable(v) if LogicVariable::is_individual_name(v.name()))
    };
    match sentence {
        Application(head, term) => {
            matches!(head.as_ref(), Constant(name) if name == predicate) && individual(term)
        }
        Equality(left, right) => individual(left) && individual(right),
        All(var, body) | Exists(var, body) => {
            LogicVariable::is_individual_name(var.name())
                && in_unary_language(body, predicate)
        }
        Negated(body) => in_unary_language(body, predicate),
        And(left, right) | Or(left, right) | Imp(left, right) | Iff(left, right) => {
            in_unary_language(left, predicate) && in_unary_language(right, predicate)
        }
        _ => false,
    }
}
