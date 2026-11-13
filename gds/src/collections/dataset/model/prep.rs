//! Box 1 — Model preparation (essence resolution).
//!
//! This module is the first stage of the Dataset substrate's three-band form
//! execution: it takes a [`ModelSpec`], its accumulated essential constraints,
//! and the [`Feature`]s that predicate marks against it, and produces a
//! [`ModelEssence`] — the *prepared* form of the model with each feature
//! stamped by its [`Modality`] under the model's classificatory commitments.
//!
//! Pipeline position:
//!
//! ```text
//! ┌──────────────────────────────────────────────────────────────┐
//! │ Box 1 — Model preparation (this module)                      │
//! │   FeatStruct unification / contradiction detection           │
//! │   Modality stamping per feature                              │
//! │   Emits: ModelEssence + PreparationReport                    │
//! └─────────────────────────────────┬────────────────────────────┘
//!                                   │
//! ┌─────────────────────────────────▼────────────────────────────┐
//! │ Box 2 — Feature execution                                    │
//! │   Lowers MarkedFeatures to Polars Expr / LazyFrame           │
//! └─────────────────────────────────┬────────────────────────────┘
//!                                   │
//! ┌─────────────────────────────────▼────────────────────────────┐
//! │ Box 3 — Image realization                                    │
//! │   Collects to OntologyDataFrameImage with Provenance         │
//! └──────────────────────────────────────────────────────────────┘
//! ```
//!
//! Design notes:
//! - [`Modality`] lives on the [`MarkedFeature`] *wrapper*, not on
//!   [`crate::collections::dataset::dsl::expressions::feature::FeatureExpr`].
//!   The IR describes *what* to compute; modality describes *whether* to
//!   compute it under the model's essential relations.
//! - This pass detects contradictions; it does not resolve them. Resolution
//!   is a policy decision that belongs higher up (eventually in the
//!   `ToolChain` / Agent layer).

use crate::collections::dataset::feature::featstruct::FeatStruct;
use crate::collections::dataset::feature::mediator::MediatorProvenance;
use crate::collections::dataset::feature::Feature;
use crate::collections::dataset::language::description::Description;
use crate::collections::dataset::language::signature::Signature;
use crate::collections::dataset::model::appropriateness::{unify_under, MarkError, MeaningSchema};
use crate::collections::dataset::model::ModelSpec;

/// Modality of a feature mark within a model's classificatory commitments.
///
/// Determined by [`prepare_model`] from the unification of the feature's
/// optional [`FeatStruct`] mark against the model's accumulated constraints.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Modality {
    /// The model requires this mark to hold; it unifies cleanly and the model
    /// declared the feature required, or the mark is fully entailed by what
    /// has already been accumulated.
    Necessary,
    /// The mark may or may not hold; record what we observe at execution.
    /// This is the default when a feature carries no mark.
    Contingent,
    /// The mark could hold but has not yet been resolved against the model's
    /// constraints. Reserved for future deferred-preparation flows.
    Possible,
    /// The mark contradicts the model's accumulated essential relations.
    /// Box 2 must skip lowering this feature; Box 3 records the contradiction
    /// in the image provenance.
    Impossible,
    /// Preparation could not determine modality (e.g. unification raised a
    /// recoverable error). Treated conservatively as non-executable.
    Unknown,
}

/// Outcome of a single feature's preparation step, recorded for Box 3 to
/// surface in the [`crate::collections::dataset::lab::compile::OntologyDataFrameImage`]
/// provenance and constraint tables.
#[derive(Debug, Clone)]
pub struct PreparationStep {
    /// Optional feature name (carried through from [`Feature::name`]).
    pub feature_name: Option<String>,
    /// The modality assigned to the feature.
    pub modality: Modality,
    /// Human-readable reason for the assignment.
    pub note: String,
}

/// Aggregate report from a model preparation pass.
#[derive(Debug, Clone, Default)]
pub struct PreparationReport {
    pub steps: Vec<PreparationStep>,
}

