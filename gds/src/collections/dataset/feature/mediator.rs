//! A [`SeedMediator`] carries one determination of a viable Seed forward
//! with the subjects that support it. It works before stage execution.
//!
//! Mediator bindings, provenance, and the current frame-level relation report.
//!
//! `MetaFrameMaterialization::mediation` builds the report from actual Feature
//! admissions. The remaining stage-specific types here are older vocabulary
//! and do not control preparation or execution.

use super::{FeatStruct, FeatValue};
use crate::collections::dataset::core::frame::Grounded;
use crate::collections::dataset::model::{Meaning, ModelPrinciple, Row, SeedJudgment, SeedViability};

/// From a viable principle to a particular condition for a Corpus layer.
/// Keep the entire judgment. A witness must support the whole Seed, even
/// when only one of its attributes supplies the layer's sort.
#[derive(Debug)]
pub struct SeedMediator<'a> {
    judgment: &'a SeedJudgment<'a>,
    accepted: ModelPrinciple,
    attribute: &'a str,
    sort: &'a str,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum MediationRefusal {
    #[error("the Seed has no viable judgment ({0:?})")]
    NotViable(SeedViability),
    #[error("the Seed does not determine a sort at `{0}`")]
    NoSort(String),
}

impl<'a> SeedMediator<'a> {
    /// The attribute must be a sort in the Form and stated in the Seed.
    pub fn new(judgment: &'a SeedJudgment<'a>, attribute: &str) -> Result<Self, MediationRefusal> {
        let accepted = judgment.accepted_principle().map_err(MediationRefusal::NotViable)?;
        let principle = judgment.scope();
        let missing = || MediationRefusal::NoSort(attribute.to_owned());
        let Some((name, Meaning::Sort(_))) = principle.form().entries().get_key_value(attribute) else {
            return Err(missing());
        };
        let FeatStruct::Dict(seed) = principle.seed() else {
            return Err(missing());
        };
        let Some(FeatValue::Text(sort)) = seed.get(name) else {
            return Err(missing());
        };
        Ok(Self {
            judgment,
            accepted,
            attribute: name,
            sort,
        })
    }

    pub fn principle(&self) -> &ModelPrinciple {
        &self.accepted
    }

    pub fn judgment(&self) -> &'a SeedJudgment<'a> {
        self.judgment
    }

    pub fn attribute(&self) -> &'a str {
        self.attribute
    }

    pub fn sort(&self) -> &'a str {
        self.sort
    }

    pub fn witnesses(&self) -> impl Iterator<Item = &Row> {
        self.judgment.witnesses()
    }
}

// Original import path for Feature bindings.
pub use super::concept::FeatureId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MediatorKind {
    Model,
    Feature,
    /// Logical plan mediator (not a raw data execution plan).
    Plan,
}

