use crate::collections::dataframe::pl::{DataType, Scalar};
use crate::collections::dataframe::GDSExpr as Expr;
use crate::collections::dataframe::{col, lit, when};
use crate::collections::dataframe::{GDSFrameError, GDSLazyFrame, GDSPlan};
use crate::collections::dataset::core::taxonomy::Taxonomy;
use crate::collections::dataset::feature::Feature;
use crate::collections::dataset::lab::protocol::dataop::{DatasetDataOp, DatasetDataOpExpr};
use crate::collections::dataset::model::appropriateness::MeaningSchema;
use crate::collections::dataset::node::component::Node;
use crate::collections::dataset::path::component::Path;
use crate::collections::dataset::plan::exec::{execute_essence_in, Execution};
use crate::collections::dataset::plan::prep::ModelEssence;
use crate::collections::dataset::Dataset;
use crate::prints::{PrintEnvelope, PrintKind, PrintProvenance};
use serde_json::Value as JsonValue;

use super::concept::{
    CognitionMode, ConceptTriad, LawOfAppearance, PlanPrinciple, PlanPrincipleReport,
    PlanSynthesis, PlanSynthesisReport,
};
use super::report::{PlanAttentionReport, PlanStepReport};
use super::runtime::{EvalMode, PlanEnv, PlanError, PlanSource, Step};

#[derive(Debug, Clone)]
pub struct Plan {
    name: Option<String>,
    source: PlanSource,
    steps: Vec<Step>,
    synthesis: PlanSynthesis,
    principle: Option<PlanPrinciple>,
}

/// The ground retained when a Plan resolves one authored inference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanInference {
    pub premise: String,
    pub output: String,
    pub attribute: String,
    pub specific_sort: String,
    pub general_sort: String,
    pub taxonomy_fingerprint: String,
}

/// One planned stage: Feature decisions with their grounds, validated
/// inferences, and the executable plan downloaded to the Base.
#[derive(Debug)]
pub struct PlannerResult {
    pub execution: Execution,
    pub admitted: Vec<String>,
    pub inferences: Vec<PlanInference>,
    pub downloaded: GDSPlan,
}

#[derive(Debug, thiserror::Error)]
pub enum PlannerError {
    #[error("Plan source {actual} differs from expected Dataset {expected}")]
    SourceMismatch { expected: String, actual: String },
    #[error("Plan inference at step {step} is not warranted: {reason}")]
    Inference { step: usize, reason: String },
    #[error("the Plan does not resolve against the admitted Features: {reason}{refused}")]
    Unresolved { reason: String, refused: String },
    #[error(transparent)]
    Plan(#[from] PlanError),
}

impl Plan {
    /// Admit a Feature at this stage's current frame. The Planner controls
    /// additive lowering; the Feature states what it adds and reads.
    pub(crate) fn admit_feature(
        lf: GDSLazyFrame,
        feature: &Feature,
    ) -> Result<GDSLazyFrame, String> {
        if let Some((index, kind)) = feature.first_non_additive_step() {
            return Err(format!(
                "step {index} `{kind}` is not additive: a Feature may only add columns"
            ));
        }
        let input = Self::resolve_feature_frame(&lf)?;
        if let Some(name) = feature
            .added_columns()
            .into_iter()
            .find(|name| input.schema().contains(name.as_str()))
        {
            return Err(format!(
                "column `{name}` already exists in the frame: a Feature adds a column, it does not overwrite one"
            ));
        }
        let lowered = lower_tabular_steps(feature.operations(), lf);
        Self::resolve_feature_frame(&lowered)?;
        Ok(lowered)
    }

    fn resolve_feature_frame(
        lf: &GDSLazyFrame,
    ) -> Result<crate::collections::dataframe::GDSIrPlan, String> {
        lf.plan().resolved().map_err(|error| {
            let reason = error.to_string();
            format!(
                "does not resolve against the frame: {}",
                reason.lines().next().unwrap_or(&reason)
            )
        })
    }

    /// Plan a stage over a Base Node under the Model's Form. Plan controls
    /// admission and resolves authored inferences before lowering.
    pub(crate) fn plan_stage<'a>(
        &self,
        essence: &ModelEssence,
        schema: Option<&MeaningSchema>,
        source: &Node,
        input: GDSLazyFrame,
        mut judgment: impl FnMut(&str, &[String]) -> Result<(String, String, &'a Taxonomy), String>,
    ) -> Result<PlannerResult, PlannerError> {
        let execution = execute_essence_in(essence, input, schema);
        let admitted: Vec<String> = execution
            .features
            .iter()
            .enumerate()
            .filter(|(_, feature)| feature.applied)
            .map(|(index, feature)| {
                feature
                    .name
                    .clone()
                    .unwrap_or_else(|| format!("feature-{index}"))
            })
            .collect();
        let reserved = essence
            .features
            .iter()
            .filter_map(|marked| marked.feature.name().map(str::to_string));
        let (resolved, inferences) = self
            .resolve_inferences(source, reserved, |name| {
                judgment(name, &admitted)
            })
            .map_err(|(step, reason)| PlannerError::Inference { step, reason })?;
        let downloaded = resolved.download(execution.lazyframe.clone())?;
        Ok(PlannerResult {
            execution,
            admitted,
            inferences,
            downloaded,
        })
    }

