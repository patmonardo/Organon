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

use polars::prelude::{Column, DataFrame, PolarsResult};

use crate::collections::dataframe::{GDSDataFrame, GDSFrameError, GDSLazyFrame, GDSPlan};
use crate::collections::dataset::feature::featstruct::{format_featstruct, FeatStruct};
use crate::collections::dataset::feature::mediator::{
    FeatureMediatingBinding, MediatorId, RationalMediatingFrame,
};
use crate::collections::dataset::lab::compile::OntologyDataFrameImage;
use crate::collections::dataset::model::exec::{execute_essence, Execution, ExecutionAction};
use crate::collections::dataset::model::image::{realize_image, ImageOptions};
use crate::collections::dataset::model::prep::{
    prepare_model, FeatureMark, ModelEssence, PreparationError,
};
use crate::collections::dataset::model::ModelSpec;
use crate::collections::dataset::Dataset;

use crate::collections::dataframe::GDSIrPlan;

use super::{EvalMode, Plan, PlanEnv, PlanError};

#[derive(Debug, thiserror::Error)]
pub enum MetaFrameError {
    #[error("MetaFrame requires a Model anchor")]
    MissingModel,

    #[error("MetaFrame requires at least one Feature")]
    MissingFeature,

    #[error("model preparation failed: {0:?}")]
    Preparation(PreparationError),

    #[error(transparent)]
    Plan(#[from] PlanError),

    /// The Plan reads something the admitted Features and the source do not
    /// provide. `refused` names any refused Feature the failure points at.
    #[error("the Plan does not resolve against the admitted Features: {reason}{refused}")]
    Unresolved { reason: String, refused: String },
}

/// The Concept as one deferred value: a prepared Model with its Features, and
/// the Plan composed over the frame they expand.
#[derive(Debug, Clone)]
pub struct MetaFrame {
    essence: ModelEssence,
    plan: Plan,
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
        let plan = plan
            .with_model_anchor(essence.spec.id.0.clone())
            .with_feature_anchors(feature_labels(&essence));
        Ok(Self { essence, plan })
    }

    pub fn essence(&self) -> &ModelEssence {
        &self.essence
    }

    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    pub fn model_anchor(&self) -> &str {
        &self.essence.spec.id.0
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

        let execution = execute_essence(&self.essence, appearance.lazy().into_lazyframe());
        let admission = Admission::from_execution(&execution);

        let lowered_frame = self.plan.lower(execution.lazyframe.clone())?;
        let lowered = GDSLazyFrame::new(lowered_frame.clone()).plan();
        lowered
            .resolved()
            .map_err(|error| unresolved(&error.to_string(), &admission))?;

        let collected = lowered_frame.collect().map_err(frame_error)?;
        *appearance.table_mut() = GDSDataFrame::new(collected);

        let image = realize_image(&self.essence, &execution, &ImageOptions::default());
        Ok(MetaFrameMaterialization {
            meta_frame: self.clone(),
            appearance,
            mode,
            admission,
            image,
            lowered,
        })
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
}

impl RefusalReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ContradictsEssence => "contradicts-essence",
            Self::Unrealizable => "unrealizable",
            Self::Deferred => "deferred",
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
    admission: Admission,
    image: OntologyDataFrameImage,
    lowered: GDSPlan,
}

impl MetaFrameMaterialization {
    pub fn meta_frame(&self) -> &MetaFrame {
        &self.meta_frame
    }

    pub fn appearance(&self) -> &Dataset {
        &self.appearance
    }

    pub fn mode(&self) -> EvalMode {
        self.mode
    }

    pub fn admission(&self) -> &Admission {
        &self.admission
    }

    /// The Box 3 image: the Model's account of what it committed to, refusals
    /// included, as DataFrame-shaped tables.
    pub fn image(&self) -> &OntologyDataFrameImage {
        &self.image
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
            if self.admission.is_admitted(&label) {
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

fn frame_error(error: polars::prelude::PolarsError) -> PlanError {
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
    use crate::collections::dataframe::{col, lit};
    use crate::collections::dataset::feature::featstruct::parse_featstruct;
    use crate::collections::dataset::feature::mediator::DialecticalBindingRelation;
    use crate::collections::dataset::feature::Feature;
    use crate::collections::dataset::model::{ModelId, ModelKind, ModelView};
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
        let names = |schema: polars::prelude::SchemaRef| -> Vec<String> {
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
}
