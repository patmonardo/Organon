//! MetaFrame: `<Model, Feature, Plan>`, the Ideal DataFrame.
//!
//! A MetaFrame rationalizes the Polars DataFrame. Its Model is a prepared
//! [`ModelEssence`] (the Model and its marked Features, resolved by unification),
//! its Features are additive columns, and its Plan is a relational composition
//! over the frame the Features expand. It is deferred: nothing runs until
//! [`MetaFrame::materialize`].
//!
//! Materialization admits and records. Each Feature is admitted against the
//! frame as Polars resolves it, the Plan is lowered on top of the admitted
//! Features, and the result is an expanded MetaFrame: the appearance, the
//! [`Admission`] that says what was and was not admitted and why, the Box 3
//! image, and the lowered Polars plan. Nonappearance is kept with its reasons,
//! queryable as a DataFrame, and is never dropped silently.
//!
//! A Plan is closed over MetaFrames: [`MetaFrameMaterialization::then`] takes the
//! expanded result as the source of the next MetaFrame, so
//! `Plan(MetaFrame) -> MetaFrame'`. Each stage's record is carried forward in
//! [`MetaFrameMaterialization::history`]. Stage boundaries are deliberately
//! eager: an admitted appearance is a persistent Frame, a realized determination,
//! and the next stage reads it as such rather than as a deferred plan.

use crate::collections::dataframe::pl::{Column, DataFrame, DataType, Expr, PolarsResult, Scalar};

use crate::collections::dataframe::{col, lit, when, GDSDataFrame, GDSFrameError, GDSPlan};
use crate::collections::dataset::feature::featstruct::{format_featstruct, FeatStruct};
use crate::collections::dataset::feature::mediator::{
    FeatureMediatingBinding, MediatorId, RationalMediatingFrame,
};
use crate::collections::dataset::lab::compile::OntologyDataFrameImage;
use crate::collections::dataset::core::taxonomy::{Compatibility, TaxonomyError};
use crate::collections::dataset::model::appropriateness::{
    unify_under, EdgeTyping, Inappropriate, MeaningSchema, RealizedMeanings, SchemaDiff,
};
use crate::collections::dataset::model::dependency::{
    DependencyCycle, FeatureDependencies, TypedLink,
};
use crate::collections::dataset::model::exec::{execute_essence_in, Execution, ExecutionAction};
use crate::collections::dataset::model::image::{realize_image, ImageOptions};
use crate::collections::dataset::model::prep::{
    prepare_model, prepare_model_forced, FeatureMark, ModelEssence, PreparationError, SeedForce, Subject,
};
use crate::collections::dataset::model::ModelSpec;

use crate::collections::dataset::model::seed::{check_seed, one_test, Evidence, SeedCheck, SeedReadError};
use crate::collections::dataset::BaseFrame;
use crate::collections::dataset::Dataset;

use crate::collections::dataframe::GDSIrPlan;

use crate::collections::dataset::plan::{EvalMode, Plan, PlanEnv, PlanError, Step};

#[derive(Debug, thiserror::Error)]
pub enum MetaFrameError {
    #[error("MetaFrame requires a Model anchor")]
    MissingModel,

    #[error("MetaFrame requires at least one Feature")]
    MissingFeature,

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

/// The Concept as one deferred value: a prepared Model with its Features, and
/// the Plan composed over the frame they expand.
#[derive(Debug, Clone)]
pub struct MetaFrame {
    essence: ModelEssence,
    plan: Plan,
    lineage: Vec<StageRecord>,
    schema: Option<MeaningSchema>,
    dependencies: FeatureDependencies,
}

impl MetaFrame {
    /// Build a MetaFrame from a Model spec, its seed essence, the marked
    /// Features, and a Plan.
    ///
    /// Preparation unifies each Feature's mark against the essence. A Feature
    /// whose mark contradicts it is admitted to the MetaFrame as `Impossible`
    /// and recorded, not refused here.
    pub fn build(
        spec: ModelSpec,
        seed: Option<FeatStruct>,
        marks: Vec<FeatureMark>,
        plan: Plan,
    ) -> Result<Self, MetaFrameError> {
        let essence = prepare_model(spec, seed, marks).map_err(MetaFrameError::Preparation)?;
        Self::from_essence(essence, plan)
    }

