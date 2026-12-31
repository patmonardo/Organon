//! The Structure and its interpretations share a witnessed domain.

pub use super::concept::Structure;
pub use super::syllogism::{InterpretationError, UnaryInterpretation};

use super::{CorpusSelection, FeatureJudgment};
use crate::collections::dataset::{
    core::{frame::Judgment, table::Rows},
    corpus::{verify_document_text, Corpus, CorpusError, DOCUMENT_COL_FILEID},
    feature::{Feature, JudgmentInput},
    meta_frame::{MetaFrameError, MetaFrameMaterialization},
    model::{seed::one_test, FormationError, MeaningSchema, Model},
    plan::EvalMode,
};

#[derive(Debug, thiserror::Error)]
pub enum StructureError {
    #[error("a complete Fit stage is required")]
    IncompleteStage,
    #[error("cannot reflect Feature `{0}`: {1}")]
    Reflection(String, String),
    #[error("expected a Boolean row judgment with one sort mark")]
    NotSortPredicate,
    #[error("the Structure must cover exactly the current Corpus witnesses")]
    DomainMismatch,
    #[error("the sort judgment disagrees with the saved value for document `{0}`")]
    Disagreement(String),
    #[error("no document supplies a determinate judgment")]
    NoEvidence,
    #[error(transparent)]
    Corpus(#[from] CorpusError),
    #[error(transparent)]
    Model(#[from] MetaFrameError),
    #[error(transparent)]
    Formation(#[from] FormationError),
}

impl CorpusSelection {
    /// A stage may reorder rows. Require every selected document exactly
    /// once and return its key in the order of the appearance.
    fn witnessed_keys(&self, rows: &Rows<'_>) -> Result<Vec<String>, StructureError> {
        if rows.len() != self.documents().len() {
            return Err(StructureError::DomainMismatch);
        }
        let ids = rows.text(DOCUMENT_COL_FILEID).map_err(CorpusError::from)?;
        let texts = rows.text("text").map_err(CorpusError::from)?;
        let mut seen = std::collections::HashSet::new();
        for (id, text) in ids.iter().zip(texts) {
            let hash = self
                .documents()
                .get(id)
                .ok_or(StructureError::DomainMismatch)?;
            if !seen.insert(id) {
                return Err(CorpusError::DuplicateFileId(id.clone()).into());
            }
            verify_document_text(id, &text, hash)?;
        }
        Ok(ids)
    }
}

impl Structure {
    /// Lift a checked Feature into Language. The FeatStruct supplies the mark,
    /// the Corpus supplies document identity, and Feature judges each row.
    /// Unknown rows remain open even if the physical column has a default.
    pub fn from_feature(
        corpus: &Corpus,
        stage: &MetaFrameMaterialization,
        feature: &str,
    ) -> Result<Self, StructureError> {
        if stage.mode() != EvalMode::Fit {
            return Err(StructureError::IncompleteStage);
        }
        let refused = |reason| StructureError::Reflection(feature.to_owned(), reason);
        let reflection = Feature::judge(stage, feature).map_err(refused)?;
        let proposal = stage
            .meta_frame()
            .judgment(feature)
            .ok_or(StructureError::NotSortPredicate)?;
        if !stage.admission().is_admitted(feature)
            || !proposal
                .feature
                .added_columns()
                .iter()
                .any(|name| name == feature)
        {
            return Err(refused(
                "expected an admitted Feature producing its own column".into(),
            ));
        }
        let record = reflection
            .warrant
            .stage
            .ok_or(StructureError::IncompleteStage)?;
        let mark = proposal
            .featstruct
            .as_ref()
            .ok_or(StructureError::NotSortPredicate)?;

        let selection = CorpusSelection::of(corpus)?;
        let rows = Rows::of("language", "feature", stage.appearance().table());
        let ids = selection.witnessed_keys(&rows)?;
        let mut values = std::collections::BTreeMap::new();
        for (row, id) in ids.into_iter().enumerate() {
            let value = reflection.singular(row).map_err(refused)?;
            values.insert(id, value.map(|v| v.to_string()));
        }
        let judgment = FeatureJudgment {
            model: record.model.clone(),
            feature: feature.to_owned(),
            stage_end: record.end.clone(),
            data_type: "bool".into(),
            values,
            inference: None,
        };
        Ok(Self::from_realized_feature(
            Some(mark.clone()),
            judgment,
            selection,
        ))
    }

    /// Reconsider a witnessed sort mark under a receiving Form. Check the
    /// original documents first, then compile a fresh predicate over the
    /// Form's cases. The predicate can be applied to previously unseen rows.
    /// This does not reconstruct the original Feature's authored steps.
    pub fn as_feature(
        &self,
        corpus: &Corpus,
        form: &MeaningSchema,
        name: &str,
    ) -> Result<JudgmentInput, StructureError> {
        let judgment = self
            .feature_judgment()
            .filter(|j| j.data_type == "bool" && j.inference.is_none())
            .ok_or(StructureError::NotSortPredicate)?;
        let (attribute, sort) = self
            .featstruct()
            .and_then(one_test)
            .ok_or(StructureError::NotSortPredicate)?;
        let selection = CorpusSelection::of(corpus)?;
        if self.selection() != Some(&selection)
            || !judgment.values.keys().eq(selection.documents().keys())
        {
            return Err(StructureError::DomainMismatch);
        }
        let model = Model::of_sort(&judgment.model, form.clone(), &attribute, &sort)?;
        let predicate = model.sort_judgment()?;
        let rows = Rows::of("language", "documents", corpus.dataset().table());
        let ids = selection.witnessed_keys(&rows)?;
        let observations = rows.opt_text(&attribute).map_err(CorpusError::from)?;
        let mut witnessed = false;
        for (id, observed) in ids.into_iter().zip(observations) {
            let expected = observed.as_deref().map(|v| predicate.test(v)).transpose()?;
            if judgment.values[&id].as_deref() != expected.map(|v| if v { "true" } else { "false" })
            {
                return Err(StructureError::Disagreement(id));
            }
            witnessed |= expected.is_some();
        }
        if !witnessed {
            return Err(StructureError::NoEvidence);
        }
        Ok(predicate.as_feature(name))
    }
}
