//! Which rows witness the named Feature in this stage?
//!
//! The stage fixes the rows. Plan supplies the warrant. A disagreement
//! or conflict prevents reflection. A missing mark leaves a row open.

use super::{FeatStruct, Feature, FeatureEntry, MediatorProvenance};
use crate::collections::dataset::core::frame::{Grounded, Judgment};
use crate::collections::dataset::meta_frame::MetaFrameMaterialization;
use crate::collections::dataset::model::{
    FormationError, Meaning, MeaningSchema, Model, TypedFormation,
};
use crate::collections::dataset::plan::{JudgmentWarrant, Plan, RowScope};

impl<'s, 'p> Judgment<'s, 'p> for Feature {
    type Subject = &'s MetaFrameMaterialization;
    type Predicate = &'p str;
    type Standing = FeatureReflection<'s>;
    type Error = String;

    fn judge(
        subject: Self::Subject,
        predicate: Self::Predicate,
    ) -> Result<Self::Standing, Self::Error> {
        subject.reflect_feature(predicate)
    }
}

impl<'a> Grounded<'a> for FeatureReflection<'_> {
    type Scope = RowScope<'a>;
    type Ground = &'a JudgmentWarrant<'a>;

    fn scope(&'a self) -> Self::Scope {
        self.warrant.scope()
    }

    fn ground(&'a self) -> Self::Ground {
        &self.warrant
    }
}

/// Whether the Model requires the structural constraint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeatStructRequirement {
    Required,
    Optional,
}

/// What the judgment is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Subject {
    /// An assertion that contributes to the Model's accumulated essence.
    #[default]
    Model,
    /// A test of each row, checked against the essence without extending it.
    Row,
}

/// A proposed judgment before Plan assigns a modality. A FeatStruct gives
/// partial structural content. The Feature name addresses the proposal.
#[derive(Debug, Clone)]
pub struct JudgmentInput {
    pub feature: Feature,
    /// Partial structural content to check under the Form.
    pub featstruct: Option<FeatStruct>,
    pub requirement: FeatStructRequirement,
    /// What the mark is said of; [`Subject::Model`] unless set.
    pub subject: Subject,
    pub provenance: Option<MediatorProvenance>,
}

impl JudgmentInput {
    pub fn contingent(feature: Feature) -> Self {
        Self {
            feature,
            featstruct: None,
            requirement: FeatStructRequirement::Optional,
            subject: Subject::Model,
            provenance: None,
        }
    }

    pub fn optional(feature: Feature, featstruct: FeatStruct) -> Self {
        Self {
            featstruct: Some(featstruct),
            ..Self::contingent(feature)
        }
    }

    pub fn required(feature: Feature, featstruct: FeatStruct) -> Self {
        Self {
            requirement: FeatStructRequirement::Required,
            ..Self::optional(feature, featstruct)
        }
    }

    /// Apply this Feature's structural constraint to each row ([`Subject::Row`]).
    pub fn of_each_row(mut self) -> Self {
        self.subject = Subject::Row;
        self
    }

    pub fn with_provenance(mut self, provenance: MediatorProvenance) -> Self {
        self.provenance = Some(provenance);
        self
    }

    /// Read the proposed mark under a Form before preparing a Plan.
    pub fn discriminate<'a>(
        &'a self,
        form: &'a MeaningSchema,
    ) -> Result<TypedFormation<'a>, FormationError> {
        discriminate(
            form,
            self.feature.name().unwrap_or("<unnamed>"),
            self.featstruct.as_ref(),
        )
    }
}

impl FeatureEntry {
    /// Read a saved mark under a Form without changing its recorded standing.
    pub fn discriminate<'a>(
        &'a self,
        form: &'a MeaningSchema,
    ) -> Result<TypedFormation<'a>, FormationError> {
        discriminate(form, &self.name, self.featstruct.as_ref())
    }
}

pub(crate) fn discriminate<'a>(
    form: &'a MeaningSchema,
    name: &str,
    mark: Option<&'a FeatStruct>,
) -> Result<TypedFormation<'a>, FormationError> {
    let mark = mark.ok_or_else(|| FormationError::MissingMark(name.into()))?;
    Model::judge(mark, form)
}

/// Judgment of Reflection over the rows of one appearance. The predicate
/// stays fixed. The warrant retains the Form, Model standing and Preview/Fit
/// scope. Positions belong only to this stage, after its Plan has run.
#[derive(Debug)]
pub struct FeatureReflection<'a> {
    pub warrant: JudgmentWarrant<'a>,
    pub(super) rows: Vec<Option<bool>>,
}