    /// Admit an already-prepared essence and a Plan as a MetaFrame. The Model
    /// and at least one Feature must be explicit; the Plan is stamped with them.
    pub fn from_essence(essence: ModelEssence, plan: Plan) -> Result<Self, MetaFrameError> {
        if essence.spec.id.0.is_empty() {
            return Err(MetaFrameError::MissingModel);
        }
        if essence.features.is_empty() {
            return Err(MetaFrameError::MissingFeature);
        }
        // The Features' own order: who reads a column whom adds. A ring has no order.
        let dependencies =
            FeatureDependencies::of(&essence.features).map_err(MetaFrameError::CyclicFeatures)?;
        let plan = plan
            .with_model_anchor(essence.spec.id.0.clone())
            .with_feature_anchors(feature_labels(&essence));
        Ok(Self {
            essence,
            plan,
            lineage: Vec::new(),
            schema: None,
            dependencies,
        })
    }

    /// This MetaFrame as the next stage of a chain: it carries every stage before it.
    pub(crate) fn continuing(mut self, lineage: Vec<StageRecord>) -> Self {
        self.lineage = lineage;
        self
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
        match &self.schema {
            Some(schema) => self.dependencies.typed(&self.essence.features, schema),
            None => self
                .dependencies
                .links()
                .iter()
                .map(|link| TypedLink {
                    link: link.clone(),
                    typing: EdgeTyping::Untyped,
                })
                .collect(),
        }
    }

    pub fn essence(&self) -> &ModelEssence {
        &self.essence
    }

    /// Give the Model its meaning schema: the Form, which meanings its faculty can
    /// disclose and where. A Feature whose mark is not appropriate to it is refused
    /// as [`RefusalReason::Inappropriate`], and the schema persists to later stages.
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
        let marks = self
            .essence
            .features
            .iter()
            .map(|marked| FeatureMark {
                feature: marked.feature.clone(),
                mark: marked.mark.clone(),
                requirement: marked.requirement,
                subject: marked.subject,
                provenance: marked.provenance.clone(),
            })
            .collect();
        if let Ok(prepared) = prepare_model_forced(
            self.essence.spec.clone(),
            self.essence.seed.clone(),
            force,
            marks,
            self.essence.model_provenance.clone(),
            schema,
        ) {
            self.essence = prepared;
        }
    }

    pub fn schema(&self) -> Option<&MeaningSchema> {
        self.schema.as_ref()
    }

