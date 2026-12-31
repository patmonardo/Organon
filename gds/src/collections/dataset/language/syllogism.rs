//! Interpret a witnessed judgment or pass it on as a Language module.

use super::{CorpusSelection, FeatureJudgment, Language, LanguageModule, Structure};
use crate::collections::dataset::core::frame::{Syllogism, Synthesis};
use crate::collections::dataset::logic::Logic;
use crate::ml::nlp::sem::{
    evaluate::{Denotation, EvalError, Model, Valuation},
    logic::{parse, Expression},
};

impl<'s, 'p> Syllogism<'s, 'p> for Language {
    type Mediation = &'p str;
    type Conclusion = bool;
    type InferenceError = EvalError;

    /// Does this closed sentence follow in the witnessed interpretation?
    fn infer(
        premise: Self::Standing,
        mediation: Self::Mediation,
    ) -> Result<Synthesis<'s, 'p, Self>, Self::InferenceError> {
        let conclusion = Logic::satisfies_unary(&premise, mediation)?;
        Ok(Synthesis::new(premise, mediation, conclusion))
    }
}

/// A unary predicate interpreted over the Documents witnessed by a Structure.
/// The borrowed judgment and selection retain the grounds of the interpretation.
#[derive(Debug)]
pub struct UnaryInterpretation<'a> {
    predicate: String,
    judgment: &'a FeatureJudgment,
    selection: &'a CorpusSelection,
    model: Model,
}

impl<'a> UnaryInterpretation<'a> {
    pub fn predicate(&self) -> &str {
        &self.predicate
    }

    pub fn judgment(&self) -> &'a FeatureJudgment {
        self.judgment
    }

    pub fn selection(&self) -> &'a CorpusSelection {
        self.selection
    }

    pub(crate) fn model(&self) -> &Model {
        &self.model
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum InterpretationError {
    #[error("the Structure has no realized Feature judgment")]
    Unrealized,
    #[error("`{0}` is not a constant symbol usable as a unary predicate")]
    InvalidPredicate(String),
    #[error("Feature `{0}` is not Boolean")]
    NonBoolean(String),
    #[error("the Feature values must cover exactly the witnessed Documents")]
    DomainMismatch,
    #[error("the interpretation needs at least one Document")]
    EmptyDomain,
    #[error("Document `{0}` has no determinate Boolean judgment")]
    Undetermined(String),
    #[error(transparent)]
    Semantics(#[from] crate::ml::nlp::sem::evaluate::EvalError),
}

impl Structure {
    /// Give a realized Boolean Feature a symbol in the receiving language.
    /// Every witnessed Document must have a determinate value.
    pub fn interpret_unary(
        &self,
        predicate: &str,
    ) -> Result<UnaryInterpretation<'_>, InterpretationError> {
        let (judgment, selection) = self
            .feature_judgment()
            .zip(self.selection())
            .ok_or(InterpretationError::Unrealized)?;
        let application = Expression::app(Expression::constant(predicate), Expression::var("x"));
        if !matches!(parse(&format!("{predicate}(x)")), Ok(expr) if expr == application) {
            return Err(InterpretationError::InvalidPredicate(predicate.to_owned()));
        }
        if judgment.data_type != "bool" {
            return Err(InterpretationError::NonBoolean(judgment.feature.clone()));
        }
        let documents = selection.documents();
        if !documents.keys().eq(judgment.values.keys()) {
            return Err(InterpretationError::DomainMismatch);
        }
        if documents.is_empty() {
            return Err(InterpretationError::EmptyDomain);
        }
        let mut extension = std::collections::BTreeSet::new();
        for (document, value) in &judgment.values {
            match value.as_deref() {
                Some("true") => {
                    extension.insert(vec![document.clone()]);
                }
                Some("false") => {}
                _ => return Err(InterpretationError::Undetermined(document.clone())),
            }
        }
        let mut valuation = Valuation::new();
        valuation.set(predicate, Denotation::Relation(extension));
        let model = Model::new(documents.keys().cloned().collect(), valuation)?;
        Ok(UnaryInterpretation {
            predicate: predicate.to_owned(),
            judgment,
            selection,
            model,
        })
    }

    /// Produce a module over the entire realized document domain.
    pub fn module(&self, id: impl Into<String>) -> Option<LanguageModule> {
        self.module_where(id, |_| true)
    }

    /// Produce a module for the selected documents in this Structure's domain.
    pub fn module_where(
        &self,
        id: impl Into<String>,
        keep: impl Fn(&str) -> bool,
    ) -> Option<LanguageModule> {
        let (judgment, selection) = self.project(keep)?;
        Some(
            LanguageModule::from_feature_judgment(id, judgment, selection)
                .with_origin(self.clone()),
        )
    }
}