impl PreparationReport {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, step: PreparationStep) {
        self.steps.push(step);
    }

    /// Number of features stamped with the given modality.
    pub fn count(&self, modality: Modality) -> usize {
        self.steps.iter().filter(|s| s.modality == modality).count()
    }

    pub fn any_impossible(&self) -> bool {
        self.count(Modality::Impossible) > 0
    }
}

/// A [`Feature`] stamped with its mark and modality after essence resolution.
///
/// This is the type Box 2 (Feature execution) consumes when lowering features
/// onto a `LazyFrame`. The lowering may pattern-match on [`Self::modality`]:
///
/// - [`Modality::Impossible`] → skip; record contradiction in provenance.
/// - [`Modality::Necessary`]  → emit as constraint or required column.
/// - [`Modality::Contingent`] → emit as plain column.
/// - [`Modality::Possible`] / [`Modality::Unknown`] → defer or skip per policy.
#[derive(Debug, Clone)]
pub struct MarkedFeature {
    pub feature: Feature,
    pub mark: Option<FeatStruct>,
    /// Whether the model required the mark; kept so Box 1 can run again under a
    /// different Form.
    pub requirement: MarkRequirement,
    /// What the mark is said of (see [`Subject`]).
    pub subject: Subject,
    pub modality: Modality,
    pub derivation: PreparationStep,
    pub provenance: Option<MediatorProvenance>,
}

impl MarkedFeature {
    /// Lift this feature's mark (if any) into a
    /// [`crate::collections::dataset::dsl::expressions::feature::FeatureExpr::Mark`]
    /// node so downstream IR walkers can see the essence-level commitment as a
    /// first-class symbolic expression rather than reaching into the wrapper.
    ///
    /// Returns `None` if the feature carries no mark.
    pub fn mark_expr(
        &self,
    ) -> Option<crate::collections::dataset::dsl::expressions::feature::FeatureExpr> {
        self.mark.as_ref().map(|fs| {
            crate::collections::dataset::dsl::expressions::feature::FeatureExpr::Mark(format!(
                "{fs:?}"
            ))
        })
    }
}

/// The prepared form of a [`Model`](crate::collections::dataset::model::Model):
/// marks resolved, modalities assigned, ready for Box 2 execution.
#[derive(Debug, Clone)]
pub struct ModelEssence {
    pub spec: ModelSpec,
    /// The essence the model began with, before any Feature's mark.
    pub seed: Option<FeatStruct>,
    /// What the seed asserts of the rows ([`SeedForce`]).
    pub seed_force: SeedForce,
    /// The accumulated [`FeatStruct`] obtained by unifying the model's seed
    /// constraints with each feature's mark in turn (skipping marks that
    /// failed to unify). This is the model's resolved essence.
    pub accumulated: Option<FeatStruct>,
    pub features: Vec<MarkedFeature>,
    pub report: PreparationReport,
    pub model_provenance: Option<MediatorProvenance>,
}

impl ModelEssence {
    /// Iterate over executable features, i.e. those whose modality is one of
    /// [`Modality::Necessary`] or [`Modality::Contingent`]. Box 2 should
    /// drive its lowering loop from this iterator.
    pub fn executable(&self) -> impl Iterator<Item = &MarkedFeature> {
        self.features
            .iter()
            .filter(|m| matches!(m.modality, Modality::Necessary | Modality::Contingent))
    }

    /// Iterate over features that contradicted the model's essential
    /// relations and were therefore not executable.
    pub fn impossibilities(&self) -> impl Iterator<Item = &MarkedFeature> {
        self.features
            .iter()
            .filter(|m| m.modality == Modality::Impossible)
    }
}

/// Errors raised by [`prepare_model`].
#[derive(Debug, Clone)]
pub enum PreparationError {
    /// The seed constraint and a required feature mark could not be unified
    /// and the caller has opted into strict mode (not yet exposed; reserved).
    StrictContradiction { feature_name: Option<String> },
}