    /// A dry run: what giving this MetaFrame the Form `newer` would change. The Form's own
    /// [`SchemaDiff`] against the one it has (none yet: nothing changes about nothing), and
    /// what it would do to the Features already here: which marks stop being appropriate and
    /// which start. Nothing is changed. This is the Model asking what a new Mark would do to
    /// it, before it accepts it (`with_schema` is the accepting).
    pub fn propose_form(&self, newer: &MeaningSchema) -> Result<FormProposal, TaxonomyError> {
        let diff = match &self.schema {
            Some(current) => newer.diff(current)?,
            None => SchemaDiff {
                changes: Vec::new(),
                taxonomy: None,
            },
        };
        let (mut newly_inappropriate, mut newly_appropriate) = (Vec::new(), Vec::new());
        for (index, marked) in self.essence.features.iter().enumerate() {
            let Some(mark) = &marked.mark else { continue };
            let label = marked
                .feature
                .name()
                .map(str::to_string)
                .unwrap_or_else(|| format!("feature-{index}"));
            let was = self
                .schema
                .as_ref()
                .is_none_or(|current| current.admits(mark));
            let now = newer.admits(mark);
            if was && !now {
                newly_inappropriate.push(label);
            } else if !was && now {
                newly_appropriate.push(label);
            }
        }
        Ok(FormProposal {
            diff,
            newly_inappropriate,
            newly_appropriate,
        })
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

    pub fn feature_anchors(&self) -> &[String] {
        &self.plan.synthesis().feature_anchors
    }

    /// Execute the MetaFrame into its expanded form.
    ///
    /// The Features are admitted onto the source frame, the Plan is lowered on
    /// top of them as one Polars plan, that plan is resolved before anything
    /// runs, and it is collected once. A Plan that reads a column no admitted
    /// Feature provides fails here, naming the refused Feature when there is one.
    pub fn materialize(
        &self,
        env: &PlanEnv,
        mode: EvalMode,
    ) -> Result<MetaFrameMaterialization, MetaFrameError> {
        let mut appearance = self.plan.source_dataset(env, mode)?;
        let beginning = appearance.table().fingerprint();
        // The seed against the Model's input, before any Feature or Plan: the Plan cannot change this record.
        // In `Preview` the Model is given only the first preview rows, so the check is over that input, not the full source.
        let source_rows = match mode {
            EvalMode::Preview => self.plan.source_dataset(env, EvalMode::Fit)?.row_count(),
            EvalMode::Fit => appearance.row_count(),
        };
        let evidence = Evidence {
            preview: mode == EvalMode::Preview,
            rows_checked: appearance.row_count(),
            source_rows,
            fingerprint: beginning.clone(),
        };
        let seed_input = self.essence.seed.as_ref().map(|seed| {
            check_seed(seed, self.schema.as_ref(), appearance.table().dataframe(), "input", Some(evidence.clone()))
                .map_err(|ground| SeedReadError { ground, evidence })
        });

        let execution = execute_essence_in(&self.essence, appearance.lazy(), self.schema.as_ref());
        let admission = Admission::from_execution(&execution);

        let (resolved_plan, inferences) = self.resolve_inferences(&admission, appearance.table().dataframe())?;

        let featured = execution.lazyframe.plan();
        let lowered_frame = resolved_plan.lower(execution.lazyframe.clone())?;
        let lowered = lowered_frame.plan();
        lowered
            .resolved()
            .map_err(|error| unresolved(&error.to_string(), &admission))?;

        let collected = lowered_frame.collect().map_err(frame_error)?;
        *appearance.table_mut() = GDSDataFrame::new(collected);
        let end = appearance.table().fingerprint();
        let realized = self
            .schema
            .as_ref()
            .map(|schema| schema.realized_in(appearance.table()));

        let image = realize_image(&self.essence, &execution, &ImageOptions::default());
        let evidenced = evidenced_essence(&self.essence, &execution, self.schema.as_ref());
        let mut history = self.lineage.clone();
        history.push(StageRecord {
            model: self.model_anchor().to_string(),
            plan: self.plan.name().map(str::to_string),
            admission,
            image,
            rows: appearance.row_count(),
            columns: appearance.column_names(),
            beginning,
            end,
            essence: evidenced,
            seed_input,
            inferences,
        });
        Ok(MetaFrameMaterialization {
            meta_frame: self.clone(),
            appearance,
            mode,
            history,
            featured,
            lowered,
            realized,
        })
    }

    fn resolve_inferences(&self, admission: &Admission, input: &DataFrame) -> Result<(Plan, Vec<InferenceRecord>), MetaFrameError> {
        let mut expressions = std::collections::BTreeMap::new();
        let mut records = Vec::new();
        let mut used_outputs = std::collections::BTreeSet::new();
        for (step, authored) in self.plan.steps().iter().enumerate() {
            let Step::InferSubsort { premise, general_sort, output } = authored else { continue };
            let fail = |reason: String| MetaFrameError::InvalidInference { step, reason };
            if premise.is_empty() || output.is_empty() || general_sort.is_empty() {
                return Err(fail("premise, sort, and output must be named".to_string()));
            }
            if !admission.admitted().iter().any(|name| name == premise) {
                return Err(fail(format!("premise Feature `{premise}` was not admitted")));
            }
            let marked = self.essence.features.iter()
                .find(|marked| marked.feature.name() == Some(premise.as_str()) && marked.subject == Subject::Row)
                .ok_or_else(|| fail(format!("`{premise}` is not a judgment of each row")))?;
            let (attribute, specific_sort) = marked.mark.as_ref().and_then(one_test)
                .ok_or_else(|| fail(format!("`{premise}` is not one attribute-and-sort judgment")))?;
            let taxonomy = self.schema.as_ref().and_then(|schema| schema.taxonomy())
                .ok_or_else(|| fail("the Model's Form has no taxonomy".to_string()))?;
            if !taxonomy.subsumes(general_sort, &specific_sort).map_err(|error| fail(error.to_string()))? {
                return Err(fail(format!("`{specific_sort}` is not at or below `{general_sort}` in the Form")));
            }
            if output == premise || input.column(output).is_ok()
                || self.essence.features.iter().any(|feature| feature.feature.name() == Some(output.as_str()))
                || self.plan.added_columns().iter().any(|name| name == output)
                || !used_outputs.insert(output.clone()) {
                return Err(fail(format!("output `{output}` would overwrite an existing column or Feature")));
            }
            let cases = taxonomy.cases(&specific_sort);
            let matches_specific = cases.iter().fold(lit(false), |any, case| any.or(col(&attribute).eq(lit(case.as_str()))));
            let warranted = col(premise).eq(lit(true)).and(matches_specific);
            expressions.insert(step, when(warranted).then(lit(true)).otherwise(Expr::Literal(Scalar::null(DataType::Null).into())).alias(output));
            records.push(InferenceRecord {
                premise: premise.clone(), output: output.clone(), attribute,
                specific_sort, general_sort: general_sort.clone(),
                taxonomy_fingerprint: taxonomy.fingerprint().map_err(|error| fail(error.to_string()))?,
            });
        }
        Ok((self.plan.with_inference_expressions(&expressions), records))
    }
}

/// Why a Feature did not appear.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalReason {
    /// Its mark contradicts the Model's essence.
    ContradictsEssence,
    /// It is not additive, or does not resolve against the frame.
    Unrealizable,
    /// Preparation could not decide it, so it was deferred.
    Deferred,
    /// Its mark is not appropriate to the Model's meaning schema: ill-typed in the
    /// Model. The Form is checked before the Essence, so a mark that is both
    /// inappropriate and contradictory is reported as this.
    Inappropriate,
    /// A Feature it reads a column from was refused, so the column is not there. The
    /// ground names the Feature and why it was refused.
    DependsOnRefused,
    /// It reads a column as one sort, but the Feature that provides it promises a
    /// broader one: the dependency is ill typed under the Model's Form.
    IllTypedDependency,
}