impl MediatorKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Model => "model",
            Self::Feature => "feature",
            Self::Plan => "plan",
        }
    }

    /// Dialectical ordinal of mediator evolution: Model -> Feature -> Plan.
    pub fn stage(self) -> u8 {
        match self {
            Self::Model => 0,
            Self::Feature => 1,
            Self::Plan => 2,
        }
    }

    /// Immediate next mediator stage in the rational evolution.
    pub fn next(self) -> Option<Self> {
        match self {
            Self::Model => Some(Self::Feature),
            Self::Feature => Some(Self::Plan),
            Self::Plan => None,
        }
    }

    /// Immediate previous mediator stage in the rational evolution.
    pub fn previous(self) -> Option<Self> {
        match self {
            Self::Model => None,
            Self::Feature => Some(Self::Model),
            Self::Plan => Some(Self::Feature),
        }
    }

    /// Canonical evolution path from this stage up to Plan.
    pub fn evolution_path_from(self) -> Vec<Self> {
        let mut out = vec![self];
        let mut cursor = self;
        while let Some(next) = cursor.next() {
            out.push(next);
            cursor = next;
        }
        out
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MediatorId {
    kind: MediatorKind,
    value: String,
}

impl MediatorId {
    pub fn new(kind: MediatorKind, value: impl Into<String>) -> Self {
        Self {
            kind,
            value: value.into(),
        }
    }

    pub fn model(value: impl Into<String>) -> Self {
        Self::new(MediatorKind::Model, value)
    }

    pub fn feature(value: impl Into<String>) -> Self {
        Self::new(MediatorKind::Feature, value)
    }

    pub fn plan(value: impl Into<String>) -> Self {
        Self::new(MediatorKind::Plan, value)
    }

    pub fn kind(&self) -> MediatorKind {
        self.kind
    }

    pub fn value(&self) -> &str {
        &self.value
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MediatorCapacity(pub usize);

impl MediatorCapacity {
    pub fn new(value: usize) -> Self {
        Self(value)
    }

    pub fn get(&self) -> usize {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MediatorBindingId(pub String);

impl MediatorBindingId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for MediatorBindingId {
    fn from(value: &str) -> Self {
        Self(value.to_string())
    }
}

impl From<String> for MediatorBindingId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ArtifactKind {
    Corpus,
    Language,
    Logic,
    Other,
}

impl ArtifactKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Corpus => "corpus",
            Self::Language => "language",
            Self::Logic => "logic",
            Self::Other => "other",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MediatorProvenance {
    mediator_id: MediatorId,
    binding_id: Option<MediatorBindingId>,
    artifact_kind: Option<ArtifactKind>,
    layer: String,
    source: String,
    version: String,
    derivation: String,
}

impl MediatorProvenance {
    pub fn new(
        mediator_id: MediatorId,
        layer: impl Into<String>,
        source: impl Into<String>,
        version: impl Into<String>,
        derivation: impl Into<String>,
    ) -> Self {
        Self {
            mediator_id,
            binding_id: None,
            artifact_kind: None,
            layer: layer.into(),
            source: source.into(),
            version: version.into(),
            derivation: derivation.into(),
        }
    }

    pub fn with_binding_id(mut self, binding_id: impl Into<MediatorBindingId>) -> Self {
        self.binding_id = Some(binding_id.into());
        self
    }

    pub fn with_artifact_kind(mut self, artifact_kind: ArtifactKind) -> Self {
        self.artifact_kind = Some(artifact_kind);
        self
    }

    pub fn mediator_id(&self) -> &MediatorId {
        &self.mediator_id
    }

    pub fn binding_id(&self) -> Option<&MediatorBindingId> {
        self.binding_id.as_ref()
    }

    pub fn artifact_kind(&self) -> Option<ArtifactKind> {
        self.artifact_kind
    }

    pub fn layer(&self) -> &str {
        &self.layer
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    pub fn derivation(&self) -> &str {
        &self.derivation
    }
}

/// Binding relation on the rational mediator side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DialecticalBindingRelation {
    Conditions,
    Realizes,
    Projects,
    Synthesizes,
    Grounds,
    Other,
}

impl DialecticalBindingRelation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Conditions => "conditions",
            Self::Realizes => "realizes",
            Self::Projects => "projects",
            Self::Synthesizes => "synthesizes",
            Self::Grounds => "grounds",
            Self::Other => "other",
        }
    }
}

/// Rational-side binding record between mediator moments.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DialecticalBinding {
    pub from: MediatorId,
    pub to: MediatorId,
    pub relation: DialecticalBindingRelation,
    pub label: Option<String>,
}

impl DialecticalBinding {
    pub fn new(from: MediatorId, to: MediatorId, relation: DialecticalBindingRelation) -> Self {
        Self {
            from,
            to,
            relation,
            label: None,
        }
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// Frame-level container for rational mediation records.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RationalMediatingFrame {
    bindings: Vec<DialecticalBinding>,
    provenance: Vec<MediatorProvenance>,
}

impl RationalMediatingFrame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_binding(mut self, binding: DialecticalBinding) -> Self {
        self.bindings.push(binding);
        self
    }

    pub fn with_provenance(mut self, provenance: MediatorProvenance) -> Self {
        self.provenance.push(provenance);
        self
    }

    pub fn bindings(&self) -> &[DialecticalBinding] {
        &self.bindings
    }

    /// A read-only graph of the report's binding records. Nodes identify typed
    /// Model/Feature/Plan endpoints; Links preserve relation names and labels.
    /// This describes recorded mediation, not an executable Polars plan or a
    /// complete inventory of the stage. Provenance records remain separate.
    pub fn binding_sources(
        &self,
    ) -> Result<
        crate::collections::dataset::base_frame::graph_source::GraphSources,
        crate::collections::dataset::core::frame::FrameError,
    > {
        use crate::collections::dataset::base_frame::graph_source::{
            GraphSources, LinkSource, NodeSource,
        };
        use crate::collections::dataset::core::table::Table;
        use std::collections::BTreeSet;
        let endpoints: BTreeSet<_> = self
            .bindings
            .iter()
            .flat_map(|b| [&b.from, &b.to])
            .collect();
        // Type is part of identity: Model("x") is not Feature("x").
        let id =
            |mediator: &MediatorId| format!("{}:{}", mediator.kind().as_str(), mediator.value());
        let nodes = Table::new("feature")
            .text("id", endpoints.iter().map(|m| id(m)))
            .text("name", endpoints.iter().map(|m| m.value()))
            .text(
                "label",
                endpoints.iter().map(|m| match m.kind() {
                    MediatorKind::Model => "Model",
                    MediatorKind::Feature => "Feature",
                    MediatorKind::Plan => "Plan",
                }),
            )
            .build()?;
        let links = Table::new("feature")
            .text(
                "id",
                (0..self.bindings.len()).map(|i| format!("binding:{i}")),
            )
            .text("source", self.bindings.iter().map(|b| id(&b.from)))
            .text("target", self.bindings.iter().map(|b| id(&b.to)))
            .text("kind", self.bindings.iter().map(|b| b.relation.as_str()))
            .opt_text(
                "label",
                self.bindings.iter().map(|b| b.label.clone()).collect(),
            )
            .build()?;
        Ok(GraphSources::new(
            NodeSource::from_lazy(nodes.lazy())?,
            LinkSource::from_lazy(links.lazy())?,
        ))
    }

    pub fn provenance(&self) -> &[MediatorProvenance] {
        &self.provenance
    }

    pub fn is_empty(&self) -> bool {
        self.bindings.is_empty() && self.provenance.is_empty()
    }
}

/// Binding concept levels across the staged rational arc.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BindingConceptLevel {
    Model,
    Feature,
    Plan,
}