/// Declares whether a feature's mark is required by the model.
///
/// Required marks that unify produce [`Modality::Necessary`]; required marks
/// that fail to unify still produce [`Modality::Impossible`] (we do not abort
/// preparation — the impossibility is reported and Box 3 records it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkRequirement {
    Required,
    Optional,
}

/// What the Model's seed *asserts* of the rows the Model is applied to.
///
/// The seed (`[kind='animal']`) was always unified with the marks of Features, but nothing said what it claims of
/// the data. A Model that accounts for its own application to the many must say, and this names the two readings.
/// Provisional (`doc/JUDGMENT-SUBJECT-AND-SCOPE.md`); the default is the reading the code already applied to
/// questions, and can be revisited.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SeedForce {
    /// The seed holds of **every** row. A row judgment that contradicts it can never be true of any row, so the
    /// Model cannot be asked it ([`Modality::Impossible`]); and a row of the data that does not satisfy the seed
    /// *challenges the Model*: it is reported as a counterexample (`MetaFrameMaterialization::judgments`), and
    /// neither the row nor the seed is changed.
    #[default]
    Axiom,
    /// The seed names what the Model is **about**. A row outside it is outside the Model's domain, not a
    /// counterexample; a question that contradicts it is still meaningful, so it is not refused on that ground.
    Focus,
}

impl SeedForce {
    pub fn as_str(self) -> &'static str {
        match self {
            SeedForce::Axiom => "axiom",
            SeedForce::Focus => "focus",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "axiom" => Some(SeedForce::Axiom),
            "focus" => Some(SeedForce::Focus),
            _ => None,
        }
    }
}

/// What a Feature's mark is *about*: the thing the sentence is said of.
///
/// This is provisional (see `doc/JUDGMENT-SUBJECT-AND-SCOPE.md`): only the two subjects the diagnostic needs.
/// A region or the whole frame are not here yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Subject {
    /// The Model. The mark is an assertion about what the Model is, unified in listed order into the Model's
    /// one accumulated essence. This is the default, and what every mark was before subjects existed.
    #[default]
    Model,
    /// Each row. The mark is the *test* the Feature applies to a row ("this row's kind is a mammal"), so its
    /// answer varies by row. It is checked against the Model's essence, and is never added to it: two such
    /// judgments of one attribute (`is_mammal`, `is_fish`) do not conflict by listing order. It is stamped
    /// [`Modality::Contingent`] when the Model can ask it, and [`Modality::Impossible`] when it contradicts the
    /// Model's essence (an animal Model cannot be asked whether a row is a plant). Whether two incompatible
    /// judgments are both true of one row is a question for the data: `MetaFrameMaterialization::judgments`.
    Row,
}

/// Input to [`prepare_model`]: a feature paired with its (optional) mark and
/// a flag declaring whether the model requires the mark to hold.
#[derive(Debug, Clone)]
pub struct FeatureMark {
    pub feature: Feature,
    pub mark: Option<FeatStruct>,
    pub requirement: MarkRequirement,
    /// What the mark is said of; [`Subject::Model`] unless set.
    pub subject: Subject,
    pub provenance: Option<MediatorProvenance>,
}

impl FeatureMark {
    pub fn contingent(feature: Feature) -> Self {
        Self {
            feature,
            mark: None,
            requirement: MarkRequirement::Optional,
            subject: Subject::Model,
            provenance: None,
        }
    }

    pub fn optional(feature: Feature, mark: FeatStruct) -> Self {
        Self {
            feature,
            mark: Some(mark),
            requirement: MarkRequirement::Optional,
            subject: Subject::Model,
            provenance: None,
        }
    }

    pub fn required(feature: Feature, mark: FeatStruct) -> Self {
        Self {
            feature,
            mark: Some(mark),
            requirement: MarkRequirement::Required,
            subject: Subject::Model,
            provenance: None,
        }
    }

