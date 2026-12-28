//! MetaFrame is the Learning view of Model, Feature, and Plan.
//!
//! A MetaFrame determines a BaseFrame. Its Model is a prepared
//! [`ModelEssence`] (the Model and its marked Features, resolved by unification),
//! its Features are additive columns, and its Plan is a relational composition
//! over the frame the Features expand. It is deferred: nothing runs until
//! [`MetaFrame::materialize`].
//!
//! Plan prepares the submitted Features against the Model and controls materialization. Each Feature is admitted against the frame
//! as Polars resolves it, the Plan is lowered on top of the admitted Features,
//! and MetaFrame retains the result: the appearance, the
//! [`Admission`] that says what was and was not admitted and why, the Box 3
//! image, and the lowered Polars plan. Nonappearance is kept with its reasons,
//! queryable as a DataFrame, and is never dropped silently.
//!
//! In the BF:MF Chakra, [`MetaFrame::fit`] returns a revised MetaFrame and
//! [`MetaFrame::predict`] returns a realized BaseFrame. [`MetaFrame::process`]
//! exposes the underlying stage, including the grounds of admission.
//!
//! ```ignore
//! let fitted = model.fit(&observations)?;
//! let predicted = fitted.predict(&new_cases)?;
//! ```
//!
//! A Plan is closed over MetaFrames: [`MetaFrameMaterialization::then`] takes the
//! expanded result as the source of the next MetaFrame, so
//! `Plan(MetaFrame) -> MetaFrame'`. Each stage's record is carried forward in
//! [`MetaFrameMaterialization::history`]. Stage boundaries are deliberately
//! eager: an admitted appearance is a persistent Frame, a realized determination,
//! and the next stage reads it as such rather than as a deferred plan.

use std::sync::Arc;

use crate::collections::dataframe::pl::PolarsResult;

use crate::collections::dataframe::GDSPlan;
use crate::collections::dataset::core::frame::FrameError;
use crate::collections::dataset::core::taxonomy::TaxonomyError;
use crate::collections::dataset::feature::featstruct::FeatStruct;
use crate::collections::dataset::feature::mediator::RationalMediatingFrame;
use crate::collections::dataset::lab::compile::OntologyDataFrameImage;
use crate::collections::dataset::model::appropriateness::{
    Inappropriate, MeaningSchema, RealizedMeanings,
};
use crate::collections::dataset::model::component::Model;
use crate::collections::dataset::model::seed::SeedForce;
use crate::collections::dataset::model::ModelSpec;
use crate::collections::dataset::plan::dependency::{
    DependencyCycle, FeatureDependencies, TypedLink,
};
use crate::collections::dataset::plan::prep::{JudgmentInput, ModelEssence, PreparationError, PreparedFeature};

use crate::collections::dataset::model::seed::{SeedCheck, SeedReadError};
use crate::collections::dataset::BaseFrame;
use crate::collections::dataset::Dataset;

use crate::collections::dataframe::GDSIrPlan;

use crate::collections::dataset::plan::{
    Admission, AdmittedRowJudgment, BrokenPromise, EvalMode, FormProposal, JudgmentReport,
    JudgmentWarrant, Plan,
    PlanEnv, PlanError, PlanPreparation, PlanPreparationError, PlannerError, RefusalReason,
};

#[derive(Debug, thiserror::Error)]
pub enum MetaFrameError {
    #[error("Model `{model}` cannot supply a predicate: {reason}")]
    InvalidPredicate { model: String, reason: String },

    #[error("Feature `{feature}` refused ({reason:?}): {ground}")]
    RefusedPrediction {
        feature: String,
        reason: RefusalReason,
        ground: String,
    },

    #[error("cannot derive Feature `{feature}`: {reason}")]
    InvalidDerivation { feature: String, reason: String },

    #[error("invalid Seed Feature `{feature}`: {reason}")]
    InvalidSeed { feature: String, reason: String },

    #[error("MetaFrame requires a Model anchor")]
    MissingModel,

    #[error("MetaFrame requires at least one Feature")]
    MissingFeature,

    #[error("Feature at position {index} needs a name")]
    MissingFeatureName { index: usize },

    #[error("Feature name `{name}` is used more than once in this Model")]
    DuplicateFeatureName { name: String },
    #[error("empty or repeated Feature ID `{id}`")]
    InvalidFeatureId { id: String },

    /// Features that read each other's columns in a ring have no order to run in.
    #[error("{0}")]
    CyclicFeatures(DependencyCycle),

    #[error("model preparation failed: {0:?}")]
    Preparation(PreparationError),

    #[error(transparent)]
    Plan(#[from] PlanError),

    /// The Plan reads something the admitted Features and the source do not
    /// provide. `refused` names any refused Feature the failure points at.
    #[error("the Plan does not resolve against the admitted Features: {reason}{refused}")]
    Unresolved { reason: String, refused: String },

    #[error("Plan inference at step {step} is not warranted: {reason}")]
    InvalidInference { step: usize, reason: String },

    #[error("Plan source {actual} differs from expected Dataset {expected}")]
    SourceMismatch { expected: String, actual: String },
}

impl From<PlanPreparationError> for MetaFrameError {
    fn from(error: PlanPreparationError) -> Self {
        match error {
            PlanPreparationError::InvalidFeatureId { id } => Self::InvalidFeatureId { id },
            PlanPreparationError::MissingModel => Self::MissingModel,
            PlanPreparationError::MissingFeature => Self::MissingFeature,
            PlanPreparationError::MissingFeatureName { index } => {
                Self::MissingFeatureName { index }
            }
            PlanPreparationError::DuplicateFeatureName { name } => {
                Self::DuplicateFeatureName { name }
            }
            PlanPreparationError::CyclicFeatures(cycle) => Self::CyclicFeatures(cycle),
            PlanPreparationError::Preparation(error) => Self::Preparation(error),
        }
    }
}

/// The checked ground of one Plan inference in a materialized stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InferenceRecord {
    pub premise: String,
    pub output: String,
    pub attribute: String,
    pub specific_sort: String,
    pub general_sort: String,
    pub taxonomy_fingerprint: String,
}

/// The enclosing stage: a prepared Model with its Features and the Plan that
/// controls their execution. MetaFrame retains the stage and its receipts.
#[derive(Debug, Clone)]
pub struct MetaFrame {
    essence: ModelEssence,
    plan: Plan,
    lineage: Vec<StageRecord>,
    // A fit informs the Model. Its output need not be the next input.
    last_fit: Option<Arc<StageRecord>>,
    // An explicit prediction requires its own admission and all its providers.
    // A same-named input cannot substitute for a refused Feature.
    required_prediction: Option<String>,
    schema: Option<MeaningSchema>,
    dependencies: FeatureDependencies,
}

impl MetaFrame {
    /// Build a MetaFrame from a Model spec, its seed essence, the marked
    /// Features, and a Plan.
    ///
    /// Preparation checks each Feature's structural content against the essence. A Feature
    /// whose content contradicts it is admitted to the MetaFrame as `Impossible`
    /// and recorded, not refused here.
    pub fn build(
        spec: ModelSpec,
        seed: Option<FeatStruct>,
        marks: Vec<JudgmentInput>,
        plan: Plan,
    ) -> Result<Self, MetaFrameError> {
        Ok(Self::from_preparation(plan.prepare(marks, spec, seed)?))
    }

    /// Resolve the initial FeatStruct by Feature ID. Two different Features
    /// may have identical FeatStructs, so the binding must remain explicit.
    pub fn build_seeded(
        spec: ModelSpec,
        feature: &str,
        force: SeedForce,
        marks: Vec<JudgmentInput>,
        plan: Plan,
    ) -> Result<Self, MetaFrameError> {
        let invalid = |reason: &str| MetaFrameError::InvalidSeed {
            feature: feature.into(),
            reason: reason.into(),
        };
        let source = marks.iter().find(|m| m.feature.binding_id() == Some(feature))
            .ok_or_else(|| invalid("no such Feature in this Model"))?;
        let seed = source.featstruct.clone().ok_or_else(|| invalid("missing FeatStruct"))?;
        let mut prepared = crate::collections::dataset::plan::prepare_model_forced(
            spec, Some(seed), force, marks, None, None,
        ).map_err(MetaFrameError::Preparation)?;
        prepared.seed_feature = Some(feature.to_owned());
        Self::from_essence(prepared, plan)
    }

    pub(crate) fn require_prediction(mut self, feature: &str) -> Self {
        self.required_prediction = Some(feature.to_owned());
        self
    }

    /// Observe an already-prepared Model and its Features under this Plan.
    pub fn from_essence(essence: ModelEssence, plan: Plan) -> Result<Self, MetaFrameError> {
        Ok(Self::from_preparation(plan.bind_prepared(essence)?))
    }

    /// Rebind the trial's Features while preserving the source, Form and lineage.
    pub(super) fn trial_frame(&self, essence: ModelEssence) -> Result<Self, MetaFrameError> {
        let mut trial = Self::from_essence(essence, self.plan.clone())?;
        trial.schema = self.schema.clone();
        trial.lineage = self.lineage.clone();
        trial.last_fit = self.last_fit.clone();
        Ok(trial)
    }

    fn from_preparation(prepared: PlanPreparation) -> Self {
        Self {
            essence: prepared.essence,
            plan: prepared.plan,
            lineage: Vec::new(),
            last_fit: None,
            required_prediction: None,
            schema: None,
            dependencies: prepared.dependencies,
        }
    }

    /// The dependencies among the Features: which reads a column another adds, the order
    /// they run in, and what is lost if one is refused. The Features run providers
    /// first whatever order they were written in.
    pub fn dependencies(&self) -> &FeatureDependencies {
        &self.dependencies
    }

    /// The dependencies typed by the Model's Form: each link with whether it is well typed
    /// (the provider promises a sort at or below the one the reader requires), ill typed,
    /// or untyped. Without a Form every link is untyped.
    pub fn typed_dependencies(&self) -> Vec<TypedLink> {
        self.plan
            .typed_dependencies(&self.essence, &self.dependencies, self.schema.as_ref())
    }

    pub fn essence(&self) -> &ModelEssence {
        &self.essence
    }