impl BindingConceptLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Model => "model",
            Self::Feature => "feature",
            Self::Plan => "plan",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FeatureBindingOrientation {
    FromModel,
    TowardPlan,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FeatureMediatingBinding {
    pub binding: DialecticalBinding,
    pub orientation: FeatureBindingOrientation,
}

impl FeatureMediatingBinding {
    pub fn from_model(model_id: MediatorId, feature_id: MediatorId) -> Self {
        Self {
            binding: DialecticalBinding::new(
                model_id,
                feature_id,
                DialecticalBindingRelation::Conditions,
            ),
            orientation: FeatureBindingOrientation::FromModel,
        }
    }

    pub fn toward_plan(feature_id: MediatorId, plan_id: MediatorId) -> Self {
        Self {
            binding: DialecticalBinding::new(
                feature_id,
                plan_id,
                DialecticalBindingRelation::Projects,
            ),
            orientation: FeatureBindingOrientation::TowardPlan,
        }
    }
}

/// Manifest-side record that materializes mediation into artifacts.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ManifestBindingRecord {
    pub artifact_kind: ArtifactKind,
    pub artifact_id: String,
    pub relation: DialecticalBindingRelation,
}

impl ManifestBindingRecord {
    pub fn new(
        artifact_kind: ArtifactKind,
        artifact_id: impl Into<String>,
        relation: DialecticalBindingRelation,
    ) -> Self {
        Self {
            artifact_kind,
            artifact_id: artifact_id.into(),
            relation,
        }
    }
}

/// Manifesting-side frame: where rational bindings appear as persisted artifacts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ManifestingFrame {
    records: Vec<ManifestBindingRecord>,
}

impl ManifestingFrame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_record(mut self, record: ManifestBindingRecord) -> Self {
        self.records.push(record);
        self
    }

    pub fn records(&self) -> &[ManifestBindingRecord] {
        &self.records
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
}

/// Third moment: scientific learning as unity of mediating + manifesting framings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScientificLearningFrame {
    level: BindingConceptLevel,
    mediating: RationalMediatingFrame,
    manifesting: ManifestingFrame,
}

impl ScientificLearningFrame {
    pub fn new(level: BindingConceptLevel) -> Self {
        Self {
            level,
            mediating: RationalMediatingFrame::new(),
            manifesting: ManifestingFrame::new(),
        }
    }

    pub fn with_mediating_binding(mut self, binding: DialecticalBinding) -> Self {
        self.mediating = self.mediating.with_binding(binding);
        self
    }

    pub fn with_manifest_record(mut self, record: ManifestBindingRecord) -> Self {
        self.manifesting = self.manifesting.with_record(record);
        self
    }

    pub fn level(&self) -> BindingConceptLevel {
        self.level
    }