impl RefusalReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ContradictsEssence => "contradicts-essence",
            Self::Unrealizable => "unrealizable",
            Self::Deferred => "deferred",
            Self::Inappropriate => "inappropriate",
            Self::DependsOnRefused => "depends-on-refused",
            Self::IllTypedDependency => "ill-typed-dependency",
        }
    }
}

/// One Feature that did not appear, with the reason and its ground.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub feature: String,
    pub reason: RefusalReason,
    pub ground: String,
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

/// What persists from one stage to the next: the Model's identity and the essence
/// its doing has evidenced. The function makes the own-character evident, so only
/// what was executed returns; the next stage's Model begins from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistentModel {
    pub spec: ModelSpec,
    /// The Form: which meanings the faculty can disclose.
    pub schema: Option<MeaningSchema>,
    /// The Essence its doing has evidenced.
    pub essence: Option<FeatStruct>,
    /// What the seed asserts of the rows; carried, so the next stage means what this one did.
    pub seed_force: SeedForce,
}

/// What a proposed Form would do to a MetaFrame; see [`MetaFrame::propose_form`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormProposal {
    /// The proposed Form against the current one.
    pub diff: SchemaDiff,
    /// Features whose marks are appropriate now and would not be.
    pub newly_inappropriate: Vec<String>,
    /// Features whose marks are not appropriate now and would be.
    pub newly_appropriate: Vec<String>,
}

impl FormProposal {
    /// The verdict on what the Model has said under its current Form.
    pub fn compatibility(&self) -> Compatibility {
        if self.newly_inappropriate.is_empty() {
            self.diff.compatibility()
        } else {
            Compatibility::Breaking
        }
    }
}

/// A Feature promised a sort for a column it added, and the data does not keep the promise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrokenPromise {
    pub feature: String,
    pub column: String,
    /// The sort or atom the Feature's mark promised for the column.
    pub promised: String,
    /// The values in the column that are not at or below it.
    pub offending: std::collections::BTreeSet<String>,
}

/// What was admitted and what was refused, with reasons. The refusals are the
/// MetaFrame's record of determinate nonappearance: they are kept, not dropped,
/// and [`Admission::refusals_frame`] makes them queryable with Polars.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Admission {
    admitted: Vec<String>,
    refused: Vec<Refusal>,
}

impl Admission {
    fn from_execution(execution: &Execution) -> Self {
        let mut admission = Self::default();
        for (index, executed) in execution.features.iter().enumerate() {
            let feature = executed
                .name
                .clone()
                .unwrap_or_else(|| format!("feature-{index}"));
            let refusal = match executed.action {
                ExecutionAction::AppliedRequired | ExecutionAction::AppliedContingent => {
                    admission.admitted.push(feature);
                    continue;
                }
                ExecutionAction::SkippedImpossible => (
                    RefusalReason::ContradictsEssence,
                    match &executed.mark {
                        Some(mark) => {
                            format!("{}: {}", executed.derivation.note, format_featstruct(mark))
                        }
                        None => executed.derivation.note.clone(),
                    },
                ),
                ExecutionAction::SkippedUnrealizable => (
                    RefusalReason::Unrealizable,
                    executed.ground.clone().unwrap_or_default(),
                ),
                ExecutionAction::SkippedInappropriate => (
                    RefusalReason::Inappropriate,
                    executed.ground.clone().unwrap_or_default(),
                ),
                ExecutionAction::SkippedDependency => (
                    RefusalReason::DependsOnRefused,
                    executed.ground.clone().unwrap_or_default(),
                ),
                ExecutionAction::SkippedIllTyped => (
                    RefusalReason::IllTypedDependency,
                    executed.ground.clone().unwrap_or_default(),
                ),
                ExecutionAction::SkippedDeferred => {
                    (RefusalReason::Deferred, executed.derivation.note.clone())
                }
            };
            admission.refused.push(Refusal {
                feature,
                reason: refusal.0,
                ground: refusal.1,
            });
        }
        admission
    }