    /// The Model's prepared judgment addressed by the Feature's name. Its Feature,
    /// partial FeatStruct, subject, and current standing stay together here;
    /// the Plan decides whether it can execute against a particular source.
    pub fn judgment(&self, feature_name: &str) -> Option<&PreparedFeature> {
        self.essence.features.iter().find(|marked| marked.feature.name() == Some(feature_name))
    }

    /// Give the Model its meaning schema: the Form, which meanings its faculty can
    /// disclose and where. A Feature whose mark is not appropriate to it is refused
    /// as [`crate::collections::dataset::plan::RefusalReason::Inappropriate`], and the schema persists to later stages.
    pub fn with_schema(mut self, schema: MeaningSchema) -> Self {
        self.reprepare(Some(&schema), self.essence.seed_force);
        self.schema = Some(schema);
        self
    }

    /// Say what the Model's seed asserts of the rows ([`SeedForce`]). Box 1 runs again, so the order of the
    /// builder calls does not matter.
    pub fn with_seed_force(mut self, force: SeedForce) -> Self {
        let schema = self.schema.clone();
        self.reprepare(schema.as_ref(), force);
        self
    }

    /// What the Model's seed asserts of the rows it is applied to.
    pub fn seed_force(&self) -> SeedForce {
        self.essence.seed_force
    }

    /// Box 1 again under `schema` and `force`, so a mark the faculty cannot disclose is not folded into the essence
    /// and cannot poison the marks that are appropriate.
    fn reprepare(&mut self, schema: Option<&MeaningSchema>, force: SeedForce) {
        if let Ok(prepared) = self.plan.reprepare_essence(&self.essence, schema, force) {
            self.essence = prepared;
        }
    }

    pub fn schema(&self) -> Option<&MeaningSchema> {
        self.schema.as_ref()
    }

    /// A dry run: what giving this MetaFrame the Form `newer` would change. The Form's own
    /// schema difference against the one it has (none yet: nothing changes about nothing), and
    /// what it would do to the Features already here: which marks stop being appropriate and
    /// which start. Nothing is changed. This is the Model asking what a new Mark would do to
    /// it, before it accepts it (`with_schema` is the accepting).
    pub fn propose_form(&self, newer: &MeaningSchema) -> Result<FormProposal, TaxonomyError> {
        self.plan
            .propose_form(&self.essence, self.schema.as_ref(), newer)
    }

    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    pub fn model_anchor(&self) -> &str {
        &self.essence.spec.id.0
    }

    /// The stages that produced this MetaFrame's source, oldest first. Empty for
    /// a MetaFrame built over a source that is not itself an expanded MetaFrame.
    pub fn lineage(&self) -> &[StageRecord] {
        &self.lineage
    }

    /// Run the complete Model–Feature–Plan stage on an explicit BaseFrame.
    /// The input replaces the Plan's source for this call only. A new population
    /// starts a fresh appearance history, even when the Model came from `then`.
    pub fn process(&self, base: &BaseFrame) -> Result<MetaFrameMaterialization, MetaFrameError> {
        let mut bound = self.clone();
        bound.plan.bind_base(base);
        if let Some(previous) = bound.lineage.last() {
            if previous.end != base.fingerprint() {
                bound.lineage.clear();
            }
        }
        bound.materialize(&PlanEnv::new(), EvalMode::Fit)
    }

    fn check_feature_admission(&self, name: &str, admission: &Admission) -> Result<(), MetaFrameError> {
        if admission.refused().is_empty() {
            return Ok(());
        }
        let providers = self.dependencies.upstream(name);
        if let Some(refusal) = admission.refused().iter()
            .find(|r| r.feature == name || providers.contains(&r.feature))
        {
            return Err(MetaFrameError::RefusedPrediction {
                feature: refusal.feature.clone(),
                reason: refusal.reason,
                ground: refusal.ground.clone(),
            });
        }
        Ok(())
    }

    /// BF → MF. Use the stage's evidenced essence as the next seed of this
    /// same Model and reconsider its original Features under the same Form.
    /// Only executed Model marks extend the seed. A row judgment stays local
    /// to its rows. Execution alone does not prove a mark true of every row.
    ///
    /// This is structural fitting. It preserves the authored Plan and its
    /// source, so one can apply the fitted Model to a different BaseFrame.
    /// An optional mark entailed by the new seed becomes necessary and can
    /// constrain subsequent predictions. Unmarked Features add no new seed.
    pub fn fit(&self, base: &BaseFrame) -> Result<Self, MetaFrameError> {
        let mut stage = self.process(base)?;
        let record = stage
            .history
            .pop()
            .expect("a materialization records its stage");
        let mut fitted = self.clone();
        if fitted.essence.seed != record.essence {
            fitted.essence.seed_feature = None;
        }
        fitted.essence.seed = record.essence.clone();
        fitted.essence = fitted
            .plan
            .reprepare_essence(&fitted.essence, fitted.schema(), fitted.seed_force())
            .map_err(MetaFrameError::Preparation)?;
        fitted.last_fit = Some(Arc::new(record));
        Ok(fitted)
    }

    /// The most recent fit's in-memory evidence, including refused Features.
    /// This is separate from the contiguous source history in [`Self::lineage`].
    pub fn last_fit(&self) -> Option<&StageRecord> {
        self.last_fit.as_deref()
    }

    /// MF → BF. Apply the current Model without revising it. The returned
    /// BaseFrame retains Node, Link and Path. Use [`Self::process`] instead
    /// when the caller also needs the admission and judgment reports.
    pub fn predict(&self, base: &BaseFrame) -> Result<BaseFrame, MetaFrameError> {
        Ok(self.process(base)?.base)
    }

    /// Names offered to this stage, including Features later refused. These
    /// Plan anchors are not a Model's established Marks or its admitted terms.
    pub fn feature_anchors(&self) -> &[String] {
        &self.plan.synthesis().feature_anchors
    }

    /// Execute the MetaFrame into its expanded form.
    ///
    /// Delegate the stage to Plan, then retain its appearance and receipts.
    /// A Plan that reads a column no admitted Feature provides fails with the
    /// refused Feature named when there is one.
    pub fn materialize(
        &self,
        env: &PlanEnv,
        mode: EvalMode,
    ) -> Result<MetaFrameMaterialization, MetaFrameError> {
        self.materialize_over(env, mode, None)
    }

    pub(crate) fn materialize_over(
        &self,
        env: &PlanEnv,
        mode: EvalMode,
        expected_source: Option<&str>,
    ) -> Result<MetaFrameMaterialization, MetaFrameError> {
        let mut seed_name = None;
        if let Some(id) = self.essence.seed_feature.as_deref() {
            let invalid = |reason| MetaFrameError::InvalidSeed { feature: id.into(), reason };
            let source = self.essence.features.iter()
                .find(|f| f.feature.binding_id() == Some(id))
                .ok_or_else(|| invalid("missing Feature".into()))?;
            let mark = source.featstruct.as_ref()
                .filter(|mark| Some(*mark) == self.essence.seed.as_ref())
                .ok_or_else(|| invalid("missing or changed FeatStruct".into()))?;
            if let Some(form) = self.schema() {
                if let Some(issue) = form.check(mark).first() {
                    return Err(invalid(issue.to_string()));
                }
            }
            seed_name = source.feature.name();
        }
        let stage = self
            .plan
            .evaluate(
                &self.essence,
                self.schema.as_ref(),
                env,
                mode,
                expected_source,
            )
            .map_err(|error| match error {
                PlannerError::SourceMismatch { expected, actual } => {
                    MetaFrameError::SourceMismatch { expected, actual }
                }
                PlannerError::Inference { step, reason } => {
                    MetaFrameError::InvalidInference { step, reason }
                }
                PlannerError::Unresolved { reason, refused } => {
                    MetaFrameError::Unresolved { reason, refused }
                }
                PlannerError::Plan(error) => MetaFrameError::Plan(error),
            })?;
        for name in self.required_prediction.as_deref().into_iter().chain(seed_name) {
            self.check_feature_admission(name, &stage.admission)?;
        }
        let mut history = self.lineage.clone();
        history.push(StageRecord {
            model: self.model_anchor().to_string(),
            plan: self.plan.name().map(str::to_string),
            admission: stage.admission,
            image: stage.image,
            rows: stage.base.row_count(),
            columns: stage.base.column_names(),
            beginning: stage.beginning,
            end: stage.end,
            essence: stage.evidenced_essence,
            seed_input: stage.seed_input,
            inferences: stage
                .inferences
                .into_iter()
                .map(|inference| InferenceRecord {
                    premise: inference.premise,
                    output: inference.output,
                    attribute: inference.attribute,
                    specific_sort: inference.specific_sort,
                    general_sort: inference.general_sort,
                    taxonomy_fingerprint: inference.taxonomy_fingerprint,
                })
                .collect(),
        });
        Ok(MetaFrameMaterialization {
            meta_frame: self.clone(),
            source_fingerprint: stage.source_fingerprint,
            appearance: stage.appearance,
            mode,
            history,
            base: stage.base,
            realized: stage.realized,
            judgment_report: stage.judgment_report,
        })
    }
}

/// The record one stage leaves behind: which Model ran, what it admitted and
/// refused, the image it realized, and the shape of the appearance it produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageRecord {
    pub model: String,
    pub plan: Option<String>,
    pub admission: Admission,
    pub image: OntologyDataFrameImage,
    pub rows: usize,
    pub columns: Vec<String>,
    /// The Beginning of the dyad: the fingerprint of the source this stage started
    /// from. It equals the previous stage's `end`, by construction in memory and by
    /// check on disk.
    pub beginning: String,
    /// The End of the dyad: the fingerprint of the appearance this stage concluded.
    pub end: String,
    /// The essence this stage's doing evidenced: the seed unified with the marks
    /// of the Features that were executed. A mark whose Feature was refused is not
    /// evidenced, so it does not persist.
    pub essence: Option<FeatStruct>,
    /// The Model's seed checked against the Model's **input**, the source before any Feature or Plan ran (`None` if
    /// the Model has no seed). Recorded here so that a Plan cannot make a counterexample disappear from the
    /// Model's record by filtering its row or dropping its column. In memory only: not yet written to `.frame/`.
    pub seed_input: Option<Result<SeedCheck, SeedReadError>>,
    /// The taxonomy grounds of Plan inferences validated for this stage.
    pub inferences: Vec<InferenceRecord>,
}