    /// A feature whose mark is what a description says under the Model's Form: written
    /// `pos:NNP`, marked `[pos='NNP']`. `signature` is the Form's, from
    /// [`MeaningSchema::signature`], built once for many features.
    pub fn described(
        feature: Feature,
        schema: &MeaningSchema,
        signature: &Signature,
        description: &str,
        requirement: MarkRequirement,
    ) -> Result<Self, MarkError> {
        let mark = schema.mark(signature, &Description::parse(description)?)?;
        Ok(Self {
            feature,
            mark: Some(mark),
            requirement,
            subject: Subject::Model,
            provenance: None,
        })
    }

    /// This mark is the test the Feature applies to each row ([`Subject::Row`]), not an assertion about the Model.
    pub fn of_each_row(mut self) -> Self {
        self.subject = Subject::Row;
        self
    }

    pub fn with_provenance(mut self, provenance: MediatorProvenance) -> Self {
        self.provenance = Some(provenance);
        self
    }
}

/// Prepare a model for Box 2 execution.
///
/// Walks `features` in order. For each feature, unifies its optional mark
/// against the running accumulated essence (seeded by `seed_constraints`) and
/// stamps the feature with the resulting [`Modality`]:
///
/// - **No mark** → [`Modality::Contingent`].
/// - **Mark unifies, was already entailed** (no-op unification) →
///   [`Modality::Necessary`].
/// - **Mark unifies, adds new info** → [`Modality::Necessary`] if
///   `requirement == Required`, else [`Modality::Contingent`].
/// - **Mark fails to unify** → [`Modality::Impossible`].
///
/// Successful unifications update the accumulated essence; failed
/// unifications leave it unchanged so subsequent features still resolve
/// against the consistent core.
pub fn prepare_model(
    spec: ModelSpec,
    seed_constraints: Option<FeatStruct>,
    features: Vec<FeatureMark>,
) -> Result<ModelEssence, PreparationError> {
    prepare_model_inner(spec, seed_constraints, SeedForce::default(), features, None, None)
}

pub fn prepare_model_with_provenance(
    spec: ModelSpec,
    seed_constraints: Option<FeatStruct>,
    features: Vec<FeatureMark>,
    model_provenance: MediatorProvenance,
) -> Result<ModelEssence, PreparationError> {
    prepare_model_inner(
        spec,
        seed_constraints,
        SeedForce::default(),
        features,
        Some(model_provenance),
        None,
    )
}

/// Box 1 under the Model's Form. A mark that is not appropriate to `schema` is
/// stamped [`Modality::Unknown`] and is **not** unified into the accumulated
/// essence: the Form is checked before the Essence, and a mark the faculty cannot
/// disclose must not poison the marks that follow it.
pub fn prepare_model_in(
    spec: ModelSpec,
    seed_constraints: Option<FeatStruct>,
    features: Vec<FeatureMark>,
    model_provenance: Option<MediatorProvenance>,
    schema: Option<&MeaningSchema>,
) -> Result<ModelEssence, PreparationError> {
    prepare_model_inner(spec, seed_constraints, SeedForce::default(), features, model_provenance, schema)
}

/// Box 1 under the Model's Form, with the force of the seed named ([`SeedForce`]).
pub fn prepare_model_forced(
    spec: ModelSpec,
    seed_constraints: Option<FeatStruct>,
    seed_force: SeedForce,
    features: Vec<FeatureMark>,
    model_provenance: Option<MediatorProvenance>,
    schema: Option<&MeaningSchema>,
) -> Result<ModelEssence, PreparationError> {
    prepare_model_inner(spec, seed_constraints, seed_force, features, model_provenance, schema)
}