impl MetaFrameMaterialization {
    /// Read a checked row Feature. A refused, unevaluated or disputed
    /// predicate cannot silently supply witnesses for a broader judgment.
    pub fn reflect_feature(&self, name: &str) -> Result<FeatureReflection<'_>, String> {
        FeatureReflection::from_warrant(Plan::judge(self, name)?)
    }
}

impl<'a> FeatureReflection<'a> {
    /// Plan can supply an existing warrant without repeating the judgment.
    pub(crate) fn from_warrant(warrant: JudgmentWarrant<'a>) -> Result<Self, String> {
        let stage = warrant.materialization.ok_or("no appearance for this warrant")?;
        let judgment = warrant.judgment;
        let name = &judgment.feature;
        let evaluation = judgment.evaluation.as_ref().map_err(Clone::clone)?;
        if let Some(disagreement) = evaluation.disagreements.first() {
            return Err(disagreement.ground.clone());
        }
        if let Some(conflict) = warrant.conflicts.first() {
            return Err(conflict.ground.clone());
        }
        let (attribute, _) = judgment.tests.as_ref().ok_or("expected a sort judgment")?;
        let form = warrant.form.ok_or("missing Model Form")?;
        let Some(Meaning::Sort(limit)) = form.entries().get(attribute) else {
            return Err(format!("the Form does not license a sort on `{attribute}`"));
        };
        let domain = form.taxonomy().ok_or("missing taxonomy")?.cases(limit);
        let df = stage.appearance().table().dataframe();
        let truth = df
            .column(name)
            .and_then(|c| c.bool())
            .map_err(|e| e.to_string())?;
        let tested = df
            .column(attribute)
            .and_then(|c| c.str())
            .map_err(|e| e.to_string())?;
        let mut rows = Vec::with_capacity(evaluation.rows);
        for row in 0..evaluation.rows {
            match tested.get(row) {
                None => rows.push(None),
                Some(value) if domain.contains(value) => rows.push(truth.get(row)),
                Some(value) => {
                    return Err(format!("row {row}: `{attribute}` cannot hold `{value}`"))
                }
            }
        }
        Ok(FeatureReflection { warrant, rows })
    }
}

