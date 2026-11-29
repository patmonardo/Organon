//! Logic manifest artifacts produced from Plan mediators.
//!
//! A logical Plan is directed inferential movement before it is fixed as validity,
//! rule, entailment, proof trace, or transformation. A `LogicElement` is that
//! movement made manifest as a logic artifact.

use crate::collections::dataset::feature::mediator::ArtifactKind;
use crate::collections::dataset::feature::mediator::MediatorId;
use crate::collections::dataset::feature::mediator::MediatorProvenance;
use crate::collections::dataset::plan::AppearanceObservation;
use crate::collections::dataset::plan::PlanPrinciple;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LogicElementId(pub String);

impl LogicElementId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for LogicElementId {
    fn from(value: &str) -> Self {
        Self(value.to_string())
    }
}

impl From<String> for LogicElementId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LogicElementKind {
    Rule,
    Entailment,
    ProofTrace,
    Validity,
    Transformation,
}

impl LogicElementKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Rule => "rule",
            Self::Entailment => "entailment",
            Self::ProofTrace => "proof-trace",
            Self::Validity => "validity",
            Self::Transformation => "transformation",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogicElement {
    id: LogicElementId,
    kind: LogicElementKind,
    form: String,
    provenance: Vec<MediatorProvenance>,
}

impl LogicElement {
    pub fn new(
        id: impl Into<LogicElementId>,
        kind: LogicElementKind,
        form: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            kind,
            form: form.into(),
            provenance: Vec::new(),
        }
    }

    pub fn from_plan(
        id: impl Into<LogicElementId>,
        kind: LogicElementKind,
        form: impl Into<String>,
        plan_id: impl Into<String>,
        source: impl Into<String>,
        derivation: impl Into<String>,
    ) -> Self {
        let provenance =
            MediatorProvenance::new(MediatorId::plan(plan_id), "logic", source, "v1", derivation)
                .with_artifact_kind(ArtifactKind::Logic);
        Self::new(id, kind, form).with_provenance(provenance)
    }

    pub fn from_principle_law(
        id: impl Into<LogicElementId>,
        kind: LogicElementKind,
        principle: &PlanPrinciple,
        observation: &AppearanceObservation,
        plan_id: impl Into<String>,
        source: impl Into<String>,
    ) -> Self {
        let form = format!(
            "{} -> {} [{}]",
            principle.triad.as_str(),
            observation.feature_anchor,
            observation.evidence,
        );
        let derivation = format!(
            "principle:{};mode:{};law:{}={}",
            principle.triad.as_str(),
            principle.mode.as_str(),
            observation.feature_anchor,
            observation.evidence,
        );
        let provenance = MediatorProvenance::new(
            MediatorId::plan(plan_id),
            "logic/law",
            source,
            "v1",
            derivation,
        )
        .with_binding_id(observation.feature_anchor.clone())
        .with_artifact_kind(ArtifactKind::Logic);
        Self::new(id, kind, form).with_provenance(provenance)
    }

    pub fn with_provenance(mut self, provenance: MediatorProvenance) -> Self {
        self.provenance
            .push(provenance.with_artifact_kind(ArtifactKind::Logic));
        self
    }

    pub fn id(&self) -> &LogicElementId {
        &self.id
    }

    pub fn kind(&self) -> LogicElementKind {
        self.kind
    }

    pub fn form(&self) -> &str {
        &self.form
    }

    pub fn provenance(&self) -> &[MediatorProvenance] {
        &self.provenance
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::plan::ConceptTriad;
    use crate::collections::dataset::plan::LawOfAppearance;
    use crate::collections::dataset::plan::PlanPrinciple;

    #[test]
    fn logic_element_targets_plan_as_logic_artifact() {
        let element = LogicElement::from_plan(
            "logic:rule:1",
            LogicElementKind::Rule,
            "if feature then language",
            "plan:derive-language",
            "test",
            "fixture",
        );

        assert_eq!(element.kind(), LogicElementKind::Rule);
        assert_eq!(element.form(), "if feature then language");
        let provenance = &element.provenance()[0];
        assert_eq!(provenance.mediator_id().value(), "plan:derive-language");
        assert_eq!(provenance.artifact_kind(), Some(ArtifactKind::Logic));
    }

    #[test]
    fn logic_element_manifests_principle_as_law() {
        let law = LawOfAppearance::mock_from_feature_anchors(["feature:cursor-move"]);
        let principle = PlanPrinciple::rational(ConceptTriad::ModelFeaturePlan)
            .with_law_of_appearance(law.clone());
        let observation = &law.observations[0];

        let element = LogicElement::from_principle_law(
            "logic:law:cursor-move",
            LogicElementKind::Rule,
            &principle,
            observation,
            "plan:mouse-action",
            "test",
        );

        assert_eq!(element.kind(), LogicElementKind::Rule);
        assert!(element.form().contains("model-feature-plan"));
        assert!(element.form().contains("feature:cursor-move"));
        let provenance = &element.provenance()[0];
        assert_eq!(provenance.mediator_id().value(), "plan:mouse-action");
        assert_eq!(provenance.layer(), "logic/law");
        assert_eq!(provenance.artifact_kind(), Some(ArtifactKind::Logic));
        assert!(provenance
            .derivation()
            .contains("principle:model-feature-plan"));
    }
}
