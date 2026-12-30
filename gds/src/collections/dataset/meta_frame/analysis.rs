//! Static analysis of a prepared Model. No source binding or row collection.
//! A mark can be appropriate even when the reader relies on an ill-typed edge.
use super::MetaFrame;
use crate::collections::dataset::model::{FormationError, TypedFormation};
use crate::collections::dataset::plan::{dependency::TypedLink, Modality};
use std::collections::BTreeSet;

#[derive(Debug, Clone)]
pub struct FeatureReview {
    pub name: String,
    pub modality: Modality,
    pub ground: String,
    /// Transitive readers at risk if this Feature cannot supply its column.
    pub downstream: BTreeSet<String>,
}

#[derive(Debug, Clone)]
pub struct ModelReview {
    pub model: String,
    /// Proposals remain in authored order, independently of the Plan.
    pub features: Vec<FeatureReview>,
    pub order: Vec<String>,
    pub links: Vec<TypedLink>,
}

impl MetaFrame {
    /// Read a proposed Feature's mark under the current Model Form before Fit.
    /// This judges the mark alone. Plan still decides whether the Feature runs.
    pub fn discriminate(&self, feature: &str) -> Result<TypedFormation<'_>, FormationError> {
        let proposal = self
            .judgment(feature)
            .ok_or_else(|| FormationError::UnknownFeature(feature.into()))?;
        let form = self.schema().ok_or(FormationError::MissingForm)?;
        let mark = proposal
            .featstruct
            .as_ref()
            .ok_or_else(|| FormationError::MissingMark(feature.into()))?;
        form.discriminate(mark)
    }

    /// Observe the Plan before Fit. Final admission still belongs to execution.
    pub fn review(&self) -> ModelReview {
        let dag = self.dependencies();
        let labels = dag.labels();
        let features = self
            .essence()
            .features
            .iter()
            .zip(labels)
            .map(|(marked, name)| FeatureReview {
                name: name.clone(),
                modality: marked.modality,
                ground: marked.derivation.note.clone(),
                downstream: dag.downstream(name),
            })
            .collect();
        ModelReview {
            model: self.model_anchor().to_string(),
            features,
            order: dag.order().into_iter().map(|i| labels[i].clone()).collect(),
            links: self.typed_dependencies(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::{
        parse_featstruct, Feature, JudgmentInput, MeaningSchema, ModelSpec, Plan,
    };

    #[test]
    fn inspect_a_feature_under_two_forms_without_binding_a_source() {
        let tag = Feature::empty().named("tag");
        let mark = parse_featstruct("[pos='noun']").unwrap();
        let meta = MetaFrame::build(
            ModelSpec::features("tagger"),
            None,
            vec![
                JudgmentInput::optional(tag, mark.clone()),
                JudgmentInput::contingent(Feature::empty().named("unmarked")),
            ],
            Plan::from_var("tokens"),
        )
        .unwrap();
        assert_eq!(
            meta.discriminate("tag").unwrap_err(),
            FormationError::MissingForm
        );
        let nouns = meta.with_schema(MeaningSchema::new().atoms("pos", ["noun"]));
        assert_eq!(nouns.discriminate("tag").unwrap().mark(), &mark);
        assert_eq!(
            nouns.discriminate("unmarked").unwrap_err(),
            FormationError::MissingMark("unmarked".into())
        );
        assert_eq!(
            nouns.discriminate("unknown").unwrap_err(),
            FormationError::UnknownFeature("unknown".into())
        );
        let verbs = nouns.with_schema(MeaningSchema::new().atoms("pos", ["verb"]));
        assert!(matches!(
            verbs.discriminate("tag"),
            Err(FormationError::Mark(_))
        ));
        assert_eq!(
            verbs.judgment("tag").unwrap().featstruct.as_ref(),
            Some(&mark)
        );
    }
}