impl FeatureReflection<'_> {
    /// This row. A missing position is an error. A missing mark is open.
    pub fn singular(&self, row: usize) -> Result<Option<bool>, String> {
        self.rows
            .get(row)
            .copied()
            .ok_or_else(|| format!("no row {row} in this appearance"))
    }

    /// Some and not all. Both a positive and a negative witness are required.
    pub fn particular(&self) -> Option<bool> {
        if self.rows.contains(&Some(true)) && self.rows.contains(&Some(false)) {
            Some(true)
        } else if self.rows.is_empty() || self.rows.contains(&None) {
            None
        } else {
            Some(false)
        }
    }

    /// All observed rows. One counterexample suffices to deny this. An
    /// empty or incomplete appearance cannot establish it.
    pub fn universal(&self) -> Option<bool> {
        if self.rows.contains(&Some(false)) {
            Some(false)
        } else if self.rows.is_empty() || self.rows.contains(&None) {
            None
        } else {
            Some(true)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::{
        core::taxonomy::Taxonomy, meta_frame::MetaFrame, EvalMode, Model, ModelSpec, Plan, PlanEnv,
        Table,
    };

    fn nouns() -> Model {
        let taxonomy = Taxonomy::from_edges(
            [("ProperNoun", "Noun"), ("Noun", "Word"), ("Verb", "Word")]
                .map(|(child, parent)| (child.into(), parent.into())),
        )
        .unwrap();
        let form = MeaningSchema::new()
            .with_taxonomy(taxonomy)
            .sort("tag", "Word");
        Model::of_sort("noun", form, "tag", "Noun").unwrap()
    }

    fn stage(tags: &[Option<&str>], mode: EvalMode) -> MetaFrameMaterialization {
        let noun = nouns();
        let input = Table::new("tokens")
            .opt_text(
                "tag",
                tags.iter().map(|tag| tag.map(str::to_owned)).collect(),
            )
            .build_base()
            .unwrap();
        let env = PlanEnv::new()
            .bind_base("tokens", input)
            .with_preview_rows(1);
        MetaFrame::build(
            ModelSpec::features("grammar"),
            None,
            vec![noun.as_feature("is_noun").unwrap()],
            Plan::from_var("tokens"),
        )
        .unwrap()
        .with_schema(noun.schema.unwrap())
        .materialize(&env, mode)
        .unwrap()
    }

    #[test]
    fn the_same_mark_is_judged_of_one_value_and_of_each_observed_subject() {
        let noun = nouns();
        let judgment = noun.sort_judgment().unwrap();
        let tags = [Some("ProperNoun"), Some("Verb"), None];
        let appearance = stage(&tags, EvalMode::Fit);
        let reflection = appearance.reflect_feature("is_noun").unwrap();
        for (row, tag) in tags.iter().enumerate() {
            assert_eq!(
                reflection.singular(row).unwrap(),
                tag.map(|value| judgment.test(value).unwrap())
            );
        }
        assert!(reflection.singular(3).is_err());
        assert_eq!(reflection.particular(), Some(true));
        assert_eq!(reflection.universal(), Some(false));
    }

    #[test]
    fn an_unlicensed_tag_is_not_a_negative_witness() {
        assert!(nouns().sort_judgment().unwrap().test("UnknownTag").is_err());
        let appearance = stage(&[Some("UnknownTag")], EvalMode::Fit);
        assert!(appearance.reflect_feature("is_noun").is_err());
    }

    #[test]
    fn incomplete_or_empty_evidence_cannot_establish_allness() {
        for tags in [&[Some("Noun"), None][..], &[]] {
            let appearance = stage(tags, EvalMode::Fit);
            let reflection = appearance.reflect_feature("is_noun").unwrap();
            assert_eq!(reflection.particular(), None);
            assert_eq!(reflection.universal(), None);
        }
    }

    #[test]
    fn a_preview_can_hide_a_counterexample_to_allness() {
        let tags = [Some("Noun"), Some("Verb")];
        let preview = stage(&tags, EvalMode::Preview);
        let view = preview.reflect_feature("is_noun").unwrap();
        assert_eq!(view.scope().mode, EvalMode::Preview);
        assert_eq!(view.scope().stage.unwrap().rows, 1);
        assert_eq!(view.ground().judgment.feature, "is_noun");
        assert_eq!(view.universal(), Some(true));
        assert_eq!(view.particular(), Some(false));
        let full = stage(&tags, EvalMode::Fit);
        let fit = Feature::judge(&full, "is_noun").unwrap();
        assert_eq!(fit.scope().mode, EvalMode::Fit);
        assert_eq!(fit.scope().stage.unwrap().rows, 2);
        assert_eq!(fit.universal(), Some(false));
        use crate::collections::dataset::{SetOperation, Syllogism};
        assert!(Feature::infer(view, (SetOperation::Union, fit)).is_err());
    }

    #[test]
    fn a_detached_report_keeps_the_evaluation_without_inventing_its_source() {
        let stage = stage(&[Some("Noun"), Some("Verb")], EvalMode::Fit);
        let live = Feature::judge(&stage, "is_noun").unwrap();
        let scope = live.scope();
        assert_eq!(scope.feature.unwrap().added_columns(), ["is_noun"]);
        assert!(scope.plan.unwrap().steps.is_empty());

        let report = stage.judgments();
        let warrant = report
            .warrant(scope.model, scope.form, "is_noun", scope.mode)
            .unwrap();
        assert_eq!(warrant.judgment, live.ground().judgment);
        let detached = warrant.scope();
        assert!(detached.feature.is_none());
        assert!(detached.plan.is_none());
        assert!(detached.stage.is_none());
    }

    #[test]
    fn a_computation_that_disagrees_with_its_mark_cannot_supply_witnesses() {
        let noun = nouns();
        let inverted = noun
            .derive("inverted", |value| value.not())
            .unwrap()
            .with_row_mark(noun.essence.clone().unwrap())
            .as_model("grammar", Plan::from_var("tokens"))
            .unwrap();
        let input = Table::new("tokens")
            .text("tag", ["Verb"])
            .build_base()
            .unwrap();
        let appearance = inverted.process(&input).unwrap();
        let warrant = Plan::judge(&appearance, "inverted").unwrap();
        let evaluation = warrant.ground().judgment.evaluation.as_ref().unwrap();
        assert_eq!(evaluation.disagreements.len(), 1);
        let proposal = warrant.scope().feature.expect("authored Feature");
        assert_eq!(proposal.name, Some("inverted"));
        // The expression negates the provider's column. Its mark still
        // asserts the original sort of the source attribute.
        assert_eq!(proposal.read_columns(), ["noun"]);
        let provider = Plan::judge(&appearance, "noun").unwrap();
        assert_eq!(provider.scope().feature.unwrap().read_columns(), ["tag"]);
        let (attribute, sort) = warrant.judgment.tests.as_ref().unwrap();
        assert_eq!((attribute.as_str(), sort.as_str()), ("tag", "Noun"));
        let dispute = &evaluation.disagreements[0];
        assert_eq!((dispute.row, dispute.value.as_str()), (0, "Verb"));
        assert!(dispute.column_says);
        assert!(!dispute.form_says);
        assert_eq!(
            Feature::judge(&appearance, "inverted").unwrap_err(),
            dispute.ground
        );
        assert!(Plan::judge(&appearance, "absent").is_err());
        assert!(Feature::judge(&appearance, "absent").is_err());
    }
}