    pub fn admitted(&self) -> &[String] {
        &self.admitted
    }

    pub fn refused(&self) -> &[Refusal] {
        &self.refused
    }

    pub fn is_admitted(&self, feature: &str) -> bool {
        self.admitted.iter().any(|name| name == feature)
    }

    /// The refusals as a DataFrame with columns `feature`, `reason`, `ground`.
    pub fn refusals_frame(&self) -> PolarsResult<GDSDataFrame> {
        let column = |name: &str, values: Vec<String>| Column::new(name.into(), values);
        let frame = DataFrame::new_infer_height(vec![
            column(
                "feature",
                self.refused.iter().map(|r| r.feature.clone()).collect(),
            ),
            column(
                "reason",
                self.refused
                    .iter()
                    .map(|r| r.reason.as_str().to_string())
                    .collect(),
            ),
            column(
                "ground",
                self.refused.iter().map(|r| r.ground.clone()).collect(),
            ),
        ])?;
        Ok(GDSDataFrame::new(frame))
    }
}

/// The expanded MetaFrame: the DataFrame appearance together with everything
/// that determined it. This is the identity-in-difference LogicFrame returns:
/// neither side is discarded.
#[derive(Debug, Clone)]
pub struct MetaFrameMaterialization {
    meta_frame: MetaFrame,
    appearance: Dataset,
    mode: EvalMode,
    history: Vec<StageRecord>,
    featured: GDSPlan,
    lowered: GDSPlan,
    realized: Option<RealizedMeanings>,
}

impl MetaFrameMaterialization {
    pub fn meta_frame(&self) -> &MetaFrame {
        &self.meta_frame
    }