/// The expanded MetaFrame: the DataFrame appearance together with everything
/// that determined it. This is the identity-in-difference LogicFrame returns:
/// neither side is discarded.
#[derive(Debug, Clone)]
pub struct MetaFrameMaterialization {
    /// Full Plan input, even when the appearance was limited by Preview.
    pub(crate) source_fingerprint: String,
    meta_frame: MetaFrame,
    appearance: Dataset,
    mode: EvalMode,
    history: Vec<StageRecord>,
    base: BaseFrame,
    realized: Option<RealizedMeanings>,
    judgment_report: JudgmentReport,
}

impl MetaFrameMaterialization {
    /// The Planner's final analysis of this stage's judgments.
    pub fn judgments(&self) -> JudgmentReport {
        self.judgment_report.clone()
    }

    /// One row judgment with its admission, observed agreement, conflicts, and
    /// the Model's standing on the same stage.
    pub fn judgment_warrant(&self, feature: &str) -> Result<JudgmentWarrant<'_>, String> {
        self.judgment_report.warrant(
            &self.meta_frame.essence.spec,
            self.meta_frame.schema(),
            feature,
            self.mode,
        )
    }

    pub fn meta_frame(&self) -> &MetaFrame {
        &self.meta_frame
    }

    /// The promises the data does not keep. An admitted Feature whose mark says a sort for
    /// a column it added (under the Model's Form) promises the column holds that sort or
    /// below; this reads the column and reports the values that are not. Typed edges check
    /// the promises against what readers require before anything runs; this is the Valuation
    /// holding the provider to its word afterwards.
    pub fn broken_promises(&self) -> Vec<BrokenPromise> {
        Plan::broken_promises(
            self.meta_frame.essence(),
            self.meta_frame.schema(),
            self.admission(),
            self.base.node(),
        )
    }

    pub fn appearance(&self) -> &Dataset {
        &self.appearance
    }

    pub fn mode(&self) -> EvalMode {
        self.mode
    }

    /// The Valuation: the meanings the appearance actually realizes for the Model's
    /// schema (the Arthas), when the Model has one.
    pub fn valuation(&self) -> Option<&RealizedMeanings> {
        self.realized.as_ref()
    }

    /// The realized meanings the schema does not license: the Valuation failing
    /// the Form. Empty when they agree, or when the Model has no schema.
    pub fn valuation_violations(&self) -> Vec<Inappropriate> {
        match (self.meta_frame.schema(), &self.realized) {
            (Some(schema), Some(realized)) => schema.violations_of(realized),
            _ => Vec::new(),
        }
    }

    /// This stage's record: the last entry of [`Self::history`].
    fn stage(&self) -> &StageRecord {
        self.history
            .last()
            .expect("a materialization always records its own stage")
    }

    /// What this stage admitted and refused.
    pub fn admission(&self) -> &Admission {
        &self.stage().admission
    }

    /// The admitted row judgment and its Form in this materialized stage.
    pub fn admitted_row_judgment(&self, feature: &str) -> Result<AdmittedRowJudgment<'_>, String> {
        Plan::admitted_row_judgment(
            self.meta_frame.essence(),
            self.meta_frame.schema(),
            self.admission().admitted(),
            feature,
        )
    }

    /// The Box 3 image: the Model's account of what it committed to, refusals
    /// included, as DataFrame-shaped tables.
    pub fn image(&self) -> &OntologyDataFrameImage {
        &self.stage().image
    }

    /// Every stage that led here, oldest first, ending with this one.
    pub fn history(&self) -> &[StageRecord] {
        &self.history
    }

    /// True when every stage began from what the one before it produced: the End of
    /// each is the Beginning of the next.
    pub fn history_is_continuous(&self) -> bool {
        self.history
            .windows(2)
            .all(|pair| pair[1].beginning == pair[0].end)
    }

    /// The Persistent Model of this stage: the Model and the essence its doing
    /// evidenced.
    pub fn persistent_model(&self) -> Model {
        Model {
            spec: self.meta_frame.essence().spec.clone(),
            schema: self.meta_frame.schema().cloned(),
            essence: self.stage().essence.clone(),
            seed_force: self.meta_frame.seed_force(),
        }
    }

    /// The closure step, `Plan(MetaFrame) -> MetaFrame'`: this appearance becomes
    /// the source of the next MetaFrame, which carries every stage so far, and the
    /// next Model begins from the essence this stage evidenced (the Return).
    ///
    /// `plan` composes the next Plan over that source. The next Model's Features
    /// may read any column this appearance kept, including columns earlier
    /// Features added, and they must be consistent with the carried essence; they
    /// cannot read what an earlier Plan dropped. Use [`Self::then_from`] to begin
    /// from a different essence.
    pub fn then(
        &self,
        spec: ModelSpec,
        marks: Vec<JudgmentInput>,
        plan: impl FnOnce(Plan) -> Plan,
    ) -> Result<MetaFrame, MetaFrameError> {
        self.then_from(spec, self.stage().essence.clone(), marks, plan)
    }

    /// Like [`Self::then`], but the next Model begins from `seed` instead of the
    /// essence this stage evidenced.
    pub fn then_from(
        &self,
        spec: ModelSpec,
        seed: Option<FeatStruct>,
        marks: Vec<JudgmentInput>,
        plan: impl FnOnce(Plan) -> Plan,
    ) -> Result<MetaFrame, MetaFrameError> {
        let source = Plan::from_dataset(self.appearance.clone());
        let mut next = MetaFrame::build(spec, seed, marks, plan(source))?
            .with_seed_force(self.meta_frame.seed_force());
        next.lineage = self.history.clone();
        Ok(match self.meta_frame.schema() {
            Some(schema) => next.with_schema(schema.clone()),
            None => next,
        })
    }

    /// Every refusal across every stage as one BaseFrame with columns `stage`
    /// (index into [`Self::history`]), `model`, `feature`, `reason`, `ground`.
    pub fn history_refusals_frame(&self) -> Result<BaseFrame, FrameError> {
        Admission::history_refusals_frame(
            self.history.iter().map(|stage| (stage.model.as_str(), &stage.admission)),
        )
    }

    /// The Base this stage left: what appeared, the Features' deferred computation of the
    /// source, and the plan as lowered.
    pub fn base(&self) -> BaseFrame {
        self.base_ref().clone()
    }

    /// Keep this stage's evaluated graph Link rows with its deferred computation.
    /// The computation must supply string Link IDs and endpoints.
    pub fn materialize_link_column(&mut self) -> PolarsResult<()> {
        self.base.materialize_link_column()
    }

    /// Save one matched walk with this stage's BaseFrame Path.
    pub fn add_path_walk(
        &mut self,
        walk: crate::collections::dataset::path::walk::PathWalk,
    ) -> Result<(), crate::collections::dataset::core::frame::FrameError> {
        self.base.add_walk(walk)
    }

    pub(crate) fn base_ref(&self) -> &BaseFrame {
        &self.base
    }

    /// The Polars plan as lowered: the admitted Features, then the Plan.
    pub fn lowered(&self) -> &GDSPlan {
        self.base.plan()
    }

    /// The same plan after Polars' optimizer. Its output schema is the
    /// appearance's: optimization changes how the result is computed, not what
    /// it is.
    pub fn optimized(&self) -> PolarsResult<GDSIrPlan> {
        self.base.path().optimized()
    }

    /// Report the relations established by this stage's admission. For the
    /// order before execution, use [`MetaFrame::dependency_order`].
    /// The Model conditions every Feature, and
    /// each admitted Feature projects toward the Plan. A refused Feature is
    /// conditioned but never reaches the Plan.
    pub fn mediation(&self) -> RationalMediatingFrame {
        self.meta_frame
            .plan()
            .mediation(self.meta_frame.essence(), self.admission())
    }

    pub fn into_parts(self) -> (Dataset, MetaFrame) {
        (self.appearance, self.meta_frame)
    }
}

#[cfg(test)]
mod tests {
    use crate::collections::dataframe::GDSDataFrame;
    use crate::collections::dataframe::pl::DataFrame;
    use crate::collections::dataset::core::taxonomy::Compatibility;
    use crate::collections::dataset::model::appropriateness::EdgeTyping;
    use crate::collections::dataframe::pl::{NamedFrom, Series};
    use crate::collections::dataframe::{col, lit};
    use crate::collections::dataset::feature::featstruct::parse_featstruct;
    use crate::collections::dataset::feature::mediator::DialecticalBindingRelation;
    use crate::collections::dataset::feature::Feature;
    use crate::collections::dataset::model::builder::FormBuilder;
    use crate::collections::dataset::model::{ModelId, ModelKind, ModelView};
    use crate::collections::dataset::plan::RefusalReason;
    use crate::tbl_def;

    use super::*;