    pub fn from_var(name: impl Into<String>) -> Self {
        Self::new(PlanSource::var(name))
    }

    pub fn from_dataset(dataset: Dataset) -> Self {
        Self::new(PlanSource::value(dataset))
    }

    /// Continue an executed BaseFrame without replacing its query plan with a scan.
    /// Model admission and source-fingerprint checks still apply at materialization.
    pub fn from_base(base: crate::collections::dataset::base_frame::BaseFrame) -> Self {
        Self::new(PlanSource::Base(base))
    }

    /// Substitute only the input. Keep the authored steps, principle and anchors,
    /// and take the supplied Base's Path through the usual PlanSource::Base route.
    pub(crate) fn bind_base(&mut self, base: &crate::collections::dataset::BaseFrame) {
        self.source = PlanSource::Base(base.clone());
    }

    /// Bind a Feature's named operations to a source for standalone execution.
    /// Model admission still goes through preparation and `admit_feature`.
    pub fn from_feature(source: PlanSource, feature: &Feature) -> Self {
        let mut plan = Self::new(source);
        if let Some(name) = feature.name() {
            plan = plan.named(name);
        }
        for step in feature.operations() {
            plan = plan.push_step(step.clone());
        }
        plan
    }

    pub fn new(source: PlanSource) -> Self {
        Self {
            name: None,
            source,
            steps: Vec::new(),
            synthesis: PlanSynthesis::default(),
            principle: None,
        }
    }

    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn source(&self) -> &PlanSource {
        &self.source
    }

    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// The first step the Plan cannot admit as an additive Feature.
    pub fn first_non_additive_step(&self) -> Option<(usize, &'static str)> {
        self.steps
            .iter()
            .enumerate()
            .find(|(_, step)| !step.is_additive_feature_step())
            .map(|(index, step)| (index, step.kind_name()))
    }

    /// The first step that carries a raw Polars expression (`filter`, `select`,
    /// `with_columns`, `item`). In a Feature-based Plan there is none: every
    /// decision is named by a Feature.
    pub fn first_raw_expression_step(&self) -> Option<(usize, &'static str)> {
        self.steps
            .iter()
            .enumerate()
            .find(|(_, step)| {
                matches!(
                    step,
                    Step::Filter(_) | Step::Select(_) | Step::WithColumns(_) | Step::Item(_)
                )
            })
            .map(|(index, step)| (index, step.kind_name()))
    }

    /// True when the Plan carries no raw Polars expression: the Polars DSL enters
    /// only through Features, and the Plan names them.
    pub fn is_feature_based(&self) -> bool {
        self.first_raw_expression_step().is_none()
    }

    /// Names of the columns this Plan's `with_columns` and `item` steps add (or
    /// would overwrite, if the frame already has one by that name).
    pub(crate) fn added_columns(&self) -> Vec<String> {
        self.steps
            .iter()
            .flat_map(|step| match step {
                Step::WithColumns(exprs) => expr_output_names(exprs),
                Step::Item(expr) => expr_output_names(std::slice::from_ref(expr)),
                _ => Vec::new(),
            })
            .collect()
    }

    /// True when the Plan only adds columns (`with_columns`, `item`) and leaves
    /// every existing row and column in place.
    pub fn is_additive(&self) -> bool {
        self.first_non_additive_step().is_none()
    }

    pub fn synthesis(&self) -> &PlanSynthesis {
        &self.synthesis
    }

    pub fn with_model_anchor(mut self, model_anchor: impl Into<String>) -> Self {
        self.synthesis = self.synthesis.with_model_anchor(model_anchor);
        self
    }

    pub fn with_image_anchor(mut self, image_anchor: impl Into<String>) -> Self {
        self.synthesis = self.synthesis.with_image_anchor(image_anchor);
        self
    }

    pub fn with_feature_anchor(mut self, feature_anchor: impl Into<String>) -> Self {
        self.synthesis = self.synthesis.with_feature_anchor(feature_anchor);
        self
    }