    pub fn mediating(&self) -> &RationalMediatingFrame {
        &self.mediating
    }

    pub fn manifesting(&self) -> &ManifestingFrame {
        &self.manifesting
    }

    pub fn is_scientific_learning(&self) -> bool {
        !self.mediating.is_empty() && !self.manifesting.is_empty()
    }
}

/// Feature-stage mediation (middle rational moment).
///
/// Feature mediation receives conditioning from Model and projects toward Plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureMediationMoment {
    pub feature_id: FeatureId,
    pub grammar_anchor: Option<String>,
    pub bindings: Vec<DialecticalBinding>,
    pub mediating_bindings: Vec<FeatureMediatingBinding>,
}

impl FeatureMediationMoment {
    pub fn new(feature_id: impl Into<FeatureId>) -> Self {
        Self {
            feature_id: feature_id.into(),
            grammar_anchor: None,
            bindings: Vec::new(),
            mediating_bindings: Vec::new(),
        }
    }

    pub fn with_grammar_anchor(mut self, grammar_anchor: impl Into<String>) -> Self {
        self.grammar_anchor = Some(grammar_anchor.into());
        self
    }

    pub fn mediator_id(&self) -> MediatorId {
        MediatorId::feature(self.feature_id.0.clone())
    }

    pub fn conditioned_by_model(mut self, model_id: impl Into<String>) -> Self {
        let binding =
            FeatureMediatingBinding::from_model(MediatorId::model(model_id), self.mediator_id());
        self.bindings.push(binding.binding.clone());
        self.mediating_bindings.push(binding);
        self
    }