    fn spec(id: &str) -> ModelSpec {
        ModelSpec {
            id: ModelId(id.to_string()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Features,
            output: ModelView::Features,
            description: None,
        }
    }

    fn numbers() -> Dataset {
        Dataset::new(tbl_def!((value: i64 => [1, 2, 3])).expect("table"))
    }

    fn additive(name: &str, expr: crate::collections::dataframe::GDSExpr) -> Feature {
        Feature::additive(name, expr)
    }

    fn double() -> JudgmentInput {
        JudgmentInput::contingent(additive("double", col("value") * lit(2_i64)))
    }

    /// A Feature that reads a column the frame does not have.
    fn ghost() -> JudgmentInput {
        JudgmentInput::contingent(additive("ghost", col("nope") * lit(2_i64)))
    }

    /// A Feature whose mark contradicts the seed essence `[kind=noun]`.
    fn contradicting() -> JudgmentInput {
        JudgmentInput::required(
            additive("verbish", col("value") + lit(1_i64)),
            parse_featstruct("[kind='verb']").expect("featstruct"),
        )
    }

    fn seed() -> Option<FeatStruct> {
        Some(parse_featstruct("[kind='noun']").expect("featstruct"))
    }

    fn column_names(dataset: &Dataset) -> Vec<String> {
        dataset.column_names()
    }

    #[test]
    fn dog_judgment_infers_mammal_only_where_its_premise_holds() {
        let mut form = FormBuilder::new();
        form.root_sort("thing").unwrap();
        form.sort_under("animal", "thing").unwrap();
        form.sort_under("mammal", "animal").unwrap();
        form.sort_under("dog", "mammal").unwrap();
        form.sort_under("cat", "mammal").unwrap();
        form.license_sort("kind", "thing").unwrap();
        let schema = form.build().unwrap();
        let source = Dataset::new(GDSDataFrame::new(
            DataFrame::new(
                3,
                vec![
                    Series::new("thing".into(), ["rex", "tom", "ghost"]).into(),
                    Series::new("kind".into(), [Some("dog"), Some("cat"), None]).into(),
                ],
            )
            .unwrap(),
        ));
        let mark = JudgmentInput::optional(
            Feature::additive("is_dog",
                col("kind").eq(lit("dog")),
            ),
            parse_featstruct("[kind='dog']").unwrap(),
        )
        .of_each_row();
        let plan =
            Plan::from_dataset(source.clone()).infer_subsort("is_dog", "mammal", "inferred_mammal");
        let frame = MetaFrame::build(
            spec("model:animals"),
            Some(parse_featstruct("[kind='animal']").unwrap()),
            vec![mark],
            plan,
        )
        .unwrap()
        .with_schema(schema);
        let out = frame.materialize(&PlanEnv::new(), EvalMode::Fit).unwrap();
        let judgment = out.admitted_row_judgment("is_dog").unwrap();
        assert_eq!(
            (judgment.attribute.as_str(), judgment.sort.as_str()),
            ("kind", "dog")
        );
        assert!(out.admitted_row_judgment("absent").is_err());
        let answers: Vec<Option<bool>> = out
            .appearance()
            .table()
            .dataframe()
            .column("inferred_mammal")
            .unwrap()
            .bool()
            .unwrap()
            .iter()
            .collect();
        assert_eq!(answers, [Some(true), None, None]);
        assert_eq!(
            out.history().last().unwrap().inferences[0].specific_sort,
            "dog"
        );
        assert_eq!(
            out.history().last().unwrap().inferences[0].general_sort,
            "mammal"
        );
        let mut unwarranted = frame.clone();
        unwarranted.plan =
            Plan::from_dataset(source).infer_subsort("is_dog", "cat", "inferred_cat");
        assert!(matches!(
            unwarranted.materialize(&PlanEnv::new(), EvalMode::Fit),
            Err(MetaFrameError::InvalidInference { .. })
        ));
    }

    #[test]
    fn build_requires_a_model_and_a_feature() {
        let plan = || Plan::from_dataset(numbers());

        assert!(matches!(
            MetaFrame::build(spec(""), None, vec![double()], plan()),
            Err(MetaFrameError::MissingModel)
        ));
        assert!(matches!(
            MetaFrame::build(spec("model:numeric"), None, vec![], plan()),
            Err(MetaFrameError::MissingFeature)
        ));
        assert!(matches!(
            MetaFrame::build(
                spec("model:numeric"),
                None,
                vec![JudgmentInput::contingent(Feature::empty())],
                plan(),
            ),
            Err(MetaFrameError::MissingFeatureName { index: 0 })
        ));
        assert!(matches!(
            MetaFrame::build(spec("model:numeric"), None, vec![double(), double()], plan()),
            Err(MetaFrameError::DuplicateFeatureName { name }) if name == "double"
        ));
    }

    #[test]
    fn feature_name_addresses_the_models_prepared_judgment() {
        let frame = MetaFrame::build(
            spec("model:numeric"),
            seed(),
            vec![double(), contradicting()],
            Plan::from_dataset(numbers()),
        ).unwrap();
        assert_eq!(frame.judgment("double").unwrap().feature.name(), Some("double"));
        assert_eq!(frame.judgment("verbish").unwrap().feature.name(), Some("verbish"));
        assert!(frame.judgment("absent").is_none());
    }

    #[test]
    fn build_admits_a_contradicting_feature_and_records_it_rather_than_refusing() {
        let meta_frame = MetaFrame::build(
            spec("model:numeric"),
            seed(),
            vec![double(), contradicting()],
            Plan::from_dataset(numbers()),
        )
        .expect("a contradiction is recorded, not refused");

        assert_eq!(meta_frame.model_anchor(), "model:numeric");
        assert_eq!(
            meta_frame.feature_anchors(),
            &["double".to_string(), "verbish".to_string()]
        );
        let materialized = meta_frame.materialize(&PlanEnv::new(), EvalMode::Fit).unwrap();
        assert_eq!(materialized.admission().admitted(), ["double"]);
        assert_eq!(materialized.admission().refused()[0].feature, "verbish");
    }

    #[test]
    fn materialize_lowers_the_features_then_the_plan_and_records_the_admission() {
        let plan = Plan::from_dataset(numbers())
            .filter(col("double").gt(lit(2_i64)))
            .select([col("value"), col("double")]);
        let meta_frame = MetaFrame::build(
            spec("model:numeric"),
            seed(),
            vec![double(), ghost(), contradicting()],
            plan,
        )
        .expect("MetaFrame");

        let materialized = meta_frame
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .expect("materialized");

        // The Plan filters and selects on a column a Feature added.
        assert_eq!(materialized.appearance().row_count(), 2);
        assert_eq!(column_names(materialized.appearance()), ["value", "double"]);

        let admission = materialized.admission();
        assert_eq!(admission.admitted(), ["double"]);
        let refused: Vec<(&str, RefusalReason)> = admission
            .refused()
            .iter()
            .map(|r| (r.feature.as_str(), r.reason))
            .collect();
        assert_eq!(
            refused,
            [
                ("ghost", RefusalReason::Unrealizable),
                ("verbish", RefusalReason::ContradictsEssence)
            ]
        );
    }

    #[test]
    fn the_refusals_are_a_dataframe_that_polars_can_query() {
        let meta_frame = MetaFrame::build(
            spec("model:numeric"),
            seed(),
            vec![double(), ghost(), contradicting()],
            Plan::from_dataset(numbers()),
        )
        .expect("MetaFrame");
        let materialized = meta_frame
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .expect("materialized");

        let frame = materialized.admission().refusals_frame().expect("frame");
        let frame = frame.dataframe();

        assert_eq!(frame.shape(), (2, 3));
        let unrealizable = frame
            .lazy()
            .into_lazyframe()
            .filter(col("reason").eq(lit("unrealizable")))
            .collect()
            .expect("filtered");
        assert_eq!(unrealizable.height(), 1);
        let ground = unrealizable.column("ground").unwrap().str().unwrap().get(0);
        assert!(ground.unwrap().contains("nope"), "{ground:?}");
    }

    #[test]
    fn a_plan_reading_a_refused_feature_fails_naming_the_ground() {
        let meta_frame = MetaFrame::build(
            spec("model:numeric"),
            None,
            vec![double(), ghost()],
            Plan::from_dataset(numbers()).select([col("ghost")]),
        )
        .expect("MetaFrame");

        let error = meta_frame
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .expect_err("the Plan reads a refused Feature");

        let message = error.to_string();
        assert!(matches!(error, MetaFrameError::Unresolved { .. }));
        assert!(message.contains("Feature `ghost` was refused"), "{message}");
        assert!(message.contains("nope"), "{message}");
    }

    #[test]
    fn control_plane_steps_in_the_plan_are_refused_not_dropped() {
        let meta_frame = MetaFrame::build(
            spec("model:numeric"),
            None,
            vec![double()],
            Plan::from_dataset(numbers()).batch(2),
        )
        .expect("MetaFrame");

        let error = meta_frame
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .expect_err("batch is control-plane");

        assert!(matches!(
            error,
            MetaFrameError::Plan(PlanError::ControlPlaneStep { step: "batch", .. })
        ));
    }

    #[test]
    fn the_lowered_plan_is_inspectable_and_optimization_preserves_the_output() {
        let plan = Plan::from_dataset(numbers())
            .filter(col("double").gt(lit(2_i64)))
            .select([col("value"), col("double")]);
        let materialized = MetaFrame::build(spec("model:numeric"), None, vec![double()], plan)
            .expect("MetaFrame")
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .expect("materialized");

        // Features first (HStack), then the Plan's filter and select.
        assert_eq!(
            materialized.lowered().kinds(),
            ["Select", "Filter", "HStack", "DataFrameScan"]
        );
        let replayed = materialized
            .base()
            .plan()
            .lazy()
            .collect()
            .expect("Base plan replays");
        assert_eq!(
            GDSDataFrame::new(replayed).fingerprint(),
            materialized.appearance().table().fingerprint()
        );
        let names = |schema: crate::collections::dataframe::pl::SchemaRef| -> Vec<String> {
            schema.iter_names().map(|name| name.to_string()).collect()
        };
        let resolved = materialized.lowered().resolved().expect("resolved");
        let optimized = materialized.optimized().expect("optimized");
        assert_eq!(
            names(resolved.schema()),
            column_names(materialized.appearance())
        );
        assert_eq!(
            names(optimized.schema()),
            column_names(materialized.appearance())
        );
    }

    #[test]
    fn the_image_records_the_refusals() {
        let materialized = MetaFrame::build(
            spec("model:numeric"),
            seed(),
            vec![double(), ghost(), contradicting()],
            Plan::from_dataset(numbers()),
        )
        .expect("MetaFrame")
        .materialize(&PlanEnv::new(), EvalMode::Fit)
        .expect("materialized");

        let tables = &materialized.image().tables;
        let kinds: Vec<&str> = tables.features.iter().map(|f| f.kind.as_str()).collect();

        assert_eq!(
            kinds,
            [
                "applied-contingent",
                "skipped-unrealizable",
                "skipped-impossible"
            ]
        );
        assert!(tables
            .constraints
            .iter()
            .any(|row| row.language == "realizability" && row.text.contains("nope")));
    }

    #[test]
    fn mediation_conditions_every_feature_but_only_admitted_ones_reach_the_plan() {
        let materialized = MetaFrame::build(
            spec("model:numeric"),
            seed(),
            vec![double(), ghost(), contradicting()],
            Plan::from_dataset(numbers()),
        )
        .expect("MetaFrame")
        .materialize(&PlanEnv::new(), EvalMode::Fit)
        .expect("materialized");

        let frame = materialized.mediation();
        let relations = |relation| {
            frame
                .bindings()
                .iter()
                .filter(|binding| binding.relation == relation)
                .count()
        };

        assert_eq!(relations(DialecticalBindingRelation::Conditions), 3);
        assert_eq!(relations(DialecticalBindingRelation::Projects), 1);
    }

    #[test]
    fn preview_mode_limits_the_source_rows() {
        let materialized = MetaFrame::build(
            spec("model:numeric"),
            None,
            vec![double()],
            Plan::from_dataset(numbers()),
        )
        .expect("MetaFrame")
        .materialize(&PlanEnv::new().with_preview_rows(2), EvalMode::Preview)
        .expect("materialized");

        assert_eq!(materialized.appearance().row_count(), 2);
        assert_eq!(materialized.mode(), EvalMode::Preview);
    }

    /// Stage one: add `double`, try a `ghost`, keep rows with double > 2.
    fn first_stage(keep: &[&str]) -> MetaFrameMaterialization {
        let columns: Vec<_> = keep.iter().map(|name| col(*name)).collect();
        let plan = Plan::from_dataset(numbers())
            .named("stage-one")
            .filter(col("double").gt(lit(2_i64)))
            .select(columns);
        MetaFrame::build(spec("model:numeric"), None, vec![double(), ghost()], plan)
            .expect("MetaFrame")
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .expect("stage one")
    }

    #[test]
    fn then_makes_the_appearance_the_next_source_and_carries_the_lineage() {
        let one = first_stage(&["value", "double"]);
        assert!(one.meta_frame().lineage().is_empty());

        let two = one
            .then(
                spec("model:second"),
                vec![JudgmentInput::contingent(additive(
                    "quad",
                    col("double") * lit(2_i64),
                ))],
                |plan| plan.select([col("value"), col("quad")]),
            )
            .expect("next MetaFrame");
        assert_eq!(two.lineage().len(), 1);

        let two = two
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .expect("stage two");

        // The second Feature read a column the first stage's Feature added.
        assert_eq!(column_names(two.appearance()), ["value", "quad"]);
        let quad = two
            .appearance()
            .table()
            .dataframe()
            .column("quad")
            .unwrap()
            .clone();
        assert_eq!(
            quad.i64().unwrap().no_null_iter().collect::<Vec<_>>(),
            [8, 12]
        );
        // Both stages are on record, oldest first, with their own admissions.
        let models: Vec<&str> = two.history().iter().map(|s| s.model.as_str()).collect();
        assert_eq!(models, ["model:numeric", "model:second"]);
        assert_eq!(two.history()[0].admission.admitted(), ["double"]);
        assert_eq!(two.history()[0].admission.refused()[0].feature, "ghost");
        assert_eq!(two.history()[0].columns, ["value", "double"]);
        assert_eq!(two.history()[0].rows, 2);
        assert_eq!(two.admission().admitted(), ["quad"]);
    }

    #[test]
    fn a_later_stage_cannot_read_what_an_earlier_plan_dropped() {
        let one = first_stage(&["value"]);

        let two = one
            .then(
                spec("model:second"),
                vec![JudgmentInput::contingent(additive(
                    "quad",
                    col("double") * lit(2_i64),
                ))],
                |plan| plan.select([col("value")]),
            )
            .expect("next MetaFrame")
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .expect("stage two");

        let refusal = &two.admission().refused()[0];
        assert_eq!(refusal.feature, "quad");
        assert_eq!(refusal.reason, RefusalReason::Unrealizable);
        assert!(refusal.ground.contains("double"), "{}", refusal.ground);
    }

    #[test]
    fn a_later_stage_cannot_overwrite_an_earlier_column() {
        let one = first_stage(&["value", "double"]);

        let two = one
            .then(
                spec("model:second"),
                vec![JudgmentInput::contingent(additive(
                    "double",
                    col("value") * lit(100_i64),
                ))],
                |plan| plan,
            )
            .expect("next MetaFrame")
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .expect("stage two");

        let refusal = &two.admission().refused()[0];
        assert!(
            refusal.ground.contains("`double` already exists"),
            "{}",
            refusal.ground
        );
        let double = two
            .appearance()
            .table()
            .dataframe()
            .column("double")
            .unwrap()
            .clone();
        assert_eq!(
            double
                .i64()
                .unwrap()
                .no_null_iter()
                .collect::<Vec<_>>(),
            [4, 6]
        );
    }

    #[test]
    fn nonappearance_across_every_stage_is_one_queryable_frame() {
        let one = first_stage(&["value", "double"]);
        let two = one
            .then(
                spec("model:second"),
                vec![JudgmentInput::contingent(additive(
                    "double",
                    col("value") * lit(100_i64),
                ))],
                |plan| plan,
            )
            .expect("next MetaFrame")
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .expect("stage two");

        let frame = two.history_refusals_frame().expect("frame");
        let frame = frame.dataframe();

        assert_eq!(frame.shape(), (2, 5));
        let stages: Vec<i64> = frame
            .dataframe()
            .column("stage")
            .unwrap()
            .i64()
            .unwrap()
            .no_null_iter()
            .collect();
        assert_eq!(stages, [0, 1]);
        let later = frame
            .lazy()
            .into_lazyframe()
            .filter(col("stage").eq(lit(1_i64)))
            .collect()
            .expect("filtered");
        assert_eq!(
            later.column("feature").unwrap().str().unwrap().get(0),
            Some("double")
        );
    }

    /// A boolean Feature that reads `double`, which an earlier Feature added.
    fn big() -> JudgmentInput {
        JudgmentInput::contingent(additive("big", col("double").gt(lit(2_i64))))
    }

    #[test]
    fn a_feature_based_plan_names_every_decision_and_carries_no_expression() {
        let plan = Plan::from_dataset(numbers())
            .select_where("big")
            .project(["value", "double"]);
        assert!(plan.is_feature_based());

        let materialized =
            MetaFrame::build(spec("model:numeric"), None, vec![double(), big()], plan)
                .expect("MetaFrame")
                .materialize(&PlanEnv::new(), EvalMode::Fit)
                .expect("materialized");

        // The selection rests on a Feature, so its ground is on the record.
        assert_eq!(materialized.admission().admitted(), ["double", "big"]);
        assert_eq!(materialized.appearance().row_count(), 2);
        assert_eq!(column_names(materialized.appearance()), ["value", "double"]);
        assert_eq!(
            materialized.lowered().kinds(),
            ["Select", "Filter", "HStack", "HStack", "DataFrameScan"]
        );
    }

    #[test]
    fn selecting_on_a_refused_feature_fails_naming_the_refusal() {
        let flag = JudgmentInput::contingent(additive("flag", col("nope").gt(lit(1_i64))));
        let meta_frame = MetaFrame::build(
            spec("model:numeric"),
            None,
            vec![double(), flag],
            Plan::from_dataset(numbers()).select_where("flag"),
        )
        .expect("MetaFrame");

        let error = meta_frame
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .expect_err("the selection rests on a refused Feature");

        let message = error.to_string();
        assert!(message.contains("Feature `flag` was refused"), "{message}");
        assert!(message.contains("nope"), "{message}");
    }

    fn parsed(text: &str) -> FeatStruct {
        parse_featstruct(text).expect("featstruct")
    }

    #[test]
    fn process_preserves_the_bound_path_and_only_contiguous_history() {
        let first = first_stage(&["value"]);
        let next = first
            .then(spec("model:second"), vec![double()], |plan| plan)
            .unwrap();
        let continued = next.process(&first.base()).unwrap();
        assert_eq!(continued.history().len(), 2);
        assert!(continued.history_is_continuous());
        assert!(continued.lowered().kinds().contains(&"Filter"));

        let other = first.base().filter(col("value").gt(lit(2_i64))).unwrap();
        let independent = next.process(&other).unwrap();
        assert_eq!(independent.history().len(), 1);
        assert_eq!(independent.history()[0].beginning, other.fingerprint());
        assert_eq!(independent.base().row_count(), 1);
        assert_eq!(next.lineage().len(), 1);
    }

    #[test]
    fn fit_revises_the_model_and_prediction_uses_the_new_base() {
        use crate::collections::dataset::core::table::{Rows, Table};
        use crate::collections::dataset::plan::{Modality, PlanSource};

        let training = Table::new("training")
            .text("pos", ["noun"])
            .opt_i64("value", vec![Some(4)])
            .build_base()
            .unwrap();
        let unseen = Table::new("unseen")
            .text("pos", ["noun", "verb", "noun"])
            .opt_i64("value", vec![Some(5), Some(8), Some(9)])
            .build_base()
            .unwrap()
            .filter(col("value").gt(lit(5_i64)))
            .unwrap();

        let model = MetaFrame::build(
            spec("model:words"),
            None,
            vec![JudgmentInput::optional(
                additive("double", col("value") * lit(2_i64)),
                parsed("[pos='noun']"),
            )],
            Plan::from_var("tokens").named("scores").project(["double"]),
        )
        .unwrap()
        .with_schema(tagger())
        .with_seed_force(SeedForce::Focus);

        let fitted = model.fit(&training).unwrap();
        let receipt = fitted.last_fit().unwrap();
        assert_eq!(receipt.beginning, training.fingerprint());
        assert_eq!(receipt.plan.as_deref(), Some("scores"));
        assert_eq!(receipt.admission.admitted(), ["double"]);
        assert_eq!(fitted.essence().seed, Some(parsed("[pos='noun']")));
        assert_eq!(fitted.seed_force(), SeedForce::Focus);
        assert_eq!(fitted.schema(), model.schema());
        assert!(matches!(fitted.plan().source(), PlanSource::Var(v) if v == "tokens"));
        assert_eq!(
            fitted.judgment("double").unwrap().modality,
            Modality::Necessary
        );
        assert_eq!(
            model.judgment("double").unwrap().modality,
            Modality::Contingent
        );
        assert!(model.last_fit().is_none());
        assert!(model.essence().seed.is_none());

        // Only the fitted Model enforces the mark. Neither prediction learns.
        assert_eq!(model.predict(&unseen).unwrap().row_count(), 2);
        let predicted = fitted.predict(&unseen).unwrap();
        assert_eq!(predicted.column_names(), ["double"]);
        assert_eq!(
            Rows::of_base("words", "scores", &predicted)
                .opt_i64("double")
                .unwrap(),
            [Some(18)]
        );
        assert_eq!(
            predicted.path().collect().unwrap().fingerprint(),
            predicted.fingerprint()
        );
        assert_eq!(unseen.row_count(), 2);
        assert_eq!(fitted.last_fit().unwrap().beginning, training.fingerprint());
        let inspection = fitted.process(&unseen).unwrap();
        assert_eq!(inspection.base().fingerprint(), predicted.fingerprint());
        assert_eq!(inspection.history().len(), 1);
        assert_eq!(inspection.history()[0].beginning, unseen.fingerprint());
    }

    #[test]
    fn fit_records_refusals_and_never_promotes_row_judgments() {
        use crate::collections::dataset::core::table::Table;

        let base = Table::new("values")
            .opt_i64("value", vec![Some(7)])
            .build_base()
            .unwrap();
        let model = MetaFrame::build(
            spec("model:observations"),
            None,
            vec![
                JudgmentInput::required(
                    additive("absent", col("missing") + lit(1_i64)),
                    parsed("[pos='verb']"),
                ),
                JudgmentInput::optional(
                    additive("positive", col("value").gt(lit(0_i64))),
                    parsed("[number='sg']"),
                )
                .of_each_row(),
            ],
            Plan::from_var("observations"),
        )
        .unwrap();
        let fitted = model.fit(&base).unwrap();
        let admission = &fitted.last_fit().unwrap().admission;
        assert!(admission.is_admitted("positive"));
        assert_eq!(admission.refused()[0].feature, "absent");
        assert_eq!(admission.refused()[0].reason, RefusalReason::Unrealizable);
        assert!(fitted.essence().seed.is_none());
        assert_eq!(fitted.feature_anchors(), model.feature_anchors());
    }

    #[test]
    fn both_directions_refuse_an_unavailable_projection_without_falling_back_to_the_old_base() {
        use crate::collections::dataset::core::table::Table;

        let other = Table::new("other")
            .text("word", ["concept"])
            .build_base()
            .unwrap();
        let model = MetaFrame::build(
            spec("model:required"),
            None,
            vec![double()],
            Plan::from_dataset(numbers()).project(["double"]),
        )
        .unwrap();
        for error in [
            model.fit(&other).unwrap_err(),
            model.predict(&other).unwrap_err(),
        ] {
            assert!(matches!(error, MetaFrameError::Unresolved { .. }));
            assert!(error.to_string().contains("Feature `double` was refused"));
        }
        assert!(model.materialize(&PlanEnv::new(), EvalMode::Fit).is_ok());
    }

    #[test]
    fn the_next_stage_begins_from_the_essence_the_last_one_evidenced() {
        let plural = || {
            JudgmentInput::required(
                additive("plural", col("value") + lit(1_i64)),
                parsed("[num='pl']"),
            )
        };
        let one = MetaFrame::build(
            spec("model:numeric"),
            seed(),
            vec![JudgmentInput::required(
                additive("double", col("value") * lit(2_i64)),
                parsed("[num='sg']"),
            )],
            Plan::from_dataset(numbers()),
        )
        .expect("MetaFrame")
        .materialize(&PlanEnv::new(), EvalMode::Fit)
        .expect("stage one");

        // The doing executed `double`, so its mark joined the seed.
        let persistent = one.persistent_model();
        assert_eq!(persistent.essence, Some(parsed("[kind='noun', num='sg']")));
        assert_eq!(persistent.spec.id.0, "model:numeric");

        // The Return: stage two's Model begins from it, so `num='pl'` contradicts.
        let two = one
            .then(spec("model:second"), vec![plural()], |plan| plan)
            .expect("next MetaFrame")
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .expect("stage two");
        let refusal = &two.admission().refused()[0];
        assert_eq!(refusal.feature, "plural");
        assert_eq!(refusal.reason, RefusalReason::ContradictsEssence);
        assert_eq!(two.history()[0].essence, persistent.essence);

        // Without the Return the same mark is fine.
        let free = one
            .then_from(spec("model:second"), None, vec![plural()], |plan| plan)
            .expect("next MetaFrame")
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .expect("stage two, unseeded");
        assert_eq!(free.admission().admitted(), ["plural"]);
    }

    #[test]
    fn only_what_the_doing_evidenced_returns() {
        let ghost = JudgmentInput::required(
            additive("ghost", col("nope") * lit(2_i64)),
            parsed("[pos='verb']"),
        );
        let one = MetaFrame::build(
            spec("model:numeric"),
            None,
            vec![double(), ghost],
            Plan::from_dataset(numbers()),
        )
        .expect("MetaFrame")
        .materialize(&PlanEnv::new(), EvalMode::Fit)
        .expect("stage one");

        // Box 1 believed the mark, but the Feature could not be executed, so
        // nothing evidenced it: the function makes the own-character evident.
        assert_eq!(
            one.meta_frame().essence().accumulated,
            Some(parsed("[pos='verb']"))
        );
        assert_eq!(one.persistent_model().essence, None);

        // A later stage is therefore free to say the opposite.
        let noun = JudgmentInput::required(
            additive("noun_flag", col("value") + lit(1_i64)),
            parsed("[pos='noun']"),
        );
        let two = one
            .then(spec("model:second"), vec![noun], |plan| plan)
            .expect("next MetaFrame")
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .expect("stage two");
        assert_eq!(two.admission().admitted(), ["noun_flag"]);
    }

    /// What a tagger faculty can disclose.
    fn tagger() -> MeaningSchema {
        MeaningSchema::new()
            .atoms("pos", ["noun", "verb"])
            .node("agr", MeaningSchema::new().atoms("num", ["sg", "pl"]))
    }

    fn tagging(name: &str, offset: i64, mark: &str) -> JudgmentInput {
        JudgmentInput::optional(additive(name, col("value") + lit(offset)), parsed(mark))
    }

    #[test]
    fn a_model_with_a_schema_refuses_an_inappropriate_mark_as_its_own_reason() {
        let both = JudgmentInput::required(
            additive("both", col("value") + lit(3_i64)),
            parsed("[pos='purple']"),
        );
        let one = MetaFrame::build(
            spec("model:tagger"),
            Some(parsed("[pos='noun']")),
            vec![
                tagging("fits", 1, "[agr=[num='sg']]"),
                tagging("nonsense", 2, "[tense='past']"),
                both,
            ],
            Plan::from_dataset(numbers()),
        )
        .expect("MetaFrame")
        .with_schema(tagger())
        .materialize(&PlanEnv::new(), EvalMode::Fit)
        .expect("stage one");

        // Unification accepts `tense` as new information; only the Form stops it.
        let refused: Vec<(&str, RefusalReason)> = one
            .admission()
            .refused()
            .iter()
            .map(|r| (r.feature.as_str(), r.reason))
            .collect();
        assert_eq!(
            refused,
            [
                ("nonsense", RefusalReason::Inappropriate),
                // Inappropriate and contradictory: the Form is checked before the Essence.
                ("both", RefusalReason::Inappropriate)
            ]
        );
        assert_eq!(one.admission().admitted(), ["fits"]);
        let ground = |feature: &str| {
            one.admission()
                .refused()
                .iter()
                .find(|r| r.feature == feature)
                .map(|r| r.ground.clone())
                .unwrap()
        };
        assert!(ground("nonsense").contains("`tense` is not licensed"));
        assert!(ground("both").contains("`pos` cannot hold `purple`"));

        // Only what the doing evidenced returns: the refused marks do not persist.
        let persistent = one.persistent_model();
        assert_eq!(
            persistent.essence,
            Some(parsed("[pos='noun', agr=[num='sg']]"))
        );
        assert_eq!(persistent.schema, Some(tagger()));

        // The image records them under their own kind and constraint language.
        let tables = &one.image().tables;
        let kinds: Vec<&str> = tables.features.iter().map(|f| f.kind.as_str()).collect();
        assert_eq!(
            kinds,
            [
                "applied-contingent",
                "skipped-inappropriate",
                "skipped-inappropriate"
            ]
        );
        let rows = tables
            .constraints
            .iter()
            .filter(|row| row.language == "appropriateness")
            .count();
        assert_eq!(rows, 2);
    }

    /// A tagger whose Form has a type hierarchy: `pos` is any word sort.
    fn hierarchical_tagger() -> MeaningSchema {
        use crate::collections::dataset::core::taxonomy::Taxonomy;
        MeaningSchema::new()
            .with_taxonomy(
                Taxonomy::from_edges(
                    [
                        ("N", "word"),
                        ("V", "word"),
                        ("NN", "N"),
                        ("NNS", "N"),
                        ("NNP", "N"),
                        ("NNPS", "NNP"),
                        ("NNPS", "NNS"),
                        ("VB", "V"),
                    ]
                    .map(|(a, b)| (a.to_string(), b.to_string())),
                )
                .expect("taxonomy"),
            )
            .sort("pos", "word")
    }

    #[test]
    fn marks_at_different_levels_of_the_hierarchy_refine_the_essence_and_the_return_carries_it() {
        let one = MetaFrame::build(
            spec("model:tagger"),
            Some(parsed("[pos='N']")),
            vec![
                tagging("proper", 1, "[pos='NNP']"),
                tagging("verb", 2, "[pos='V']"),
                tagging("odd", 3, "[pos='purple']"),
            ],
            Plan::from_dataset(numbers()),
        )
        .expect("MetaFrame")
        .with_schema(hierarchical_tagger())
        .materialize(&PlanEnv::new(), EvalMode::Fit)
        .expect("stage one");

        // NNP is below N: it refines. V clashes with N: the Essence refuses it. `purple` is
        // no sort at all: the Form refuses it, and first.
        assert_eq!(one.admission().admitted(), ["proper"]);
        let refused: Vec<(&str, RefusalReason)> = one
            .admission()
            .refused()
            .iter()
            .map(|r| (r.feature.as_str(), r.reason))
            .collect();
        assert_eq!(
            refused,
            [
                ("verb", RefusalReason::ContradictsEssence),
                ("odd", RefusalReason::Inappropriate)
            ]
        );
        // What persists is what the doing evidenced, at the most specific level it reached.
        assert_eq!(one.persistent_model().essence, Some(parsed("[pos='NNP']")));

        // The Return: the next stage begins from NNP, and a mark one level across (NNS)
        // meets it at NNPS.
        let two = one
            .then(
                spec("model:second"),
                vec![tagging("plural", 4, "[pos='NNS']")],
                |plan| plan,
            )
            .expect("next MetaFrame")
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .expect("stage two");
        assert_eq!(two.admission().admitted(), ["plural"]);
        assert_eq!(two.persistent_model().essence, Some(parsed("[pos='NNPS']")));
        assert!(two.persistent_model().schema.is_some());
    }

    #[test]
    fn explicit_feature_structures_are_judged_under_the_form() {
        let form = hierarchical_tagger();
        let marked = |name: &str, offset: i64, featstruct: &str| {
            JudgmentInput::optional(
                additive(name, col("value") + lit(offset)),
                parsed(featstruct),
            )
        };

        let one = MetaFrame::build(
            spec("model:tagger"),
            Some(parsed("[pos='N']")),
            vec![
                marked("proper", 1, "[pos='NNP']"),
                marked("verb", 2, "[pos='V']"),
            ],
            Plan::from_dataset(numbers()),
        )
        .expect("MetaFrame")
        .with_schema(form.clone())
        .materialize(&PlanEnv::new(), EvalMode::Fit)
        .expect("stage one");

        // `pos:NNP` said [pos='NNP'], which refines N; `pos:V` said [pos='V'], which clashes.
        assert_eq!(one.admission().admitted(), ["proper"]);
        assert_eq!(one.admission().refused()[0].feature, "verb");
        assert_eq!(
            one.admission().refused()[0].reason,
            RefusalReason::ContradictsEssence
        );
        assert_eq!(one.persistent_model().essence, Some(parsed("[pos='NNP']")));
    }

    fn values(stage: &MetaFrameMaterialization, column: &str) -> Vec<i64> {
        stage
            .appearance()
            .table()
            .get_column(column)
            .expect("column")
            .i64()
            .expect("i64")
            .iter()
            .flatten()
            .collect()
    }

    #[test]
    fn features_run_providers_first_whatever_order_they_were_written_in() {
        // `quad` reads `double`, which is written after it.
        let stage = MetaFrame::build(
            spec("model:chain"),
            None,
            vec![
                JudgmentInput::contingent(additive("quad", col("double") * lit(2_i64))),
                JudgmentInput::contingent(additive("double", col("value") * lit(2_i64))),
            ],
            Plan::from_dataset(numbers()),
        )
        .expect("MetaFrame")
        .materialize(&PlanEnv::new(), EvalMode::Fit)
        .expect("stage");

        // Both admitted; each receipt is in the order written, the columns in the order run.
        assert_eq!(stage.admission().admitted(), ["quad", "double"]);
        assert_eq!(values(&stage, "double"), [2, 4, 6]);
        assert_eq!(values(&stage, "quad"), [4, 8, 12]);
        assert_eq!(
            stage.appearance().table().column_names(),
            ["value", "double", "quad"]
        );
        assert_eq!(stage.meta_frame().dependencies().order(), [1, 0]);
    }

    #[test]
    fn a_ring_of_features_is_refused_when_the_metaframe_is_built() {
        let error = MetaFrame::build(
            spec("model:ring"),
            None,
            vec![
                JudgmentInput::contingent(additive("a", col("b") + lit(1_i64))),
                JudgmentInput::contingent(additive("b", col("a") + lit(1_i64))),
            ],
            Plan::from_dataset(numbers()),
        )
        .expect_err("a and b read each other");

        match error {
            MetaFrameError::CyclicFeatures(cycle) => {
                assert_eq!(cycle.path.first(), cycle.path.last());
                assert!(cycle.path.contains(&"a".to_string()));
            }
            other => panic!("expected CyclicFeatures, got {other}"),
        }
    }

    #[test]
    fn a_refused_feature_takes_its_dependents_with_it_and_says_why() {
        let seed = parsed("[pos='noun']");
        let stage = MetaFrame::build(
            spec("model:chain"),
            Some(seed),
            vec![
                // `base` contradicts the essence; `mid` reads it; `top` reads `mid`.
                JudgmentInput::required(
                    additive("base", col("value") + lit(1_i64)),
                    parsed("[pos='verb']"),
                ),
                JudgmentInput::contingent(additive("mid", col("base") + lit(1_i64))),
                JudgmentInput::contingent(additive("top", col("mid") + lit(1_i64))),
                JudgmentInput::contingent(additive("free", col("value") + lit(9_i64))),
            ],
            Plan::from_dataset(numbers()),
        )
        .expect("MetaFrame")
        .materialize(&PlanEnv::new(), EvalMode::Fit)
        .expect("stage");

        let refused: Vec<(&str, RefusalReason)> = stage
            .admission()
            .refused()
            .iter()
            .map(|r| (r.feature.as_str(), r.reason))
            .collect();
        assert_eq!(
            refused,
            [
                ("base", RefusalReason::ContradictsEssence),
                ("mid", RefusalReason::DependsOnRefused),
                ("top", RefusalReason::DependsOnRefused),
            ]
        );
        assert_eq!(stage.admission().admitted(), ["free"]);
        // The ground names the Feature and why it was not admitted, step by step.
        let ground = |feature: &str| {
            stage
                .admission()
                .refused()
                .iter()
                .find(|r| r.feature == feature)
                .unwrap()
                .ground
                .clone()
        };
        assert!(
            ground("mid").contains("depends on `base`"),
            "{}",
            ground("mid")
        );
        assert!(ground("mid").contains("skipped-impossible"));
        assert!(
            ground("top").contains("depends on `mid`"),
            "{}",
            ground("top")
        );
        assert!(ground("top").contains("skipped-dependency"));
        // The record and the image carry it under its own kind and language.
        let tables = &stage.image().tables;
        let kinds: Vec<&str> = tables.features.iter().map(|f| f.kind.as_str()).collect();
        assert_eq!(
            kinds,
            [
                "skipped-impossible",
                "skipped-dependency",
                "skipped-dependency",
                "applied-contingent"
            ]
        );
        assert_eq!(
            tables
                .constraints
                .iter()
                .filter(|row| row.language == "dependency")
                .count(),
            2
        );
        // The refusals are queryable, and none of it persists as essence.
        assert_eq!(stage.admission().refusals_frame().unwrap().dataframe().shape(), (3, 3));
        assert_eq!(
            stage.persistent_model().essence,
            Some(parsed("[pos='noun']"))
        );
        // Impact, known before running: refusing `base` costs these.
        assert_eq!(
            stage.meta_frame().dependencies().downstream("base"),
            std::collections::BTreeSet::from(["mid".to_string(), "top".to_string()])
        );
    }

    #[test]
    fn duplicate_provider_names_are_refused_before_execution() {
        let result = MetaFrame::build(
            spec("model:two-providers"),
            None,
            vec![
                JudgmentInput::contingent(additive("speed", col("value") * lit(2_i64))),
                JudgmentInput::contingent(additive("speed", col("value") * lit(3_i64))),
                JudgmentInput::contingent(additive("report", col("speed") + lit(1_i64))),
            ],
            Plan::from_dataset(numbers()),
        );
        assert!(matches!(result, Err(MetaFrameError::DuplicateFeatureName { name }) if name == "speed"));
    }

    /// A provider adds `pos`; a reader reads it. The Form licenses `pos` as any word sort.
    fn tagged(
        provider_mark: Option<&str>,
        reader_mark: Option<&str>,
        provides: &str,
    ) -> MetaFrameMaterialization {
        let provider = additive("pos", lit(provides.to_string()));
        let reader = additive("is_name", col("pos").eq(lit("NNP")));
        let mark = |feature, text: Option<&str>| match text {
            Some(text) => JudgmentInput::optional(feature, parsed(text)),
            None => JudgmentInput::contingent(feature),
        };
        MetaFrame::build(
            spec("model:typed"),
            None,
            vec![mark(reader, reader_mark), mark(provider, provider_mark)],
            Plan::from_dataset(numbers()),
        )
        .expect("MetaFrame")
        .with_schema(hierarchical_tagger())
        .materialize(&PlanEnv::new(), EvalMode::Fit)
        .expect("stage")
    }

    #[test]
    fn a_dependency_is_well_typed_when_the_provider_promises_a_sort_at_or_below_the_readers() {
        // The reader requires NNP; the provider promises NNPS, which is below it.
        let stage = tagged(Some("[pos='NNPS']"), Some("[pos='NNP']"), "NNPS");

        assert_eq!(stage.admission().admitted(), ["is_name", "pos"]);
        let typed = stage.meta_frame().typed_dependencies();
        assert_eq!(typed.len(), 1);
        assert_eq!(
            typed[0].typing,
            EdgeTyping::WellTyped {
                column: "pos".into()
            }
        );
        assert!(stage.broken_promises().is_empty());
    }

    #[test]
    fn a_reader_that_requires_more_than_its_provider_promises_is_refused() {
        // The reader requires NNP; the provider only promises N.
        let stage = tagged(Some("[pos='N']"), Some("[pos='NNP']"), "NNP");

        // The provider is fine; the edge is not. The reader is refused for the type of what
        // it reads, not because the provider failed.
        assert_eq!(stage.admission().admitted(), ["pos"]);
        let refusal = &stage.admission().refused()[0];
        assert_eq!(refusal.feature, "is_name");
        assert_eq!(refusal.reason, RefusalReason::IllTypedDependency);
        assert_eq!(
            refusal.ground,
            "reads `pos` as `NNP`, but `pos` provides only `N`"
        );
        assert_eq!(
            stage.meta_frame().typed_dependencies()[0].typing,
            EdgeTyping::IllTyped {
                column: "pos".into(),
                requires: "NNP".into(),
                provides: "N".into()
            }
        );
        // The image records it under its own kind and language, and the refusals as a table.
        let kinds: Vec<&str> = stage
            .image()
            .tables
            .features
            .iter()
            .map(|f| f.kind.as_str())
            .collect();
        // (the provider's mark N is entailed by the reader's NNP, which was written first: Necessary)
        assert_eq!(kinds, ["skipped-ill-typed", "applied-required"]);
        assert!(stage
            .image()
            .tables
            .constraints
            .iter()
            .any(|row| row.language == "dependency-type"));
        assert_eq!(stage.admission().refusals_frame().unwrap().dataframe().shape(), (1, 3));
    }

    #[test]
    fn a_dependency_with_a_silent_mark_is_untyped_and_allowed() {
        for (provider, reader) in [(None, Some("[pos='NNP']")), (Some("[pos='N']"), None)] {
            let stage = tagged(provider, reader, "NNP");

            assert_eq!(stage.admission().admitted(), ["is_name", "pos"]);
            assert_eq!(
                stage.meta_frame().typed_dependencies()[0].typing,
                EdgeTyping::Untyped
            );
        }
    }

    #[test]
    fn the_data_is_held_to_the_providers_promise() {
        // The provider promises N and its column is NNP (below N): kept.
        assert!(tagged(Some("[pos='N']"), None, "NNP")
            .broken_promises()
            .is_empty());

        // A reader that requires only `word` (written first, so both marks stay Contingent)
        // leaves the data as it is: VB is still a broken promise.
        assert_eq!(
            tagged(Some("[pos='N']"), Some("[pos='word']"), "VB")
                .broken_promises()
                .len(),
            1
        );
        // A mark the essence makes Necessary is enforced as a filter instead: the VB row
        // is dropped, so nothing in the data breaks the promise.
        let enforced = tagged(Some("[pos='N']"), Some("[pos='N']"), "VB");
        assert!(enforced.broken_promises().is_empty());
        assert_eq!(enforced.appearance().row_count(), 0);

        // It promises N and its column says VB: admitted statically, broken in the data.
        let stage = tagged(Some("[pos='N']"), None, "VB");
        assert_eq!(stage.admission().admitted(), ["is_name", "pos"]);
        assert_eq!(
            stage.broken_promises(),
            [BrokenPromise {
                feature: "pos".into(),
                column: "pos".into(),
                promised: "N".into(),
                offending: std::collections::BTreeSet::from(["VB".to_string()])
            }]
        );
    }

    #[test]
    fn a_proposed_form_is_a_dry_run_that_says_what_it_would_do_to_the_features_here() {
        use crate::collections::dataset::core::taxonomy::Taxonomy;
        let meta_frame = MetaFrame::build(
            spec("model:tagger"),
            None,
            vec![
                tagging("proper", 1, "[pos='NNP']"),
                tagging("verb", 2, "[pos='VB']"),
            ],
            Plan::from_dataset(numbers()),
        )
        .expect("MetaFrame")
        .with_schema(hierarchical_tagger());

        // The same Form with a new sort added: conservative, and nothing is disturbed.
        let tags = || {
            Taxonomy::from_edges(
                meta_frame
                    .schema()
                    .unwrap()
                    .taxonomy()
                    .unwrap()
                    .dag()
                    .edges(),
            )
            .unwrap()
        };
        let (with_jj, _) = tags()
            .extended_with([("JJ".to_string(), "word".to_string())])
            .unwrap();
        let conservative = meta_frame
            .propose_form(
                &MeaningSchema::new()
                    .with_taxonomy(with_jj)
                    .sort("pos", "word"),
            )
            .unwrap();
        assert_eq!(conservative.compatibility(), Compatibility::Conservative);
        assert!(conservative.newly_inappropriate.is_empty());

        // A Form that licenses only nouns would make `verb` inappropriate: breaking, and it says which.
        let nouns_only = MeaningSchema::new().with_taxonomy(tags()).sort("pos", "N");
        let breaking = meta_frame.propose_form(&nouns_only).unwrap();
        assert_eq!(breaking.newly_inappropriate, ["verb"]);
        assert_eq!(breaking.compatibility(), Compatibility::Breaking);

        // Nothing was changed by asking.
        assert_eq!(meta_frame.schema(), Some(&hierarchical_tagger()));
    }

    #[test]
    fn the_schema_persists_to_later_stages_and_can_be_replaced() {
        let one = MetaFrame::build(
            spec("model:tagger"),
            None,
            vec![double()],
            Plan::from_dataset(numbers()),
        )
        .expect("MetaFrame")
        .with_schema(tagger())
        .materialize(&PlanEnv::new(), EvalMode::Fit)
        .expect("stage one");

        // The Model persists with its Form: stage two inherits the schema.
        let inherited = one
            .then(
                spec("model:second"),
                vec![tagging("nonsense", 2, "[tense='past']")],
                |plan| plan,
            )
            .expect("next MetaFrame")
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .expect("stage two");
        assert_eq!(
            inherited.admission().refused()[0].reason,
            RefusalReason::Inappropriate
        );

        // A different Form for the next stage is a deliberate act.
        let widened = one
            .then(
                spec("model:second"),
                vec![tagging("nonsense", 2, "[tense='past']")],
                |plan| plan,
            )
            .expect("next MetaFrame")
            .with_schema(tagger().atoms("tense", ["past", "present"]))
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .expect("stage two, widened");
        assert_eq!(widened.admission().admitted(), ["nonsense"]);
    }

    #[test]
    fn the_valuation_is_the_meanings_the_appearance_realizes() {
        let dataset = Dataset::new(
            tbl_def!((value: i64 => [1, 2, 3]), (pos: ["noun", "verb", "purple"])).expect("table"),
        );
        let build = |schema: Option<MeaningSchema>| {
            let meta_frame = MetaFrame::build(
                spec("model:tagger"),
                None,
                vec![double()],
                Plan::from_dataset(dataset.clone()),
            )
            .expect("MetaFrame");
            let meta_frame = match schema {
                Some(schema) => meta_frame.with_schema(schema),
                None => meta_frame,
            };
            meta_frame
                .materialize(&PlanEnv::new(), EvalMode::Fit)
                .expect("materialized")
        };

        let with_schema = build(Some(tagger()));
        let realized = with_schema.valuation().expect("a valuation");
        assert_eq!(
            realized.values("pos"),
            Some(&std::collections::BTreeSet::from(
                ["noun", "verb", "purple"].map(String::from)
            ))
        );
        // The data realizes a meaning the Form does not license.
        assert_eq!(
            with_schema.valuation_violations(),
            [Inappropriate::OutsideMeaning {
                path: "pos".into(),
                value: "purple".into()
            }]
        );

        // Without a schema there is nothing to be a valuation of.
        let bare = build(None);
        assert!(bare.valuation().is_none());
        assert!(bare.valuation_violations().is_empty());
    }

    #[test]
    fn a_mark_whose_agreement_fails_is_refused_by_the_form() {
        let agr = || MeaningSchema::new().atoms("num", ["sg", "pl"]);
        let schema = MeaningSchema::new()
            .node("subj", MeaningSchema::new().node("agr", agr()))
            .node("agr", agr())
            .agree("subj.agr", "agr");
        let disagreeing = tagging("disagrees", 1, "[subj=[agr=[num='sg']], agr=[num='pl']]");
        let agreeing = tagging("agrees", 2, "[subj=[agr=[num='sg']], agr=[num='sg']]");

        let one = MetaFrame::build(
            spec("model:tagger"),
            None,
            vec![disagreeing, agreeing],
            Plan::from_dataset(numbers()),
        )
        .expect("MetaFrame")
        .with_schema(schema)
        .materialize(&PlanEnv::new(), EvalMode::Fit)
        .expect("stage one");

        assert_eq!(one.admission().admitted(), ["agrees"]);
        let refusal = &one.admission().refused()[0];
        assert_eq!(refusal.reason, RefusalReason::Inappropriate);
        assert!(
            refusal.ground.contains("`subj.agr` and `agr` must agree"),
            "{}",
            refusal.ground
        );
    }

    /// DIAGNOSTIC (2026-11-13): records what the code does for marks of the **Model** (`Subject::Model`, the default).
    /// The Model's essence is one running accumulation, and Model marks are unified into it in the order listed.
    /// So two sibling marks of one attribute (`[kind='mammal']`, `[kind='fish']`) conflict, and which one is
    /// refused depends on which is listed first; each, alone, is admitted. That is right for assertions about the
    /// Model. A judgment of each row (`.of_each_row()`, `Subject::Row`) does not take part in the accumulation:
    /// see `plan::judgment::tests::sibling_judgments_are_admitted_in_either_order...`.
    #[test]
    fn diagnostic_sibling_judgments_of_one_attribute_conflict_by_listing_order() {
        use crate::collections::dataset::model::builder::FormBuilder;
        use crate::collections::dataset::plan::prep::Modality;

        let mut builder = FormBuilder::new();
        builder.root_sort("thing").unwrap();
        for (sort, under) in [
            ("animal", "thing"),
            ("mammal", "animal"),
            ("fish", "animal"),
        ] {
            builder.sort_under(sort, under).unwrap();
        }
        builder.license_sort("kind", "thing").unwrap();
        let form = builder.build().unwrap();

        let modalities = |order: &[(&str, &str)]| -> Vec<(String, Modality)> {
            let marks = order
                .iter()
                .map(|(name, sort)| {
                    JudgmentInput::optional(
                        additive(name, col("value").gt(lit(0_i64))),
                        parse_featstruct(&format!("[kind='{sort}']")).expect("featstruct"),
                    )
                })
                .collect();
            let meta = MetaFrame::build(
                spec("model:animals"),
                Some(parse_featstruct("[kind='animal']").expect("featstruct")),
                marks,
                Plan::from_dataset(numbers()),
            )
            .expect("meta frame")
            .with_schema(form.clone());
            meta.essence()
                .features
                .iter()
                .map(|marked| {
                    (
                        marked.feature.name().unwrap_or("").to_string(),
                        marked.modality,
                    )
                })
                .collect()
        };

        let mammal_first = modalities(&[("is_mammal", "mammal"), ("is_fish", "fish")]);
        assert_ne!(mammal_first[0].1, Modality::Impossible);
        assert_eq!(
            mammal_first[1],
            ("is_fish".to_string(), Modality::Impossible)
        );

        let fish_first = modalities(&[("is_fish", "fish"), ("is_mammal", "mammal")]);
        assert_ne!(fish_first[0].1, Modality::Impossible);
        assert_eq!(
            fish_first[1],
            ("is_mammal".to_string(), Modality::Impossible)
        );

        for alone in [("is_mammal", "mammal"), ("is_fish", "fish")] {
            assert_ne!(
                modalities(&[alone])[0].1,
                Modality::Impossible,
                "{alone:?} alone is admitted"
            );
        }
    }
}