fn prepare_model_inner(
    spec: ModelSpec,
    seed_constraints: Option<FeatStruct>,
    seed_force: SeedForce,
    features: Vec<FeatureMark>,
    model_provenance: Option<MediatorProvenance>,
    schema: Option<&MeaningSchema>,
) -> Result<ModelEssence, PreparationError> {
    let seed = seed_constraints.clone();
    let mut accumulated = seed_constraints;
    let mut report = PreparationReport::new();
    let mut marked = Vec::with_capacity(features.len());
    let mut deferred: Vec<usize> = Vec::new();

    for fm in features {
        let FeatureMark {
            feature,
            mark,
            requirement,
            subject,
            provenance,
        } = fm;
        let feature_name = feature.name().map(|s| s.to_string());

        let ill_typed = schema
            .zip(mark.as_ref())
            .map(|(schema, mark)| schema.check(mark))
            .filter(|found| !found.is_empty());
        if let Some(found) = ill_typed {
            let violations: Vec<String> = found.iter().map(ToString::to_string).collect();
            let derivation = PreparationStep {
                feature_name,
                modality: Modality::Unknown,
                note: format!(
                    "mark is not appropriate to the Model's meaning schema: {}",
                    violations.join("; ")
                ),
            };
            report.push(derivation.clone());
            marked.push(MarkedFeature {
                feature,
                mark,
                requirement,
                subject,
                modality: Modality::Unknown,
                derivation,
                provenance,
            });
            continue;
        }

        // A judgment of each row is not an assertion about the Model: it is held back and checked against the
        // Model's essence once every assertion has been unified, so listing order cannot decide it.
        if subject == Subject::Row {
            let placeholder = PreparationStep {
                feature_name: feature_name.clone(),
                modality: Modality::Contingent,
                note: String::new(),
            };
            deferred.push(marked.len());
            marked.push(MarkedFeature {
                feature,
                mark,
                requirement,
                subject,
                modality: Modality::Contingent,
                derivation: placeholder,
                provenance,
            });
            continue;
        }

        let (modality, note, new_accumulated) = match (&accumulated, &mark) {
            // No mark: the feature predicates nothing essence-level.
            (_, None) => (
                Modality::Contingent,
                "no mark — contingent column".to_string(),
                accumulated.clone(),
            ),
            // No accumulated essence yet: adopt the mark verbatim.
            (None, Some(m)) => {
                let modality = match requirement {
                    MarkRequirement::Required => Modality::Necessary,
                    MarkRequirement::Optional => Modality::Contingent,
                };
                (
                    modality,
                    "seeded essence from mark".to_string(),
                    Some(m.clone()),
                )
            }
            // Both present: unify.
            (Some(acc), Some(m)) => {
                // Under a Form with a type hierarchy, sorts unify by the hierarchy (NN and
                // N do not conflict); otherwise NLTK's unifier alone.
                match unify_under(schema, acc, m) {
                    None => (
                        Modality::Impossible,
                        "mark contradicts accumulated essence".to_string(),
                        accumulated.clone(),
                    ),
                    Some(unified) if &unified == acc => (
                        // Mark adds nothing new — fully entailed by the model.
                        Modality::Necessary,
                        "mark entailed by accumulated essence".to_string(),
                        Some(unified),
                    ),
                    Some(unified) => {
                        let modality = match requirement {
                            MarkRequirement::Required => Modality::Necessary,
                            MarkRequirement::Optional => Modality::Contingent,
                        };
                        (
                            modality,
                            "mark unifies and extends accumulated essence".to_string(),
                            Some(unified),
                        )
                    }
                }
            }
        };

        accumulated = new_accumulated;

        let derivation = PreparationStep {
            feature_name: feature_name.clone(),
            modality,
            note,
        };
        report.push(derivation.clone());

        marked.push(MarkedFeature {
            feature,
            mark,
            requirement,
            subject,
            modality,
            derivation,
            provenance,
        });
    }

    // The judgments of each row, against the Model's essence as it finally stands. They are never unified into
    // it, and never `Necessary`: Box 2 enforces a `Necessary` mark by dropping rows, and a judgment whose answer
    // varies by row must not decide which rows exist.
    for at in deferred {
        let name = marked[at].feature.name().map(|s| s.to_string());
        let (modality, note) = match (&accumulated, &marked[at].mark) {
            // A Model whose seed only names its focus does not rule a question out for contradicting it.
            (_, Some(_)) if seed_force == SeedForce::Focus => (
                Modality::Contingent,
                "row judgment: the seed names the Model's focus, which does not rule the question out; its answer varies by row".to_string(),
            ),
            (_, None) => (
                Modality::Contingent,
                "row judgment with no mark — contingent column".to_string(),
            ),
            (None, Some(_)) => (
                Modality::Contingent,
                "row judgment: nothing in the Model's essence to contradict; its answer varies by row".to_string(),
            ),
            (Some(essence), Some(m)) => match unify_under(schema, essence, m) {
                None => (
                    Modality::Impossible,
                    "row judgment contradicts the Model's essence: the Model cannot be asked it".to_string(),
                ),
                Some(_) => (
                    Modality::Contingent,
                    "row judgment compatible with the Model's essence; its answer varies by row".to_string(),
                ),
            },
        };
        let derivation = PreparationStep {
            feature_name: name,
            modality,
            note,
        };
        report.push(derivation.clone());
        marked[at].modality = modality;
        marked[at].derivation = derivation;
    }

    Ok(ModelEssence {
        spec,
        seed,
        seed_force,
        accumulated,
        features: marked,
        report,
        model_provenance,
    })
}