    /// The promises the data does not keep. An admitted Feature whose mark says a sort for
    /// a column it added (under the Model's Form) promises the column holds that sort or
    /// below; this reads the column and reports the values that are not. Typed edges check
    /// the promises against what readers require before anything runs; this is the Valuation
    /// holding the provider to its word afterwards.
    pub fn broken_promises(&self) -> Vec<BrokenPromise> {
        let Some(schema) = self.meta_frame.schema() else {
            return Vec::new();
        };
        let admission = self.admission();
        let mut broken = Vec::new();
        for (index, marked) in self.meta_frame.essence().features.iter().enumerate() {
            let feature = marked
                .feature
                .name()
                .map(str::to_string)
                .unwrap_or_else(|| format!("feature-{index}"));
            if !admission.is_admitted(&feature) {
                continue;
            }
            for column in marked.feature.plan().added_columns() {
                let Some(promised) = schema.sort_said_of(marked.mark.as_ref(), &column) else {
                    continue;
                };
                let Ok(values) = self.appearance.table().get_column(&column) else {
                    continue;
                };
                let Ok(values) = values.str() else { continue };
                let offending: std::collections::BTreeSet<String> = values
                    .into_iter()
                    .flatten()
                    .filter(|value| !schema.keeps_promise(&column, &promised, value))
                    .map(str::to_string)
                    .collect();
                if !offending.is_empty() {
                    broken.push(BrokenPromise {
                        feature: feature.clone(),
                        column,
                        promised,
                        offending,
                    });
                }
            }
        }
        broken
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
    pub fn persistent_model(&self) -> PersistentModel {
        PersistentModel {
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
        marks: Vec<FeatureMark>,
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
        marks: Vec<FeatureMark>,
        plan: impl FnOnce(Plan) -> Plan,
    ) -> Result<MetaFrame, MetaFrameError> {
        let source = Plan::from_dataset(self.appearance.clone());
        let mut next =
            MetaFrame::build(spec, seed, marks, plan(source))?.with_seed_force(self.meta_frame.seed_force());
        next.lineage = self.history.clone();
        Ok(match self.meta_frame.schema() {
            Some(schema) => next.with_schema(schema.clone()),
            None => next,
        })
    }

    /// Every refusal across every stage as one DataFrame with columns `stage`
    /// (index into [`Self::history`]), `model`, `feature`, `reason`, `ground`.
    pub fn history_refusals_frame(&self) -> PolarsResult<GDSDataFrame> {
        let mut stage = Vec::new();
        let mut model = Vec::new();
        let mut feature = Vec::new();
        let mut reason = Vec::new();
        let mut ground = Vec::new();
        for (index, record) in self.history.iter().enumerate() {
            for refusal in record.admission.refused() {
                stage.push(index as i64);
                model.push(record.model.clone());
                feature.push(refusal.feature.clone());
                reason.push(refusal.reason.as_str().to_string());
                ground.push(refusal.ground.clone());
            }
        }
        Ok(GDSDataFrame::new(DataFrame::new_infer_height(vec![
            Column::new("stage".into(), stage),
            Column::new("model".into(), model),
            Column::new("feature".into(), feature),
            Column::new("reason".into(), reason),
            Column::new("ground".into(), ground),
        ])?))
    }

    /// The Base this stage left: what appeared, the Features' deferred computation of the
    /// source, and the plan as lowered.
    pub fn base(&self) -> BaseFrame {
        BaseFrame::new(
            self.appearance.table().clone(),
            self.featured.lazy(),
            self.lowered.clone(),
        )
    }

    /// The Polars plan as lowered: the admitted Features, then the Plan.
    pub fn lowered(&self) -> &GDSPlan {
        &self.lowered
    }

    /// The same plan after Polars' optimizer. Its output schema is the
    /// appearance's: optimization changes how the result is computed, not what
    /// it is.
    pub fn optimized(&self) -> PolarsResult<GDSIrPlan> {
        self.lowered.optimized()
    }

    /// The relations among the triple: the Model conditions every Feature, and
    /// each admitted Feature projects toward the Plan. A refused Feature is
    /// conditioned but never reaches the Plan.
    pub fn mediation(&self) -> RationalMediatingFrame {
        let model = self.meta_frame.model_anchor();
        let plan_id = MediatorId::plan(
            self.meta_frame
                .plan()
                .name()
                .map(str::to_string)
                .unwrap_or_else(|| format!("{model}:plan")),
        );
        let mut frame = RationalMediatingFrame::new();
        for label in feature_labels(self.meta_frame.essence()) {
            let feature = MediatorId::feature(label.clone());
            frame = frame.with_binding(
                FeatureMediatingBinding::from_model(MediatorId::model(model), feature.clone())
                    .binding,
            );
            if self.admission().is_admitted(&label) {
                frame = frame.with_binding(
                    FeatureMediatingBinding::toward_plan(feature, plan_id.clone()).binding,
                );
            }
        }
        frame
    }

    pub fn into_parts(self) -> (Dataset, MetaFrame) {
        (self.appearance, self.meta_frame)
    }
}

/// The seed unified with the marks of the Features that were executed. Box 1's
/// accumulated essence also holds the marks of Features Box 2 later refused; those
/// were never evidenced by a doing, so they are left out.
fn evidenced_essence(
    essence: &ModelEssence,
    execution: &Execution,
    schema: Option<&MeaningSchema>,
) -> Option<FeatStruct> {
    let mut current = essence.seed.clone();
    for (marked, executed) in essence.features.iter().zip(&execution.features) {
        // a judgment of each row says nothing about what the Model is, so it evidences nothing of the Model
        let Some(mark) = marked
            .mark
            .as_ref()
            .filter(|_| executed.applied && marked.subject == Subject::Model)
        else {
            continue;
        };
        current = Some(match current {
            None => mark.clone(),
            Some(essence) => unify_under(schema, &essence, mark).unwrap_or(essence),
        });
    }
    current
}

fn feature_labels(essence: &ModelEssence) -> Vec<String> {
    essence
        .features
        .iter()
        .enumerate()
        .map(|(index, marked)| {
            marked
                .feature
                .name()
                .map(str::to_string)
                .unwrap_or_else(|| format!("feature-{index}"))
        })
        .collect()
}

fn frame_error(error: crate::collections::dataframe::pl::PolarsError) -> PlanError {
    PlanError::Frame(GDSFrameError::from(error))
}

fn unresolved(error: &str, admission: &Admission) -> MetaFrameError {
    let reason = error.lines().next().unwrap_or(error).to_string();
    let refused = admission
        .refused()
        .iter()
        .filter(|refusal| reason.contains(&format!("\"{}\"", refusal.feature)))
        .map(|refusal| {
            format!(
                "; Feature `{}` was refused ({}): {}",
                refusal.feature,
                refusal.reason.as_str(),
                refusal.ground
            )
        })
        .collect::<String>();
    MetaFrameError::Unresolved { reason, refused }
}

#[cfg(test)]
mod tests {
    use crate::collections::dataframe::pl::{NamedFrom, Series};
    use crate::collections::dataframe::{col, lit};
    use crate::collections::dataset::feature::featstruct::parse_featstruct;
    use crate::collections::dataset::feature::mediator::DialecticalBindingRelation;
    use crate::collections::dataset::feature::Feature;
    use crate::collections::dataset::model::{ModelId, ModelKind, ModelView};
    use crate::collections::dataset::model::builder::FormBuilder;
    use crate::collections::dataset::plan::PlanSource;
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
        Feature::additive(PlanSource::Var("ds".to_string()), name, expr)
    }

    fn double() -> FeatureMark {
        FeatureMark::contingent(additive("double", col("value") * lit(2_i64)))
    }

    /// A Feature that reads a column the frame does not have.
    fn ghost() -> FeatureMark {
        FeatureMark::contingent(additive("ghost", col("nope") * lit(2_i64)))
    }

    /// A Feature whose mark contradicts the seed essence `[kind=noun]`.
    fn contradicting() -> FeatureMark {
        FeatureMark::required(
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
        let source = Dataset::new(GDSDataFrame::new(DataFrame::new(3, vec![
            Series::new("thing".into(), ["rex", "tom", "ghost"]).into(),
            Series::new("kind".into(), [Some("dog"), Some("cat"), None]).into(),
        ]).unwrap()));
        let mark = FeatureMark::optional(
            Feature::additive(PlanSource::Value(source.clone()), "is_dog", col("kind").eq(lit("dog"))),
            parse_featstruct("[kind='dog']").unwrap(),
        ).of_each_row();
        let plan = Plan::from_dataset(source.clone()).infer_subsort("is_dog", "mammal", "inferred_mammal");
        let frame = MetaFrame::build(spec("model:animals"), Some(parse_featstruct("[kind='animal']").unwrap()), vec![mark], plan)
            .unwrap().with_schema(schema);
        let out = frame.materialize(&PlanEnv::new(), EvalMode::Fit).unwrap();
        let answers: Vec<Option<bool>> = out.appearance().table().dataframe().column("inferred_mammal")
            .unwrap().bool().unwrap().into_iter().collect();
        assert_eq!(answers, [Some(true), None, None]);
        assert_eq!(out.history().last().unwrap().inferences[0].specific_sort, "dog");
        assert_eq!(out.history().last().unwrap().inferences[0].general_sort, "mammal");
        let mut unwarranted = frame.clone();
        unwarranted.plan = Plan::from_dataset(source).infer_subsort("is_dog", "cat", "inferred_cat");
        assert!(matches!(unwarranted.materialize(&PlanEnv::new(), EvalMode::Fit),
            Err(MetaFrameError::InvalidInference { .. })));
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
                vec![FeatureMark::contingent(additive(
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
            quad.i64().unwrap().into_no_null_iter().collect::<Vec<_>>(),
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
                vec![FeatureMark::contingent(additive(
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
                vec![FeatureMark::contingent(additive(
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
                .into_no_null_iter()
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
                vec![FeatureMark::contingent(additive(
                    "double",
                    col("value") * lit(100_i64),
                ))],
                |plan| plan,
            )
            .expect("next MetaFrame")
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .expect("stage two");

        let frame = two.history_refusals_frame().expect("frame");

        assert_eq!(frame.shape(), (2, 5));
        let stages: Vec<i64> = frame
            .dataframe()
            .column("stage")
            .unwrap()
            .i64()
            .unwrap()
            .into_no_null_iter()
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
    fn big() -> FeatureMark {
        FeatureMark::contingent(additive("big", col("double").gt(lit(2_i64))))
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
        let flag = FeatureMark::contingent(additive("flag", col("nope").gt(lit(1_i64))));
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
    fn the_next_stage_begins_from_the_essence_the_last_one_evidenced() {
        let plural = || {
            FeatureMark::required(
                additive("plural", col("value") + lit(1_i64)),
                parsed("[num='pl']"),
            )
        };
        let one = MetaFrame::build(
            spec("model:numeric"),
            seed(),
            vec![FeatureMark::required(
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
        let ghost = FeatureMark::required(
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
        let noun = FeatureMark::required(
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

    fn tagging(name: &str, offset: i64, mark: &str) -> FeatureMark {
        FeatureMark::optional(additive(name, col("value") + lit(offset)), parsed(mark))
    }

    #[test]
    fn a_model_with_a_schema_refuses_an_inappropriate_mark_as_its_own_reason() {
        let both = FeatureMark::required(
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
    fn features_written_as_descriptions_have_their_marks_derived_from_the_form() {
        use crate::collections::dataset::model::prep::MarkRequirement;
        let form = hierarchical_tagger();
        let signature = form.signature().expect("the Form as a Signature");
        let described = |name: &str, offset: i64, text: &str| {
            FeatureMark::described(
                additive(name, col("value") + lit(offset)),
                &form,
                &signature,
                text,
                MarkRequirement::Optional,
            )
            .expect("described")
        };

        let one = MetaFrame::build(
            spec("model:tagger"),
            Some(parsed("[pos='N']")),
            vec![
                described("proper", 1, "pos:NNP"),
                described("verb", 2, "pos:V"),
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
            .into_iter()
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
                FeatureMark::contingent(additive("quad", col("double") * lit(2_i64))),
                FeatureMark::contingent(additive("double", col("value") * lit(2_i64))),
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
                FeatureMark::contingent(additive("a", col("b") + lit(1_i64))),
                FeatureMark::contingent(additive("b", col("a") + lit(1_i64))),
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
                FeatureMark::required(
                    additive("base", col("value") + lit(1_i64)),
                    parsed("[pos='verb']"),
                ),
                FeatureMark::contingent(additive("mid", col("base") + lit(1_i64))),
                FeatureMark::contingent(additive("top", col("mid") + lit(1_i64))),
                FeatureMark::contingent(additive("free", col("value") + lit(9_i64))),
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
        assert_eq!(stage.admission().refusals_frame().unwrap().shape(), (3, 3));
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
    fn a_dependent_still_runs_when_another_provider_supplies_the_column() {
        // Two Features add `speed`: the first is admitted, the second is refused (the
        // column exists by then). `report` reads `speed`, and it is there.
        let stage = MetaFrame::build(
            spec("model:two-providers"),
            None,
            vec![
                FeatureMark::contingent(additive("speed", col("value") * lit(2_i64))),
                FeatureMark::contingent(additive("speed", col("value") * lit(3_i64))),
                FeatureMark::contingent(additive("report", col("speed") + lit(1_i64))),
            ],
            Plan::from_dataset(numbers()),
        )
        .expect("MetaFrame")
        .materialize(&PlanEnv::new(), EvalMode::Fit)
        .expect("stage");

        assert_eq!(stage.admission().admitted(), ["speed", "report"]);
        assert_eq!(stage.admission().refused().len(), 1);
        assert_eq!(
            stage.admission().refused()[0].reason,
            RefusalReason::Unrealizable
        );
        assert_eq!(values(&stage, "report"), [3, 5, 7]);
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
            Some(text) => FeatureMark::optional(feature, parsed(text)),
            None => FeatureMark::contingent(feature),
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
        assert_eq!(stage.admission().refusals_frame().unwrap().shape(), (1, 3));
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
    /// see `meta_frame::judgment::tests::sibling_judgments_are_admitted_in_either_order...`.
    #[test]
    fn diagnostic_sibling_judgments_of_one_attribute_conflict_by_listing_order() {
        use crate::collections::dataset::model::builder::FormBuilder;
        use crate::collections::dataset::model::Modality;

        let mut builder = FormBuilder::new();
        builder.root_sort("thing").unwrap();
        for (sort, under) in [("animal", "thing"), ("mammal", "animal"), ("fish", "animal")] {
            builder.sort_under(sort, under).unwrap();
        }
        builder.license_sort("kind", "thing").unwrap();
        let form = builder.build().unwrap();

        let modalities = |order: &[(&str, &str)]| -> Vec<(String, Modality)> {
            let marks = order
                .iter()
                .map(|(name, sort)| {
                    FeatureMark::optional(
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
                .map(|marked| (marked.feature.name().unwrap_or("").to_string(), marked.modality))
                .collect()
        };

        let mammal_first = modalities(&[("is_mammal", "mammal"), ("is_fish", "fish")]);
        assert_ne!(mammal_first[0].1, Modality::Impossible);
        assert_eq!(mammal_first[1], ("is_fish".to_string(), Modality::Impossible));

        let fish_first = modalities(&[("is_fish", "fish"), ("is_mammal", "mammal")]);
        assert_ne!(fish_first[0].1, Modality::Impossible);
        assert_eq!(fish_first[1], ("is_mammal".to_string(), Modality::Impossible));

        for alone in [("is_mammal", "mammal"), ("is_fish", "fish")] {
            assert_ne!(modalities(&[alone])[0].1, Modality::Impossible, "{alone:?} alone is admitted");
        }
    }
}
