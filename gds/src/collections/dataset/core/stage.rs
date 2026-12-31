//! One execution of a Plan over a source. The result pairs the MetaFrame
//! with the BaseFrame it produced and exposes the decisions for inspection.
//! See [`super::image`] for the Image and [`super::history`] for continuation.

use super::{
    history::{InferenceRecord, StageRecord},
    image::{realize_image, ImageOptions},
    taxonomy::Taxonomy,
};
use crate::collections::dataframe::{pl::PolarsResult, GDSFrameError, GDSIrPlan, GDSPlan};
use crate::collections::dataset::{
    base_frame::BaseFrame,
    feature::{featstruct::FeatStruct, mediator::RationalMediatingFrame},
    lab::compile::OntologyDataFrameImage,
    link::component::Link,
    meta_frame::{MetaFrame, MetaFrameError},
    model::{
        component::realize_appearance,
        seed::{check_seed, one_test, Evidence, SeedCheck, SeedReadError},
        unify_under, Inappropriate, MeaningSchema, Model, ModelFeature, ModelFeatureRole,
        ModelFrames, ModelRecord, RealizedMeanings,
    },
    node::component::Node,
    path::component::Path,
    plan::{
        Admission, EvalMode, Execution, JudgmentReport, JudgmentWarrant, ModelEssence, Plan,
        PlanEnv, PlanError, PlanInference, PlanResult, PlanSource, PlanSpec, Subject,
    },
    Dataset,
};
use std::{collections::BTreeSet, fmt};

/// One evaluated MetaFrame, its BaseFrame appearance and the evidence for it.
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

