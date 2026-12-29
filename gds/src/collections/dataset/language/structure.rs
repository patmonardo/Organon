//! Language structure and the document-grounded modules it produces.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::sync::Arc;

use super::module::{CorpusSelection, FeatureJudgment, LanguageModule};
use crate::collections::dataset::feature::featstruct::FeatStruct;
use crate::ml::nlp::sem::{
    evaluate::{Denotation, Model, Valuation},
    logic::{parse, Expression},
};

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

/// Structural content and, when realized from a Feature, its document domain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Structure {
    featstruct: Option<FeatStruct>,
    realization: Option<Arc<(FeatureJudgment, CorpusSelection)>>,
}

impl Structure {
    pub fn new(value: FeatStruct) -> Self {
        Self {
            featstruct: Some(value),
            realization: None,
        }
    }

    pub(crate) fn from_realized_feature(
        featstruct: Option<FeatStruct>,
        judgment: FeatureJudgment,
        selection: CorpusSelection,
    ) -> Self {
        Self {
            featstruct,
            realization: Some(Arc::new((judgment, selection))),
        }
    }

    /// Identity covers the structural mark and the *entire* witnessed domain,
    /// independent of any module name or selection made later.
    pub fn id(&self) -> String {
        let bytes = serde_json::to_vec(self).expect("Structure has only string keys");
        format!("{:x}", Sha256::digest(bytes))
    }

    pub fn selection(&self) -> Option<&CorpusSelection> {
        self.realization.as_deref().map(|(_, selection)| selection)
    }

    pub fn featstruct(&self) -> Option<&FeatStruct> {
        self.featstruct.as_ref()
    }

    /// The realized Feature values, indexed by document in the Structure's domain.
    pub fn feature_judgment(&self) -> Option<&FeatureJudgment> {
        self.realization.as_deref().map(|(judgment, _)| judgment)
    }

    /// Give a realized Boolean Feature a symbol in the receiving language.
    /// Every witnessed Document must have a determinate value.
    pub fn interpret_unary(
        &self,
        predicate: &str,
    ) -> Result<UnaryInterpretation<'_>, InterpretationError> {
        let (judgment, selection) = self
            .realization
            .as_deref()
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

    pub(super) fn project(
        &self,
        keep: impl Fn(&str) -> bool,
    ) -> Option<(FeatureJudgment, CorpusSelection)> {
        let (judgment, selection) = self.realization.as_deref()?;
        let selection = selection.clone().only(keep);
        let mut judgment = judgment.clone();
        judgment
            .values
            .retain(|key, _| selection.documents().contains_key(key));
        Some((judgment, selection))
    }

    pub(crate) fn with_featstruct(&self, value: FeatStruct) -> Self {
        let mut result = self.clone();
        result.featstruct = Some(value);
        result
    }
}