// -----------------------------------------------------------------------------
// Model trait → essence (Box 1 ergonomic seam)
// -----------------------------------------------------------------------------

/// Box 1 entry point for any [`crate::collections::dataset::model::Model`].
///
/// Defined as an extension trait so the [`Model`] trait file does not need
/// to import preparation symbols (avoiding any module-cycle suspicion). All
/// `Model` impls receive [`Self::prepare_for`] for free; a model only has
/// to override [`crate::collections::dataset::model::Model::essence_seed`]
/// to contribute a starting essence.
///
/// Typical use:
///
/// ```ignore
/// let essence = my_model.prepare_for(marks)?;        // Box 1
/// let exec    = execute_essence(&essence, lf);       // Box 2
/// let image   = realize_image(&essence, &exec, &opts); // Box 3
/// ```
pub trait ModelPrepExt {
    /// Run Box 1 preparation against the model's
    /// [`crate::collections::dataset::model::Model::essence_seed`] and the
    /// supplied feature marks.
    fn prepare_for(&self, features: Vec<FeatureMark>) -> Result<ModelEssence, PreparationError>;
}

impl<M: crate::collections::dataset::model::Model + ?Sized> ModelPrepExt for M {
    fn prepare_for(&self, features: Vec<FeatureMark>) -> Result<ModelEssence, PreparationError> {
        prepare_model(self.spec().clone(), self.essence_seed(), features)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::feature::featstruct::{FeatDict, FeatStruct, FeatValue};
    use crate::collections::dataset::feature::mediator::{
        ArtifactKind, MediatorId, MediatorProvenance,
    };
    use crate::collections::dataset::model::{ModelId, ModelKind, ModelView};
    use crate::collections::dataset::plan::{Plan, PlanSource};

    fn spec() -> ModelSpec {
        ModelSpec {
            id: ModelId("test".to_string()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Tokens,
            output: ModelView::Features,
            description: None,
        }
    }

    fn feature(name: &str) -> Feature {
        Feature::new(Plan::new(PlanSource::Var("x".to_string()))).named(name)
    }

    fn dict(pairs: &[(&str, FeatValue)]) -> FeatStruct {
        let mut d = FeatDict::new();
        for (k, v) in pairs {
            d.insert((*k).to_string(), v.clone());
        }
        FeatStruct::Dict(d)
    }

    fn feature_provenance(id: &str) -> MediatorProvenance {
        MediatorProvenance::new(MediatorId::feature(id), "feature", "test", "v1", "unit")
            .with_artifact_kind(ArtifactKind::Language)
    }

    fn model_provenance(id: &str) -> MediatorProvenance {
        MediatorProvenance::new(MediatorId::model(id), "model", "test", "v1", "unit")
    }

    #[test]
    fn no_mark_is_contingent() {
        let essence =
            prepare_model(spec(), None, vec![FeatureMark::contingent(feature("f1"))]).unwrap();
        assert_eq!(essence.features.len(), 1);
        assert_eq!(essence.features[0].modality, Modality::Contingent);
        assert!(essence.accumulated.is_none());
    }

    #[test]
    fn required_mark_with_no_seed_is_necessary() {
        let m = dict(&[("pos", FeatValue::text("noun"))]);
        let essence = prepare_model(
            spec(),
            None,
            vec![FeatureMark::required(feature("f1"), m.clone())],
        )
        .unwrap();
        assert_eq!(essence.features[0].modality, Modality::Necessary);
        assert_eq!(essence.accumulated.as_ref(), Some(&m));
    }

    #[test]
    fn feature_provenance_survives_prepare_model() {
        let provenance = feature_provenance("feature:pos");
        let essence = prepare_model(
            spec(),
            None,
            vec![FeatureMark::contingent(feature("pos")).with_provenance(provenance.clone())],
        )
        .unwrap();

        assert_eq!(essence.features[0].provenance.as_ref(), Some(&provenance));
        assert!(essence.model_provenance.is_none());
    }

    #[test]
    fn model_provenance_survives_prepare_model_with_provenance() {
        let provenance = model_provenance("model:test");
        let essence =
            prepare_model_with_provenance(spec(), None, vec![], provenance.clone()).unwrap();

        assert_eq!(essence.model_provenance.as_ref(), Some(&provenance));
        assert!(essence.features.is_empty());
    }

    #[test]
    fn contradictory_mark_is_impossible() {
        let seed = dict(&[("pos", FeatValue::text("noun"))]);
        let bad = dict(&[("pos", FeatValue::text("verb"))]);
        let essence = prepare_model(
            spec(),
            Some(seed.clone()),
            vec![FeatureMark::required(feature("clash"), bad)],
        )
        .unwrap();
        assert_eq!(essence.features[0].modality, Modality::Impossible);
        // Accumulated essence is preserved across contradictions.
        assert_eq!(essence.accumulated.as_ref(), Some(&seed));
        assert!(essence.report.any_impossible());
    }

    #[test]
    fn entailed_mark_is_necessary() {
        let seed = dict(&[
            ("pos", FeatValue::text("noun")),
            ("num", FeatValue::text("sg")),
        ]);
        let entailed = dict(&[("pos", FeatValue::text("noun"))]);
        let essence = prepare_model(
            spec(),
            Some(seed.clone()),
            vec![FeatureMark::optional(feature("f"), entailed)],
        )
        .unwrap();
        assert_eq!(essence.features[0].modality, Modality::Necessary);
        assert_eq!(essence.accumulated.as_ref(), Some(&seed));
    }

    #[test]
    fn executable_skips_impossibilities() {
        let seed = dict(&[("pos", FeatValue::text("noun"))]);
        let bad = dict(&[("pos", FeatValue::text("verb"))]);
        let ok = dict(&[("num", FeatValue::text("sg"))]);
        let essence = prepare_model(
            spec(),
            Some(seed),
            vec![
                FeatureMark::required(feature("a"), bad),
                FeatureMark::optional(feature("b"), ok),
                FeatureMark::contingent(feature("c")),
            ],
        )
        .unwrap();
        let names: Vec<_> = essence
            .executable()
            .map(|m| m.feature.name().unwrap().to_string())
            .collect();
        assert_eq!(names, vec!["b".to_string(), "c".to_string()]);
        assert_eq!(essence.impossibilities().count(), 1);
    }

    #[test]
    fn model_prep_ext_routes_essence_seed() {
        use crate::collections::dataset::model::{Model, ModelSpec};

        struct SeededModel {
            spec: ModelSpec,
            seed: FeatStruct,
        }
        impl Model for SeededModel {
            fn spec(&self) -> &ModelSpec {
                &self.spec
            }
            fn apply(
                &self,
                _dataset: &crate::collections::dataset::Dataset,
                _ctx: &crate::collections::dataset::model::ModelContext,
            ) -> crate::collections::dataset::model::ModelResult {
                Default::default()
            }
            fn essence_seed(&self) -> Option<FeatStruct> {
                Some(self.seed.clone())
            }
        }

        let seed = dict(&[("pos", FeatValue::text("noun"))]);
        let model = SeededModel {
            spec: spec(),
            seed: seed.clone(),
        };
        let entailed = dict(&[("pos", FeatValue::text("noun"))]);
        let essence = model
            .prepare_for(vec![FeatureMark::required(feature("a"), entailed)])
            .unwrap();
        assert_eq!(essence.features.len(), 1);
        assert_eq!(essence.features[0].modality, Modality::Necessary);
        assert_eq!(essence.accumulated.as_ref(), Some(&seed));
    }

    #[test]
    fn marked_feature_lifts_mark_into_feature_expr() {
        use crate::collections::dataset::dsl::expressions::feature::FeatureExpr;

        let m = dict(&[("pos", FeatValue::text("noun"))]);
        let essence = prepare_model(
            spec(),
            None,
            vec![FeatureMark::required(feature("a"), m.clone())],
        )
        .unwrap();

        let lifted = essence.features[0].mark_expr().unwrap();
        match &lifted {
            FeatureExpr::Mark(mark) => assert_eq!(mark, &format!("{m:?}")),
            other => panic!("expected FeatureExpr::Mark, got {other:?}"),
        }

        // A markless feature returns None.
        let bare =
            prepare_model(spec(), None, vec![FeatureMark::contingent(feature("b"))]).unwrap();
        assert!(bare.features[0].mark_expr().is_none());
    }

    #[test]
    fn a_row_question_the_seed_rules_out_is_refused_under_an_axiom_and_asked_under_a_focus() {
        let seed = || Some(dict(&[("kind", FeatValue::text("animal"))]));
        let question = |name: &str, sort: &str| {
            FeatureMark::optional(feature(name), dict(&[("kind", FeatValue::text(sort))])).of_each_row()
        };

        // an axiom: every row is an animal, so "is this row a plant?" can never be true of any row
        let axiom = prepare_model_forced(spec(), seed(), SeedForce::Axiom, vec![question("is_plant", "plant")], None, None).unwrap();
        assert_eq!(axiom.features[0].modality, Modality::Impossible);
        assert_eq!(axiom.seed_force, SeedForce::Axiom);

        // a focus: the Model is about animals; whether a row is a plant is a meaningful question
        let focus = prepare_model_forced(spec(), seed(), SeedForce::Focus, vec![question("is_plant", "plant")], None, None).unwrap();
        assert_eq!(focus.features[0].modality, Modality::Contingent);
        assert_eq!(focus.seed_force, SeedForce::Focus);

        // an assertion about the Model is unified with the seed under either force
        for force in [SeedForce::Axiom, SeedForce::Focus] {
            let assertion = FeatureMark::optional(feature("says_plant"), dict(&[("kind", FeatValue::text("plant"))]));
            let essence = prepare_model_forced(spec(), seed(), force, vec![assertion], None, None).unwrap();
            assert_eq!(essence.features[0].modality, Modality::Impossible, "{force:?}");
        }

        // the default is the reading already applied to questions
        assert_eq!(SeedForce::default(), SeedForce::Axiom);
        assert_eq!(SeedForce::parse("focus"), Some(SeedForce::Focus));
        assert_eq!(SeedForce::parse("maybe"), None);
    }
}