    pub fn with_feature_anchors<I>(mut self, feature_anchors: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<String>,
    {
        for feature_anchor in feature_anchors {
            self.synthesis = self.synthesis.with_feature_anchor(feature_anchor);
        }
        self
    }

    pub fn is_unified_image_feature_plan(&self) -> bool {
        self.synthesis.is_unified()
    }

    pub fn principle(&self) -> Option<&PlanPrinciple> {
        self.principle.as_ref()
    }

    pub fn with_principle_triad(mut self, triad: ConceptTriad) -> Self {
        let mut principle = self
            .principle
            .take()
            .unwrap_or_else(|| PlanPrinciple::rational(triad));
        principle.triad = triad;
        if principle
            .law_of_appearance
            .as_ref()
            .is_some_and(|law| !law.is_empty())
        {
            principle.mode = CognitionMode::Empirical;
        } else {
            principle.mode = CognitionMode::Rational;
            principle.law_of_appearance = None;
        }
        self.principle = Some(principle);
        self
    }

    pub fn with_mock_law_of_appearance<I>(mut self, feature_anchors: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<String>,
    {
        let law = LawOfAppearance::mock_from_feature_anchors(feature_anchors);
        let triad = self
            .principle
            .as_ref()
            .map(|p| p.triad)
            .unwrap_or(ConceptTriad::ModelFeaturePlan);
        let principle = self
            .principle
            .take()
            .unwrap_or_else(|| PlanPrinciple::rational(triad))
            .with_law_of_appearance(law);
        self.principle = Some(principle);
        self
    }

    pub fn with_empirical_observation(
        mut self,
        feature_anchor: impl Into<String>,
        evidence: impl Into<String>,
    ) -> Self {
        let triad = self
            .principle
            .as_ref()
            .map(|p| p.triad)
            .unwrap_or(ConceptTriad::ModelFeaturePlan);
        let law = self
            .principle
            .as_ref()
            .and_then(|p| p.law_of_appearance.clone())
            .unwrap_or_default()
            .add_observation(feature_anchor, evidence);
        self.principle = Some(
            self.principle
                .take()
                .unwrap_or_else(|| PlanPrinciple::rational(triad))
                .with_law_of_appearance(law),
        );
        self
    }

    pub fn ends_with_item(&self) -> bool {
        self.steps
            .last()
            .is_some_and(|s| matches!(s, Step::Item(_)))
    }

    pub fn has_item(&self) -> bool {
        self.steps.iter().any(|s| matches!(s, Step::Item(_)))
    }

    pub fn project_item(mut self, item_expr: Expr) -> Self {
        self.steps.push(Step::Item(item_expr));
        self
    }

    pub fn push_step(mut self, step: Step) -> Self {
        self.steps.push(step);
        self
    }

    pub fn filter(self, predicate: Expr) -> Self {
        self.push_step(Step::Filter(predicate))
    }

    pub fn select<I>(self, exprs: I) -> Self
    where
        I: IntoIterator<Item = Expr>,
    {
        self.push_step(Step::Select(exprs.into_iter().collect()))
    }

    /// Keep these columns, named by Feature or source column. The Feature-based
    /// form of [`Plan::select`]: it names what to keep and carries no expression.
    pub fn project<I, S>(self, names: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.push_step(Step::Project(names.into_iter().map(Into::into).collect()))
    }

    /// Keep the rows where the named boolean Feature is true. The Feature-based
    /// form of [`Plan::filter`]: the ground of the selection is a Feature, so it
    /// is named, admitted and recorded like any other.
    pub fn select_where(self, feature: impl Into<String>) -> Self {
        self.push_step(Step::SelectWhere(feature.into()))
    }

    /// Author a row inference; MetaFrame checks its premise and taxonomy before it runs.
    pub fn infer_subsort(
        self,
        premise: impl Into<String>,
        general_sort: impl Into<String>,
        output: impl Into<String>,
    ) -> Self {
        self.push_step(Step::InferSubsort {
            premise: premise.into(),
            general_sort: general_sort.into(),
            output: output.into(),
        })
    }

    /// Resolve authored inferences against judgments supplied by the enclosing Frame.
    /// The Plan owns composition and lowering; the Frame supplies admitted marks
    /// and the Form that gives their sorts meaning. The authored Plan is retained.
    pub(crate) fn resolve_inferences<'a>(
        &self,
        input: &Node,
        reserved: impl IntoIterator<Item = String>,
        mut judgment: impl FnMut(&str) -> Result<(String, String, &'a Taxonomy), String>,
    ) -> Result<(Self, Vec<PlanInference>), (usize, String)> {
        let reserved: std::collections::BTreeSet<String> = reserved.into_iter().collect();
        let input_columns = input.column_names();
        let added = self.added_columns();
        let mut expressions = std::collections::BTreeMap::new();
        let mut records = Vec::new();
        let mut used_outputs = std::collections::BTreeSet::new();
        for (step, authored) in self.steps.iter().enumerate() {
            let Step::InferSubsort {
                premise,
                general_sort,
                output,
            } = authored
            else {
                continue;
            };
            let fail = |reason: String| (step, reason);
            if premise.is_empty() || output.is_empty() || general_sort.is_empty() {
                return Err(fail("premise, sort, and output must be named".to_string()));
            }
            let (attribute, specific_sort, taxonomy) = judgment(premise).map_err(fail)?;
            if !taxonomy
                .subsumes(general_sort, &specific_sort)
                .map_err(|error| fail(error.to_string()))?
            {
                return Err(fail(format!(
                    "`{specific_sort}` is not at or below `{general_sort}` in the Form"
                )));
            }
            if output == premise
                || input_columns.contains(output)
                || reserved.contains(output)
                || added.contains(output)
                || !used_outputs.insert(output.clone())
            {
                return Err(fail(format!(
                    "output `{output}` would overwrite an existing column or Feature"
                )));
            }
            let cases = taxonomy.cases(&specific_sort);
            let matches_specific = cases.iter().fold(lit(false), |any, case| {
                any.or(col(&attribute).eq(lit(case.as_str())))
            });
            let warranted = col(premise).eq(lit(true)).and(matches_specific);
            expressions.insert(
                step,
                when(warranted)
                    .then(lit(true))
                    .otherwise(Expr::Literal(Scalar::null(DataType::Null).into()))
                    .alias(output),
            );
            records.push(PlanInference {
                premise: premise.clone(),
                output: output.clone(),
                attribute,
                specific_sort,
                general_sort: general_sort.clone(),
                taxonomy_fingerprint: taxonomy
                    .fingerprint()
                    .map_err(|error| fail(error.to_string()))?,
            });
        }
        Ok((self.with_inference_expressions(&expressions), records))
    }

    /// Replace only validated inference steps, retaining the authored Plan for persistence.
    fn with_inference_expressions(
        &self,
        expressions: &std::collections::BTreeMap<usize, Expr>,
    ) -> Self {
        let mut resolved = self.clone();
        resolved.steps = self
            .steps
            .iter()
            .enumerate()
            .map(|(index, step)| {
                expressions.get(&index).map_or_else(
                    || step.clone(),
                    |expr| Step::WithColumns(vec![expr.clone()]),
                )
            })
            .collect();
        resolved
    }

    pub fn with_columns<I>(self, exprs: I) -> Self
    where
        I: IntoIterator<Item = Expr>,
    {
        self.push_step(Step::WithColumns(exprs.into_iter().collect()))
    }

    pub fn split(self, split: crate::collections::dataset::DatasetSplit) -> Self {
        self.push_step(Step::Split(split))
    }

    pub fn batch(self, n: usize) -> Self {
        self.push_step(Step::Batch(n))
    }

    pub fn dataop(self, op: DatasetDataOpExpr) -> Self {
        self.push_step(Step::DataOp(op))
    }

    pub fn describe_steps(&self) -> String {
        let mut lines = Vec::new();
        if let Some(name) = self.name() {
            lines.push(format!("plan: {name}"));
        } else {
            lines.push("plan".to_string());
        }

        let src = match &self.source {
            PlanSource::Var(v) => format!("source var({v})"),
            PlanSource::Base(base) => format!("source base({} rows)", base.row_count()),
            PlanSource::Value(ds) => ds
                .name()
                .map(|n| format!("source dataset({n})"))
                .unwrap_or_else(|| "source dataset(<unnamed>)".to_string()),
        };
        lines.push(src);

        for (i, step) in self.steps.iter().enumerate() {
            let s = match step {
                Step::Filter(_) => "filter".to_string(),
                Step::Select(exprs) => format!("select [{} exprs]", exprs.len()),
                Step::WithColumns(exprs) => format!("with_columns [{} exprs]", exprs.len()),
                Step::Item(_) => "item".to_string(),
                Step::Project(names) => format!("project [{}]", names.join(", ")),
                Step::SelectWhere(name) => format!("select_where({name})"),
                Step::InferSubsort {
                    premise,
                    general_sort,
                    output,
                } => format!("infer_subsort({premise} => {general_sort} as {output})"),
                Step::Split(split) => format!("split({split:?})"),
                Step::Batch(n) => format!("batch({n})"),
                Step::DataOp(op) => format!("dataop({})", describe_dataop(op.op())),
            };
            lines.push(format!("  {i}: {s}"));
        }

        lines.join("\n")
    }

    /// Resolve this Plan's source Dataset, limited to the preview rows in
    /// [`EvalMode::Preview`].
    pub(crate) fn source_dataset(
        &self,
        env: &PlanEnv,
        mode: EvalMode,
    ) -> Result<Dataset, PlanError> {
        let ds = match &self.source {
            PlanSource::Var(name) => env
                .get_dataset(name)
                .cloned()
                .ok_or_else(|| PlanError::Message(format!("unbound dataset var: {name}")))?,
            PlanSource::Value(ds) => ds.clone(),
            PlanSource::Base(base) => Dataset::new(base.dataframe().clone()),
        };
        Ok(match mode {
            EvalMode::Preview => ds.head(env.preview_rows()),
            EvalMode::Fit => ds,
        })
    }

    /// Resolve the source computation while retaining a supplied BaseFrame's Path.
    pub(crate) fn source_lazyframe(
        &self,
        source: &Dataset,
        env: &PlanEnv,
        mode: EvalMode,
    ) -> GDSLazyFrame {
        let base = match &self.source {
            PlanSource::Base(base) => Some(base),
            PlanSource::Var(name) => env.get_base(name),
            PlanSource::Value(_) => None,
        };
        let Some(base) = base else {
            return source.lazy();
        };
        let lazy = base.plan().lazy();
        match mode {
            EvalMode::Fit => lazy,
            EvalMode::Preview => lazy.head(Some(env.preview_rows())),
        }
    }

    pub fn eval_dataset(&self, env: &PlanEnv, mode: EvalMode) -> Result<Dataset, PlanError> {
        let mut ds = self.source_dataset(env, mode)?;

        // One lowered Polars plan, one collect: the optimizer sees the whole chain.
        let path = Path::new(self.download(self.source_lazyframe(&ds, env, mode))?);
        let node = path.collect().map_err(GDSFrameError::from)?;
        *ds.table_mut() = node.dataframe().clone();

        Ok(ds)
    }

    fn planned_output_columns(&self) -> Option<Vec<String>> {
        let mut names = self.steps.iter().rev().find_map(|s| match s {
            Step::Select(exprs) => Some(expr_output_names(exprs)),
            Step::Project(names) => Some(names.clone()),
            _ => None,
        })?;
        if names.is_empty() {
            return None;
        }
        let mut seen = std::collections::BTreeSet::new();
        names.retain(|n| seen.insert(n.clone()));
        Some(names)
    }

    pub fn attention_report(&self, env: Option<&PlanEnv>, mode: EvalMode) -> PlanAttentionReport {
        let source = match &self.source {
            PlanSource::Var(name) => serde_json::json!({"var": name}),
            PlanSource::Base(base) => {
                serde_json::json!({"base": true, "rows": base.row_count(), "cols": base.column_names().len()})
            }
            PlanSource::Value(ds) => serde_json::json!({
                "dataset": ds.name().unwrap_or("<unnamed>"),
                "rows": ds.row_count(),
                "cols": ds.column_count(),
            }),
        };

        let mut steps = Vec::with_capacity(self.steps.len());
        let mut batch_hint: Option<usize> = None;
        let mut split_hint: Option<String> = None;

        for (index, step) in self.steps.iter().enumerate() {
            let (op, detail) = match step {
                Step::Filter(expr) => (
                    "filter".to_string(),
                    Some(serde_json::json!({
                        "roots": expr.clone().meta().root_names().into_iter().map(|s| s.to_string()).collect::<Vec<_>>()
                    })),
                ),
                Step::Select(exprs) => (
                    "select".to_string(),
                    Some(serde_json::json!({
                        "expr_count": exprs.len(),
                        "outputs": expr_output_names(exprs),
                    })),
                ),
                Step::WithColumns(exprs) => (
                    "with_columns".to_string(),
                    Some(serde_json::json!({
                        "expr_count": exprs.len(),
                        "outputs": expr_output_names(exprs),
                    })),
                ),
                Step::Item(expr) => (
                    "item".to_string(),
                    Some(serde_json::json!({
                        "column": "item",
                        "roots": expr.clone().meta().root_names().into_iter().map(|s| s.to_string()).collect::<Vec<_>>()
                    })),
                ),
                Step::Project(names) => (
                    "project".to_string(),
                    Some(serde_json::json!({ "columns": names })),
                ),
                Step::SelectWhere(name) => (
                    "select_where".to_string(),
                    Some(serde_json::json!({ "feature": name })),
                ),
                Step::InferSubsort {
                    premise,
                    general_sort,
                    output,
                } => (
                    "infer_subsort".to_string(),
                    Some(
                        serde_json::json!({ "premise": premise, "general_sort": general_sort, "output": output }),
                    ),
                ),
                Step::Split(split) => {
                    split_hint = Some(format!("{split:?}"));
                    (
                        "split".to_string(),
                        Some(serde_json::json!({"value": format!("{split:?}")})),
                    )
                }
                Step::Batch(n) => {
                    batch_hint = Some(*n);
                    ("batch".to_string(), Some(serde_json::json!({"size": n})))
                }
                Step::DataOp(op) => ("dataop".to_string(), Some(dataop_report_detail(op.op()))),
            };
            steps.push(PlanStepReport { index, op, detail });
        }

        let mut observed_columns = None;
        let mut row_count = None;
        let mut column_count = None;
        if let Some(env) = env {
            if let Ok(observed) = self.eval_dataset(env, mode) {
                observed_columns = Some(observed.column_names());
                row_count = Some(observed.row_count());
                column_count = Some(observed.column_count());
            }
        }

        PlanAttentionReport {
            plan_name: self.name.clone(),
            mode: format!("{mode:?}"),
            source,
            steps,
            planned_columns: self.planned_output_columns(),
            observed_columns,
            row_count,
            column_count,
            batch_hint,
            split_hint,
            synthesis: (!self.synthesis.is_empty())
                .then(|| PlanSynthesisReport::from(&self.synthesis)),
            principle: self.principle.as_ref().map(PlanPrincipleReport::from),
        }
    }

    pub fn to_print_envelope(
        &self,
        env: Option<&PlanEnv>,
        mode: EvalMode,
        run_id: Option<String>,
    ) -> PrintEnvelope {
        let report = self.attention_report(env, mode);

        PrintEnvelope::new(
            PrintKind::Ml,
            PrintProvenance {
                source: "gds::collections::dataset::plan".to_string(),
                run_id,
                kernel_version: None,
            },
            serde_json::to_value(report).unwrap_or_else(
                |e| serde_json::json!({"error": format!("failed to serialize plan report: {e}")}),
            ),
        )
    }

    pub fn eval_with_print(
        &self,
        env: &PlanEnv,
        mode: EvalMode,
        run_id: Option<String>,
    ) -> Result<(Dataset, PrintEnvelope), PlanError> {
        let ds = self.eval_dataset(env, mode)?;
        let print = self.to_print_envelope(Some(env), mode, run_id);
        Ok((ds, print))
    }

    pub fn chain(mut self, next: &Plan) -> Self {
        if self.name.is_none() {
            self.name = next.name.clone();
        }

        if self.synthesis.model_anchor.is_none() {
            self.synthesis.model_anchor = next.synthesis.model_anchor.clone();
        }
        if self.synthesis.image_anchor.is_none() {
            self.synthesis.image_anchor = next.synthesis.image_anchor.clone();
        }
        for feature_anchor in &next.synthesis.feature_anchors {
            if !self
                .synthesis
                .feature_anchors
                .iter()
                .any(|existing| existing == feature_anchor)
            {
                self.synthesis.feature_anchors.push(feature_anchor.clone());
            }
        }

        self.principle = self.principle.or_else(|| next.principle.clone());
        self.steps.extend(next.steps.iter().cloned());
        self
    }

    /// The executable tabular body of this Plan, keeping its source, synthesis
    /// and principle. Control-plane steps are dropped here, by name, so a caller
    /// that evaluates a mixed Plan says so instead of relying on a silent skip.
    pub fn tabular(&self) -> Plan {
        let mut plan = self.clone();
        plan.steps.retain(Step::is_tabular_kernel_step);
        plan
    }

    /// Lower every step onto `lf`, refusing control-plane steps.
    ///
    /// This is the strict path used to materialize a Plan: a step the Polars
    /// kernel cannot realize is an error, never a silent no-op.
    pub fn lower(&self, lf: GDSLazyFrame) -> Result<GDSLazyFrame, PlanError> {
        if let Some((index, _)) = self
            .steps
            .iter()
            .enumerate()
            .find(|(_, step)| matches!(step, Step::InferSubsort { .. }))
        {
            return Err(PlanError::Message(format!(
                "plan step {index} (`infer_subsort`) needs a MetaFrame and its Form"
            )));
        }
        if let Some((index, step)) = self
            .steps
            .iter()
            .enumerate()
            .find(|(_, step)| step.is_control_plane_step())
        {
            return Err(PlanError::ControlPlaneStep {
                index,
                step: step.kind_name(),
            });
        }
        Ok(lower_tabular_steps(&self.steps, lf))
    }

    /// Download this resolved MetaFrame Plan onto the Base's corresponding
    /// `GDSPlan`. The returned plan includes the input and every admitted
    /// Feature already present in `lf`, followed by this Plan's operations.
    /// It remains executable and inspectable without collecting the data.
    pub fn download(&self, lf: GDSLazyFrame) -> Result<GDSPlan, PlanError> {
        Ok(self.lower(lf)?.plan())
    }

    /// Lower only the tabular steps onto `lf`.
    ///
    /// Control-plane steps (`split`, `batch`, `dataop`) are authoring hints that
    /// reports and streaming read directly, so this explicit tabular view skips
    /// them. Use [`Plan::lower`] when every step must be realized.
    pub fn apply_to_lazyframe(&self, lf: GDSLazyFrame) -> GDSLazyFrame {
        lower_tabular_steps(&self.steps, lf)
    }

    pub fn to_streaming_transform(
        &self,
    ) -> Box<dyn Fn(GDSLazyFrame) -> GDSLazyFrame + Send + Sync> {
        let steps = self.steps.clone();
        Box::new(move |lf: GDSLazyFrame| lower_tabular_steps(&steps, lf))
    }
}

pub(crate) fn lower_tabular_steps(steps: &[Step], mut lf: GDSLazyFrame) -> GDSLazyFrame {
    for step in steps {
        lf = match step {
            Step::Filter(pred) => lf.filter(pred.clone()),
            Step::Select(exprs) => lf.select_exprs(exprs.clone()),
            Step::WithColumns(exprs) => lf.with_columns_exprs(exprs.clone()),
            Step::Item(item_expr) => lf.with_columns_exprs(vec![item_expr.clone()]),
            Step::Project(names) => lf.select_exprs(names.iter().map(|name| col(name)).collect()),
            Step::SelectWhere(name) => lf.filter(col(name)),
            Step::InferSubsort { .. } => {
                panic!("infer_subsort needs MetaFrame validation before tabular lowering")
            }
            Step::Split(_) | Step::Batch(_) | Step::DataOp(_) => lf,
        };
    }
    lf
}

fn describe_dataop(op: &DatasetDataOp) -> String {
    match op {
        DatasetDataOp::Input { name, .. } => format!("input:{name}"),
        DatasetDataOp::Encode { name, .. } => format!("encode:{name}"),
        DatasetDataOp::Transform { name, .. } => format!("transform:{name}"),
        DatasetDataOp::Decode { name, .. } => format!("decode:{name}"),
        DatasetDataOp::Output { name, .. } => format!("output:{name}"),
    }
}

fn dataop_report_detail(op: &DatasetDataOp) -> JsonValue {
    match op {
        DatasetDataOp::Input { name, detail } => serde_json::json!({
            "kind": "input",
            "name": name,
            "detail": detail,
        }),
        DatasetDataOp::Encode { name, detail } => serde_json::json!({
            "kind": "encode",
            "name": name,
            "detail": detail,
        }),
        DatasetDataOp::Transform { name, detail } => serde_json::json!({
            "kind": "transform",
            "name": name,
            "detail": detail,
        }),
        DatasetDataOp::Decode { name, detail } => serde_json::json!({
            "kind": "decode",
            "name": name,
            "detail": detail,
        }),
        DatasetDataOp::Output { name, detail } => serde_json::json!({
            "kind": "output",
            "name": name,
            "detail": detail,
        }),
    }
}

pub(crate) fn expr_root_names(exprs: &[Expr]) -> Vec<String> {
    exprs
        .iter()
        .flat_map(|expr| expr.clone().meta().root_names())
        .map(|name| name.to_string())
        .collect()
}

pub(crate) fn expr_output_names(exprs: &[Expr]) -> Vec<String> {
    exprs
        .iter()
        .filter_map(|expr| expr.clone().meta().output_name().ok())
        .map(|s| s.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::{col, lit};
    use crate::tbl_def;

    fn numbers() -> Dataset {
        Dataset::new(tbl_def!((id: i64 => [1, 2, 3, 4])).expect("table"))
    }

    #[test]
    fn feature_based_steps_lower_to_the_same_plan_as_their_expression_forms() {
        let features = Plan::from_dataset(numbers())
            .with_columns([(col("id") * lit(2_i64)).alias("double")])
            .with_columns([col("double").gt(lit(2_i64)).alias("big")]);
        let by_expression = features
            .clone()
            .filter(col("big"))
            .select([col("id"), col("double")]);
        let by_name = features.select_where("big").project(["id", "double"]);

        let a = by_expression.lower(numbers().lazy()).expect("lowers");
        let b = by_name.lower(numbers().lazy()).expect("lowers");

        assert_eq!(a.plan().kinds(), b.plan().kinds());
        assert!(a
            .collect()
            .expect("collected")
            .equals(&b.collect().expect("collected")));
    }

    #[test]
    fn a_feature_based_plan_carries_no_raw_expression() {
        let named = Plan::from_dataset(numbers())
            .select_where("big")
            .project(["id"]);
        let raw = Plan::from_dataset(numbers())
            .project(["id"])
            .filter(col("id").gt(lit(1_i64)));

        assert!(named.is_feature_based());
        assert_eq!(named.first_raw_expression_step(), None);
        assert!(!raw.is_feature_based());
        assert_eq!(raw.first_raw_expression_step(), Some((1, "filter")));
    }

    #[test]
    fn feature_based_steps_describe_and_report_their_names() {
        let plan = Plan::from_dataset(numbers())
            .select_where("big")
            .project(["id", "double"]);

        let text = plan.describe_steps();
        let report = plan.attention_report(None, EvalMode::Fit);

        assert!(text.contains("select_where(big)"), "{text}");
        assert!(text.contains("project [id, double]"), "{text}");
        assert_eq!(
            report.planned_columns,
            Some(vec!["id".to_string(), "double".to_string()])
        );
        assert!(plan.first_non_additive_step().is_some());
    }

    #[test]
    fn additive_plans_only_add_columns() {
        let adds = Plan::from_dataset(numbers())
            .with_columns([(col("id") * lit(2_i64)).alias("double")])
            .batch(2);
        let drops_rows = Plan::from_dataset(numbers())
            .with_columns([(col("id") * lit(2_i64)).alias("double")])
            .filter(col("id").gt(lit(1_i64)));
        let drops_columns = Plan::from_dataset(numbers()).select([col("id")]);

        assert!(adds.is_additive());
        assert_eq!(drops_rows.first_non_additive_step(), Some((1, "filter")));
        assert_eq!(drops_columns.first_non_additive_step(), Some((0, "select")));
    }

    #[test]
    fn lowering_lets_polars_optimize_the_whole_plan() {
        let plan = Plan::from_dataset(numbers())
            .with_columns([(col("id") * lit(2_i64)).alias("double")])
            .filter(col("id").gt(lit(1_i64)))
            .select([col("id")]);
        let lf = plan.lower(numbers().lazy()).expect("tabular plan lowers");

        // As authored, the plan computes `double` before anything uses it.
        let authored = lf.clone().explain(false).expect("authored plan");
        assert!(authored.contains("WITH_COLUMNS"), "{authored}");
        assert!(authored.contains("double"), "{authored}");

        // Polars sees the whole chain, so the column nothing selects is never built.
        let optimized = lf.explain(true).expect("optimized plan");
        assert!(!optimized.contains("WITH_COLUMNS"), "{optimized}");
        assert!(!optimized.contains("double"), "{optimized}");
    }

    #[test]
    fn lowered_polars_plan_carries_exactly_the_authored_expressions() {
        let plan = Plan::from_dataset(numbers())
            .with_columns([(col("id") * lit(2_i64)).alias("double")])
            .filter(col("id").gt(lit(1_i64)))
            .select([col("id")]);

        let lowered = plan
            .lower(numbers().lazy())
            .expect("tabular plan lowers")
            .plan();

        let authored: Vec<&Expr> = plan
            .steps()
            .iter()
            .flat_map(|step| match step {
                Step::Filter(expr) | Step::Item(expr) => vec![expr],
                Step::Select(exprs) | Step::WithColumns(exprs) => exprs.iter().collect(),
                Step::Project(_)
                | Step::SelectWhere(_)
                | Step::InferSubsort { .. }
                | Step::Split(_)
                | Step::Batch(_)
                | Step::DataOp(_) => Vec::new(),
            })
            .collect();
        let carried = lowered.exprs();

        // Organon Plan -> Polars plan: nothing added, nothing lost.
        assert_eq!(carried.len(), authored.len());
        for expr in authored {
            assert!(carried.contains(&expr), "lowered plan lost {expr:?}");
        }
        assert_eq!(
            lowered.kinds(),
            ["Select", "Filter", "HStack", "DataFrameScan"]
        );
    }

    #[test]
    fn planned_columns_agree_with_the_schema_polars_resolves() {
        let plan = Plan::from_dataset(numbers())
            .with_columns([(col("id") * lit(2_i64)).alias("double")])
            .select([col("id"), col("double")]);

        let planned = plan
            .attention_report(None, EvalMode::Fit)
            .planned_columns
            .expect("select names its outputs");
        let resolved = plan
            .lower(numbers().lazy())
            .expect("tabular plan lowers")
            .plan()
            .resolved()
            .expect("schema resolves");

        // The report predicts from expression names; Polars resolves from the data.
        let authoritative: Vec<String> = resolved
            .schema()
            .iter_names()
            .map(|name| name.to_string())
            .collect();
        assert_eq!(planned, authoritative);
    }

    #[test]
    fn eval_dataset_lowers_filter_and_select_through_one_plan() {
        let plan = Plan::from_dataset(numbers())
            .filter(col("id").gt(lit(1_i64)))
            .select([col("id")]);

        let out = plan
            .eval_dataset(&PlanEnv::new(), EvalMode::Fit)
            .expect("evaluated");

        assert_eq!(out.table().shape(), (3, 1));
    }

    #[test]
    fn eval_dataset_refuses_control_plane_steps() {
        let plan = Plan::from_dataset(numbers())
            .filter(col("id").gt(lit(1_i64)))
            .batch(2);

        let error = plan
            .eval_dataset(&PlanEnv::new(), EvalMode::Fit)
            .expect_err("batch must not be a silent no-op");

        assert!(matches!(
            error,
            PlanError::ControlPlaneStep {
                index: 1,
                step: "batch"
            }
        ));
    }

    #[test]
    fn tabular_drops_control_plane_steps_so_a_mixed_plan_can_materialize() {
        let plan = Plan::from_dataset(numbers())
            .with_model_anchor("model:numeric")
            .batch(2)
            .filter(col("id").gt(lit(1_i64)));

        let tabular = plan.tabular();

        assert_eq!(tabular.steps().len(), 1);
        assert_eq!(
            tabular.synthesis().model_anchor.as_deref(),
            Some("model:numeric")
        );
        let out = tabular
            .eval_dataset(&PlanEnv::new(), EvalMode::Fit)
            .expect("tabular body materializes");
        assert_eq!(out.table().shape(), (3, 1));
    }

    #[test]
    fn tabular_view_skips_control_plane_steps_explicitly() {
        let plan = Plan::from_dataset(numbers())
            .batch(2)
            .filter(col("id").gt(lit(1_i64)));

        let out = plan
            .apply_to_lazyframe(numbers().lazy())
            .collect()
            .expect("collected");

        assert_eq!(out.height(), 3);
    }

    #[test]
    fn plan_synthesis_unifies_image_and_features() {
        let plan = Plan::from_var("ds")
            .with_model_anchor("model:tagger:v1")
            .with_image_anchor("ontology-image:model:tagger:v1")
            .with_feature_anchor("feature:token")
            .with_feature_anchor("feature:lemma");

        assert!(plan.is_unified_image_feature_plan());
        assert_eq!(
            plan.synthesis().model_anchor.as_deref(),
            Some("model:tagger:v1")
        );
        assert_eq!(plan.synthesis().feature_anchors.len(), 2);
    }

    #[test]
    fn attention_report_includes_synthesis_when_present() {
        let plan = Plan::from_var("ds")
            .with_image_anchor("ontology-image:model:1")
            .with_feature_anchors(["feature:a", "feature:b"]);

        let report = plan.attention_report(None, EvalMode::Preview);
        assert!(report.synthesis.is_some());
        assert!(report.synthesis.expect("synthesis").unified);
    }

    #[test]
    fn mock_law_of_appearance_marks_empirical_transition() {
        let plan = Plan::from_var("ds")
            .with_principle_triad(ConceptTriad::ModelFeaturePlan)
            .with_mock_law_of_appearance(["feature:token", "feature:lemma"]);

        let principle = plan.principle().expect("principle");
        assert!(principle.is_empirical_transition());
        assert_eq!(principle.mode, CognitionMode::Empirical);
    }

    #[test]
    fn attention_report_includes_principle_when_present() {
        let plan = Plan::from_var("ds")
            .with_principle_triad(ConceptTriad::EntityPropertyRelation)
            .with_empirical_observation("feature:cursor-move", "mock-observation:cursor");

        let report = plan.attention_report(None, EvalMode::Preview);
        let principle = report.principle.expect("principle");
        assert_eq!(principle.triad, "entity-property-relation");
        assert!(principle.empirical_transition);
        assert_eq!(principle.observation_count, 1);
    }
}