    pub fn project_to_plan(mut self, plan_id: impl Into<String>) -> Self {
        let binding =
            FeatureMediatingBinding::toward_plan(self.mediator_id(), MediatorId::plan(plan_id));
        self.bindings.push(binding.binding.clone());
        self.mediating_bindings.push(binding);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binding_graph_preserves_typed_endpoints_and_repeated_binding_records() {
        use crate::collections::dataset::base_frame::statement::Statement;
        use crate::collections::dataset::dsl::functions::graph::{matching, node, outgoing};
        let binding = FeatureMediatingBinding::from_model(
            MediatorId::model("same"),
            MediatorId::feature("same"),
        )
        .binding
        .with_label("declared");
        let report = RationalMediatingFrame::new()
            .with_binding(binding.clone())
            .with_binding(binding)
            .with_binding(
                FeatureMediatingBinding::toward_plan(
                    MediatorId::feature("same"),
                    MediatorId::plan("same"),
                )
                .binding,
            );
        let sources = report.binding_sources().unwrap();
        let graph = sources.collect_graph().unwrap();
        assert_eq!(graph.nodes().row_count(), 3);
        assert_eq!(graph.links().row_count(), 3);
        let query = crate::gql_return!(matching(node("m").with_label("Model"), [
            outgoing("r", node("f").with_label("Feature")).with_type("conditions"),
        ]); m.name as model, f.name as feature, r.label as label);
        let result = Statement::new(query, sources).run(None, None).unwrap();
        let rows = crate::collections::dataset::core::table::Rows::of("feature", "result", &result);
        assert_eq!(rows.text("model").unwrap(), ["same", "same"]);
        assert_eq!(rows.text("feature").unwrap(), ["same", "same"]);
        assert_eq!(rows.text("label").unwrap(), ["declared", "declared"]);
        let empty = RationalMediatingFrame::new()
            .binding_sources()
            .unwrap()
            .collect_graph()
            .unwrap();
        assert_eq!(empty.nodes().row_count(), 0);
        assert_eq!(empty.links().row_count(), 0);
    }

    #[test]
    fn binding_graph_reports_actual_model_feature_plan_admission_without_changing_it() {
        use crate::collections::dataframe::{col, lit};
        use crate::collections::dataset::{
            base_frame::statement::Statement,
            dsl::functions::graph::{matching, node, outgoing},
            feature::Feature,
            meta_frame::MetaFrame,
            model::{ModelId, ModelKind, ModelSpec, ModelView},
            plan::{EvalMode, JudgmentInput, Plan, PlanEnv},
            Dataset,
        };
        let source = Dataset::new(crate::tbl_def!((text: ["value"])).unwrap());
        let meta = MetaFrame::build(
            ModelSpec {
                id: ModelId("same".into()),
                kind: ModelKind::FeatureModel,
                input: ModelView::Features,
                output: ModelView::Features,
                description: None,
            },
            None,
            vec![
                JudgmentInput::contingent(Feature::additive("same", lit(1i64))),
                JudgmentInput::contingent(Feature::additive("unavailable", col("missing"))),
            ],
            Plan::from_dataset(source).named("same"),
        )
        .unwrap();
        let stage = meta.materialize(&PlanEnv::new(), EvalMode::Fit).unwrap();
        let before = stage.appearance().table().fingerprint();
        assert_eq!(stage.admission().refused().len(), 1);
        let report = stage.mediation();
        let sources = report.binding_sources().unwrap();
        sources.collect_graph().unwrap();
        let query = crate::gql_return!(matching(node("m").with_label("Model"), [
            outgoing("r", node("f").with_label("Feature")).with_type("conditions"),
            outgoing("s", node("p").with_label("Plan")).with_type("projects"),
        ]); m.name as model, f.name as feature, p.name as plan);
        let result = Statement::new(query, sources.clone())
            .run(None, None)
            .unwrap();
        assert_eq!(result.row_count(), 1);
        let query = crate::gql_return!(matching(node("m").with_label("Model"), [
            outgoing("r", node("f").with_label("Feature")).with_type("conditions"),
        ]); f.name as feature);
        assert_eq!(
            Statement::new(query, sources)
                .run(None, None)
                .unwrap()
                .row_count(),
            2
        );
        assert_eq!(stage.appearance().table().fingerprint(), before);
        assert_eq!(report.bindings().len(), 3);
    }

    #[test]
    fn mediator_kind_exposes_dialectical_evolution_path() {
        let path = MediatorKind::Model.evolution_path_from();
        assert_eq!(
            path,
            vec![
                MediatorKind::Model,
                MediatorKind::Feature,
                MediatorKind::Plan
            ]
        );
        assert_eq!(MediatorKind::Feature.previous(), Some(MediatorKind::Model));
        assert_eq!(MediatorKind::Plan.next(), None);
    }

    #[test]
    fn rational_mediating_frame_collects_bindings_and_provenance() {
        let binding = DialecticalBinding::new(
            MediatorId::model("model:1"),
            MediatorId::feature("feature:1"),
            DialecticalBindingRelation::Realizes,
        )
        .with_label("box1");

        let provenance = MediatorProvenance::new(
            MediatorId::plan("plan:1"),
            "rational",
            "unit-test",
            "v1",
            "fixture",
        )
        .with_artifact_kind(ArtifactKind::Logic);

        let frame = RationalMediatingFrame::new()
            .with_binding(binding)
            .with_provenance(provenance);

        assert_eq!(frame.bindings().len(), 1);
        assert_eq!(frame.provenance().len(), 1);
        assert!(!frame.is_empty());
    }

    #[test]
    fn feature_mediation_is_middle_moment() {
        let mediation = FeatureMediationMoment::new("feature:agreement")
            .with_grammar_anchor("grammar:featstruct")
            .conditioned_by_model("model:syntax")
            .project_to_plan("plan:inference");

        assert_eq!(mediation.bindings.len(), 2);
        assert_eq!(
            mediation.bindings[0].relation,
            DialecticalBindingRelation::Conditions
        );
        assert_eq!(
            mediation.bindings[1].relation,
            DialecticalBindingRelation::Projects
        );
        assert_eq!(
            mediation.mediating_bindings[0].orientation,
            FeatureBindingOrientation::FromModel
        );
        assert_eq!(
            mediation.mediating_bindings[1].orientation,
            FeatureBindingOrientation::TowardPlan
        );
    }

    #[test]
    fn scientific_learning_requires_both_sides() {
        let learning = ScientificLearningFrame::new(BindingConceptLevel::Plan)
            .with_mediating_binding(DialecticalBinding::new(
                MediatorId::feature("feature:agreement"),
                MediatorId::plan("plan:inference"),
                DialecticalBindingRelation::Synthesizes,
            ))
            .with_manifest_record(ManifestBindingRecord::new(
                ArtifactKind::Logic,
                "artifact:logic:inference-trace",
                DialecticalBindingRelation::Grounds,
            ));

        assert!(learning.is_scientific_learning());
        assert_eq!(learning.level(), BindingConceptLevel::Plan);
        assert_eq!(learning.mediating().bindings().len(), 1);
        assert_eq!(learning.manifesting().records().len(), 1);
    }

}