impl MetaFrame {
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
        if let Some(id) = self.essence().seed_feature.as_deref() {
            let invalid = |reason| MetaFrameError::InvalidSeed {
                feature: id.into(),
                reason,
            };
            let source = self
                .essence()
                .features
                .iter()
                .find(|f| f.feature.binding_id() == Some(id))
                .ok_or_else(|| invalid("missing Feature".into()))?;
            let mark = source
                .featstruct
                .as_ref()
                .filter(|mark| Some(*mark) == self.essence().seed.as_ref())
                .ok_or_else(|| invalid("missing or changed FeatStruct".into()))?;
            if let Some(form) = self.schema() {
                if let Some(issue) = form.check(mark).first() {
                    return Err(invalid(issue.to_string()));
                }
            }
            seed_name = source.feature.name();
        }
        let stage =
            self.plan()
                .evaluate(self.essence(), self.schema(), env, mode, expected_source)?;
        self.check_admission(seed_name, &stage.admission)?;
        let mut history = self.lineage().to_vec();
        history.push(StageRecord {
            model: self.model_anchor().to_string(),
            plan: self.plan().name().map(str::to_string),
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

/// A row judgment the controller admitted under the Model's Form.
pub struct AdmittedRowJudgment<'a> {
    pub attribute: String,
    pub sort: String,
    pub taxonomy: &'a Taxonomy,
}

/// A Feature promised a sort for an added column and the data did not keep it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrokenPromise {
    pub feature: String,
    pub column: String,
    pub promised: String,
    pub offending: BTreeSet<String>,
}

/// The controller's complete result for one stage. MetaFrame retains this as
/// its appearance and history; it does not reinterpret admission or inference.
struct PlannedStage {
    pub appearance: Dataset,
    pub source_fingerprint: String,
    pub beginning: String,
    pub end: String,
    pub admission: Admission,
    pub image: OntologyDataFrameImage,
    pub base: BaseFrame,
    pub realized: Option<RealizedMeanings>,
    pub judgment_report: JudgmentReport,
    pub evidenced_essence: Option<FeatStruct>,
    pub seed_input: Option<Result<SeedCheck, SeedReadError>>,
    pub inferences: Vec<PlanInference>,
}

impl Plan {
    /// Check the admitted Features' column promises against the appearance.
    fn broken_promises(
        essence: &ModelEssence,
        schema: Option<&MeaningSchema>,
        admission: &Admission,
        appearance: &Node,
    ) -> Vec<BrokenPromise> {
        let Some(schema) = schema else {
            return Vec::new();
        };
        let mut broken = Vec::new();
        for (index, marked) in essence.features.iter().enumerate() {
            let feature = marked
                .feature
                .name()
                .map(str::to_string)
                .unwrap_or_else(|| format!("feature-{index}"));
            if !admission.is_admitted(&feature) {
                continue;
            }
            for column in marked.feature.added_columns() {
                let Some(promised) = schema.sort_said_of(marked.featstruct.as_ref(), &column)
                else {
                    continue;
                };
                let Ok(values) = appearance.dataframe().get_column(&column) else {
                    continue;
                };
                let Ok(values) = values.str() else {
                    continue;
                };
                let offending: BTreeSet<String> = values
                    .iter()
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

    /// Resolve admission and lowering against the bound source without collecting rows.
    pub(crate) fn prepare_stage(
        &self,
        essence: &ModelEssence,
        schema: Option<&MeaningSchema>,
        appearance: &Dataset,
        env: &PlanEnv,
        mode: EvalMode,
    ) -> Result<PlanResult, PlanError> {
        let input = self.source_lazyframe(appearance, env, mode);
        let source_node = Node::new(appearance.table().clone());
        self.plan_stage(essence, schema, &source_node, input, |premise, admitted| {
            let judgment = Self::admitted_row_judgment(essence, schema, admitted, premise)?;
            Ok((judgment.attribute, judgment.sort, judgment.taxonomy))
        })
    }

    /// Run the stage under its prepared Model and Form, then return its receipt.
    fn evaluate(
        &self,
        essence: &ModelEssence,
        schema: Option<&MeaningSchema>,
        env: &PlanEnv,
        mode: EvalMode,
        expected_source: Option<&str>,
    ) -> Result<PlannedStage, PlanError> {
        // Bind to the full source before cutting a Preview from it.
        let source = self.source_dataset(env, EvalMode::Fit)?;
        let actual = source.table().fingerprint();
        if let Some(expected) = expected_source {
            if actual != expected {
                return Err(PlanError::SourceMismatch {
                    expected: expected.to_owned(),
                    actual,
                });
            }
        }
        let source_rows = source.row_count();
        let mut appearance = match mode {
            EvalMode::Preview => source.head(env.preview_rows()),
            EvalMode::Fit => source,
        };
        let beginning = match mode {
            EvalMode::Fit => actual.clone(),
            EvalMode::Preview => appearance.table().fingerprint(),
        };
        let evidence = Evidence {
            preview: mode == EvalMode::Preview,
            rows_checked: appearance.row_count(),
            source_rows,
            fingerprint: beginning.clone(),
        };
        let seed_input = essence.seed.as_ref().map(|seed| {
            check_seed(
                seed,
                schema,
                appearance.table().dataframe(),
                "input",
                Some(evidence.clone()),
            )
            .map_err(|ground| SeedReadError { ground, evidence })
        });

        let planned = self.prepare_stage(essence, schema, &appearance, env, mode)?;
        let admission = Admission::from_execution(&planned.execution);
        debug_assert_eq!(planned.admitted.as_slice(), admission.admitted());
        let link = Link::new(planned.execution.lazyframe.clone());
        let path = Path::new(planned.downloaded.clone());
        path.plan()
            .resolved()
            .map_err(|error| unresolved(&error.to_string(), &admission))?;

        let node = path.collect().map_err(frame_error)?;
        *appearance.table_mut() = node.dataframe().clone();
        let base = BaseFrame::from_components(node, link, path);
        let judgment_report =
            planned.analyze_judgments(essence, schema, &appearance, seed_input.as_ref());
        let end = appearance.table().fingerprint();
        let realized = schema.map(|schema| realize_appearance(schema, &base));
        let image = realize_image(essence, &planned.execution, &ImageOptions::default());
        let evidenced_essence = evidenced_essence(essence, &planned.execution, schema);

        Ok(PlannedStage {
            appearance,
            source_fingerprint: actual,
            beginning,
            end,
            admission,
            image,
            base,
            realized,
            judgment_report,
            evidenced_essence,
            seed_input,
            inferences: planned.inferences,
        })
    }

    fn admitted_row_judgment<'a>(
        essence: &'a ModelEssence,
        schema: Option<&'a MeaningSchema>,
        admitted: &[String],
        feature: &str,
    ) -> Result<AdmittedRowJudgment<'a>, String> {
        if !admitted.iter().any(|name| name == feature) {
            return Err(format!("premise Feature `{feature}` was not admitted"));
        }
        let marked = essence
            .features
            .iter()
            .find(|marked| marked.feature.name() == Some(feature) && marked.subject == Subject::Row)
            .ok_or_else(|| format!("`{feature}` is not a judgment of each row"))?;
        let (attribute, sort) = marked
            .featstruct
            .as_ref()
            .and_then(one_test)
            .ok_or_else(|| format!("`{feature}` is not one attribute-and-sort judgment"))?;
        let taxonomy = schema
            .and_then(|schema| schema.taxonomy())
            .ok_or_else(|| "the Model's Form has no taxonomy".to_string())?;
        Ok(AdmittedRowJudgment {
            attribute,
            sort,
            taxonomy,
        })
    }
}

fn evidenced_essence(
    essence: &ModelEssence,
    execution: &Execution,
    schema: Option<&MeaningSchema>,
) -> Option<FeatStruct> {
    let mut current = essence.seed.clone();
    for (marked, executed) in essence.features.iter().zip(&execution.features) {
        let Some(mark) = marked
            .featstruct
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

fn frame_error(error: crate::collections::dataframe::pl::PolarsError) -> PlanError {
    PlanError::Frame(GDSFrameError::from(error))
}

fn unresolved(error: &str, admission: &Admission) -> PlanError {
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
    PlanError::Unresolved { reason, refused }
}

impl MetaFrameMaterialization {
    /// The Plan's final analysis of this stage's judgments.
    pub fn judgments(&self) -> JudgmentReport {
        self.judgment_report.clone()
    }

    /// One row judgment with its admission, observed agreement, conflicts, and
    /// the Model's standing on the same stage.
    pub fn judgment_warrant(&self, feature: &str) -> Result<JudgmentWarrant<'_>, String> {
        let mut warrant = self.judgment_report.warrant(
            &self.meta_frame.essence().spec,
            self.meta_frame.schema(),
            feature,
            self.mode,
        )?;
        warrant.materialization = Some(self);
        warrant.frame = Some(&self.meta_frame);
        warrant.stage = Some(self.stage());
        Ok(warrant)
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
    pub(super) fn stage(&self) -> &StageRecord {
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

    /// The Image records this execution's Feature decisions, including refusals.
    /// Use [`Self::appearance`] for the collected rows.
    pub fn image(&self) -> &OntologyDataFrameImage {
        &self.stage().image
    }

    /// Every stage that led here, oldest first, ending with this one.
    pub fn history(&self) -> &[StageRecord] {
        &self.history
    }

    pub(in crate::collections::dataset) fn into_record(mut self) -> StageRecord {
        self.history
            .pop()
            .expect("a materialization records its stage")
    }

    pub(in crate::collections::dataset) fn into_base(self) -> BaseFrame {
        self.base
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

impl MetaFrame {
    /// Project one MetaFrame instance and its three Component records as a
    /// graph. The caller must supply records from the same stage. Component
    /// validation does not verify their shared provenance or folder chain.
    pub fn stage_sources(
        instance: &crate::collections::dataset::core::frame::Instance,
        model: &crate::collections::dataset::core::frame::ConceptFrames,
        features: &crate::collections::dataset::core::frame::ConceptFrames,
        plan: &crate::collections::dataset::core::frame::ConceptFrames,
    ) -> Result<
        crate::collections::dataset::base_frame::graph_source::GraphSources,
        crate::collections::dataset::core::frame::FrameError,
    > {
        use crate::collections::dataframe::lit;
        use crate::collections::dataset::{
            base_frame::graph_source::{GraphSources, LinkSource, NodeSource},
            core::{
                frame::{ConceptDriver, FrameError},
                table::Table,
            },
            feature::FeatureFrames,
            plan::PlanFrames,
        };
        if instance.level != "mf" || !matches!(instance.mode.as_deref(), Some("Fit" | "Preview")) {
            return Err(FrameError::refused(
                "metaframe",
                "expected an mf instance with Fit or Preview mode",
            ));
        }
        let context = PlanFrames::mediation_sources(plan, model, features)?;
        let feature = FeatureFrames::from_frames(features)?;
        let root = Table::new("metaframe")
            .text("id", ["metaframe"])
            .text("label", ["MetaFrame"])
            .opt_text("name", vec![None])
            .opt_text("kind", vec![None])
            .opt_u64("position", vec![None])
            .opt_text("status", vec![None])
            .opt_text("ground", vec![None])
            .opt_text("modality", vec![None])
            .opt_text("subject", vec![None])
            .build()?;
        let nodes = context
            .nodes
            .scan()
            .collect_frame()?
            .vstack(&root)?
            .with_columns(&[
                lit(instance.beginning.clone()).alias("beginning"),
                lit(instance.end.clone()).alias("end"),
                lit(instance.mode.clone().expect("checked")).alias("mode"),
            ])?;
        let mut targets = vec!["model".to_string(), "plan".to_string()];
        let mut kinds = vec!["HAS_MODEL", "HAS_PLAN"];
        for entry in &feature.features {
            targets.push(format!("feature:{}", entry.name));
            kinds.push("HAS_FEATURE");
        }
        let root_links = Table::new("metaframe")
            .text(
                "id",
                (0..targets.len()).map(|i| format!("metaframe:link:{i}")),
            )
            .text("source", std::iter::repeat_n("metaframe", targets.len()))
            .text("kind", kinds)
            .text("target", targets.iter().map(String::as_str))
            .opt_text("force", vec![None; targets.len()])
            .build()?;
        let links = context.links.scan().collect_frame()?.vstack(&root_links)?;
        Ok(GraphSources::new(
            NodeSource::from_lazy(nodes.lazy())?,
            LinkSource::from_lazy(links.lazy())?,
        ))
    }
}

/// A borrowed diagnostic view. Dependency order is derived from definitions;
/// admission order is not an execution trace. No evaluation, optimization,
/// serialization or persistence is performed by formatting this view.
pub struct StageInspection<'a> {
    stage: &'a MetaFrameMaterialization,
}

impl MetaFrameMaterialization {
    pub fn inspect(&self) -> StageInspection<'_> {
        StageInspection { stage: self }
    }

    /// A live stage has the executable Feature definitions. Unlike the saved
    /// DAG (one edge per pair), it can identify each column read from a
    /// provider. Keep the marks and their typing independent of admission.
    pub fn typed_stage_sources(
        &self,
    ) -> Result<
        crate::collections::dataset::base_frame::graph_source::GraphSources,
        crate::collections::dataset::core::frame::FrameError,
    > {
        use crate::collections::dataframe::{
            col, lit,
            pl::{DataType, NULL},
        };
        use crate::collections::dataset::{
            base_frame::graph_source::{GraphSources, LinkSource},
            core::table::Table,
        };
        let graph = self.stage_sources()?;
        let model = self.meta_frame();
        let edges = model.typed_dependencies();
        let marks: std::collections::BTreeMap<_, _> = model
            .dependencies()
            .labels()
            .iter()
            .zip(&model.essence().features)
            .map(|(label, feature)| (label.as_str(), feature.featstruct.as_ref()))
            .collect();
        let sort = |feature: &str, column: &str| {
            model.schema()?.sort_said_of(*marks.get(feature)?, column)
        };
        let dependencies = Table::new("metaframe")
            .text("id", (0..edges.len()).map(|i| format!("dependency:{i}")))
            .text(
                "source",
                edges.iter().map(|e| format!("feature:{}", e.link.feature)),
            )
            .text("kind", edges.iter().map(|_| "DEPENDS_ON"))
            .text(
                "target",
                edges.iter().map(|e| format!("feature:{}", e.link.provider)),
            )
            .opt_text("force", vec![None; edges.len()])
            .text("column", edges.iter().map(|e| e.link.column.clone()))
            .opt_text(
                "requires",
                edges
                    .iter()
                    .map(|e| sort(&e.link.feature, &e.link.column))
                    .collect(),
            )
            .opt_text(
                "provides",
                edges
                    .iter()
                    .map(|e| sort(&e.link.provider, &e.link.column))
                    .collect(),
            )
            .text("typing", edges.iter().map(|e| e.typing.as_str()))
            .build()?;
        let others = graph
            .links
            .scan()
            .filter(col("kind").neq(lit("DEPENDS_ON")));
        let links = others
            .collect_frame()?
            .with_columns(
                &["column", "requires", "provides", "typing"]
                    .map(|field| lit(NULL).cast(DataType::String).alias(field)),
            )?
            .vstack(&dependencies)?;
        Ok(GraphSources::new(
            graph.nodes,
            LinkSource::from_lazy(links.lazy())?,
        ))
    }

    /// Graph view of this materialized stage and its Model, Features and Plan.
    pub fn stage_sources(
        &self,
    ) -> Result<
        crate::collections::dataset::base_frame::graph_source::GraphSources,
        crate::collections::dataset::core::frame::FrameError,
    > {
        use crate::collections::dataset::{
            core::frame::{ConceptDriver, Instance},
            feature::FeatureFrames,
            plan::PlanFrames,
        };
        let stage = self.stage();
        let instance = Instance {
            level: "mf".into(),
            beginning: stage.beginning.clone(),
            end: stage.end.clone(),
            mode: Some(format!("{:?}", self.mode())),
        };
        MetaFrame::stage_sources(
            &instance,
            &ModelFrames::from_materialization(self).frames()?,
            &FeatureFrames::from_materialization(self).frames()?,
            &PlanFrames::of(self.meta_frame().plan()).frames()?,
        )
    }
}

impl ModelFrames {
    /// Project the single Model of this materialization into its standalone tables.
    pub fn from_materialization(stage: &MetaFrameMaterialization) -> Self {
        Self {
            models: vec![ModelRecord::from_materialization(stage)],
        }
    }
}

impl ModelRecord {
    /// Read the Model declaration and its Feature and Plan references from MetaFrame.
    pub fn from_materialization(stage: &MetaFrameMaterialization) -> Self {
        let meta = stage.meta_frame();
        let prepared = meta.essence();
        let features = prepared
            .features
            .iter()
            .map(|f| {
                let name = f.feature.binding_id().expect("prepared Features are named");
                let role = if prepared.seed_feature.as_deref() == Some(name) {
                    ModelFeatureRole::Seed(prepared.seed_force)
                } else {
                    ModelFeatureRole::Uses
                };
                ModelFeature {
                    feature_id: name.into(),
                    role,
                }
            })
            .collect();
        Self {
            spec: prepared.spec.clone(),
            plan_id: Some(PlanSpec::id_of(meta.plan())),
            schema: meta.schema().cloned(),
            features,
        }
    }
}

impl StageInspection<'_> {
    /// The stage's BaseFrame realization, including its Node, Link and Path.
    pub fn base(&self) -> &BaseFrame {
        self.stage.base_ref()
    }

    /// The stage's Model–Feature–Plan determination, retained as MetaFrame.
    pub fn meta(&self) -> &MetaFrame {
        self.stage.meta_frame()
    }

    pub fn admission(&self) -> &Admission {
        self.stage.admission()
    }

    /// Providers before readers, derived from the existing dependency analysis.
    /// Includes refused definitions and does not claim to record runtime events.
    pub fn dependency_order(&self) -> Vec<&str> {
        self.meta().dependency_order()
    }
}

impl fmt::Display for StageInspection<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let current = self.stage.stage();
        writeln!(
            f,
            "BaseFrame–MetaFrame (local history index {}, {:?})",
            self.stage.history().len() - 1,
            self.stage.mode()
        )?;
        writeln!(f, "  Beginning: {}", current.beginning)?;
        writeln!(f, "  End:       {}", current.end)?;

        writeln!(f, "{}", self.base().inspect())?;

        writeln!(f, "MetaFrame — determination")?;
        writeln!(f, "  Model: {}", self.meta().essence().spec.id.0)?;
        writeln!(
            f,
            "  Model Form: {}",
            if self.meta().schema().is_some() {
                "present"
            } else {
                "not supplied"
            }
        )?;
        let plan = self.meta().plan();
        writeln!(f, "  Plan: {}", plan.name().unwrap_or("<unnamed>"))?;
        // Describe the authored source only. Variable-bound inputs and Preview
        // slices are not captured as a general input snapshot by this API.
        match plan.source() {
            PlanSource::Base(base) => writeln!(
                f,
                "  Authored source: BaseFrame, {} row(s), with its Path",
                base.row_count()
            )?,
            PlanSource::Value(dataset) => writeln!(
                f,
                "  Authored source: Dataset, {} row(s)",
                dataset.row_count()
            )?,
            PlanSource::Var(name) => writeln!(
                f,
                "  Authored source: Dataset binding `{name}` (resolved input not retained here)"
            )?,
        }
        writeln!(f, "  Authored Plan steps: {}", plan.describe_steps())?;
        writeln!(f, "  Feature decisions (definition order):")?;
        for (position, marked) in self.meta().essence().features.iter().enumerate() {
            let name = marked.feature.name().unwrap_or("<unnamed>");
            write!(
                f,
                "    {position}: {name} ({:?}, {:?}, {} operation(s))",
                marked.subject,
                marked.modality,
                marked.feature.operations().len()
            )?;
            if self.admission().is_admitted(name) {
                writeln!(f, " — admitted")?;
            } else if let Some(refusal) = self
                .admission()
                .refused()
                .iter()
                .find(|r| r.feature == name)
            {
                writeln!(
                    f,
                    " — refused: {}: {}",
                    refusal.reason.as_str(),
                    refusal.ground
                )?;
            } else {
                writeln!(f, " — no admission record")?;
            }
        }
        writeln!(
            f,
            "  Dependency order (derived, includes refused definitions): {:?}",
            self.dependency_order()
        )?;
        writeln!(
            f,
            "  Dependencies (reader, provider): {:?}",
            self.meta().dependencies().dag().edges()
        )?;
        write!(
            f,
            "Recorded decisions and derived dependencies are not a runtime event trace."
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::{col, lit};
    use crate::collections::dataset::{
        feature::Feature,
        model::{ModelId, ModelKind, ModelSpec, ModelView},
        plan::{EvalMode, JudgmentInput, Plan, PlanEnv},
        Dataset,
    };

    fn model(id: &str) -> ModelSpec {
        ModelSpec {
            id: ModelId(id.into()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Tokens,
            output: ModelView::Features,
            description: None,
        }
    }

    #[test]
    fn inspection_keeps_base_and_meta_distinct_and_reports_dependency_order_with_refusals() {
        let source = Dataset::new(crate::tbl_def!((text: ["concept", "judgment"])).unwrap());
        let meta = MetaFrame::build(
            model("inspect"),
            None,
            vec![
                JudgmentInput::contingent(Feature::additive("long", col("chars").gt(lit(7u32)))),
                JudgmentInput::contingent(Feature::additive(
                    "chars",
                    col("text").str().len_chars(),
                )),
                JudgmentInput::contingent(Feature::additive("missing", col("absent"))),
            ],
            Plan::from_dataset(source)
                .named("long-text")
                .select_where("long"),
        )
        .unwrap();
        let proposed_order = meta.dependency_order();
        assert!(proposed_order.contains(&"missing"));
        let stage = meta.materialize(&PlanEnv::new(), EvalMode::Fit).unwrap();
        let end = stage.appearance().table().fingerprint();
        let before = stage.admission().clone();
        let report = stage.inspect();
        assert!(std::ptr::eq(report.base(), stage.base_ref()));
        assert!(std::ptr::eq(report.meta(), stage.meta_frame()));
        let order = report.dependency_order();
        assert_eq!(order, proposed_order);
        assert!(
            order.iter().position(|&n| n == "chars").unwrap()
                < order.iter().position(|&n| n == "long").unwrap()
        );
        assert!(order.contains(&"missing"));
        let text = report.to_string();
        assert!(text.contains(&report.base().inspect().to_string()));
        assert!(text.contains("BaseFrame — realization"));
        assert!(text.contains("MetaFrame — determination"));
        assert!(text.contains("refused: unrealizable"));
        assert_eq!(report.base().row_count(), 1);
        assert_eq!(stage.appearance().table().fingerprint(), end);
        assert_eq!(*report.admission(), before);

        use crate::collections::dataset::{
            base_frame::statement::Statement,
            dsl::functions::graph::{matching, node, outgoing},
        };
        let sources = stage.stage_sources().unwrap();
        sources.collect_graph().unwrap();
        let query = crate::gql_return!(matching(node("frame").with_label("MetaFrame"), [
            outgoing("r", node("feature").with_label("Feature")).with_type("HAS_FEATURE"),
        ]); feature.name as feature, feature.status as status);
        let result = Statement::new(query, sources).run_base(None, None).unwrap();
        let names = result.node().property("feature").unwrap();
        let statuses = result.node().property("status").unwrap();
        let entries: Vec<_> = names
            .str()
            .unwrap()
            .iter()
            .zip(statuses.str().unwrap().iter())
            .collect();
        assert!(entries.contains(&(Some("missing"), Some("unrealizable"))));
        assert!(entries.contains(&(Some("chars"), Some("admitted"))));
        assert_eq!(entries.len(), 3);
    }

    #[test]
    fn inspection_follows_the_current_stage_without_merging_its_history() {
        let source = Dataset::new(crate::tbl_def!((text: ["one"])).unwrap());
        let first = MetaFrame::build(
            model("first"),
            None,
            vec![JudgmentInput::contingent(Feature::additive(
                "chars",
                col("text").str().len_chars(),
            ))],
            Plan::from_dataset(source),
        )
        .unwrap()
        .materialize(&PlanEnv::new(), EvalMode::Fit)
        .unwrap();
        let second = first
            .then(
                model("second"),
                vec![JudgmentInput::contingent(Feature::additive(
                    "next",
                    lit(true),
                ))],
                |plan| plan,
            )
            .unwrap()
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .unwrap();
        let report = second.inspect();
        assert_eq!(report.meta().essence().spec.id.0, "second");
        assert_eq!(report.dependency_order(), ["next"]);
        assert!(report.to_string().contains("local history index 1, Fit"));
        assert!(second.history_is_continuous());
        assert_eq!(second.history().len(), 2);
    }
}
