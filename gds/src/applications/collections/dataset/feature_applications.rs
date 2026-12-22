//! Evaluate the identity Feature on a named Dataset and report its attention.

use crate::applications::response::{err, ok};
use serde_json::Value;

use super::{catalog_error, CollectionsApplication};
use crate::applications::collections::configs::{
    DatasetEvalFeatureConfig, DatasetFeatureAttentionReportConfig, FeatureSpec,
};
use crate::applications::collections::results::{
    AttentionReportSummary, DatasetSummary, EvalSummary,
};
use crate::collections::dataset::feature::Feature;
use crate::collections::dataset::plan::{EvalMode, Plan, PlanEnv, PlanSource};

fn parse_eval_mode(op: &str, raw: Option<&str>) -> Result<EvalMode, Value> {
    let Some(value) = raw else {
        return Ok(EvalMode::Preview);
    };
    match value.trim().to_ascii_lowercase().as_str() {
        "" | "preview" => Ok(EvalMode::Preview),
        "fit" => Ok(EvalMode::Fit),
        other => Err(err(
            op,
            "INVALID_REQUEST",
            format!("Unsupported evalMode '{other}'"),
        )),
    }
}

/// Build a `Feature` from the inline `FeatureSpec` grammar.
///
/// The source is supplied by the caller when this Feature is evaluated.
fn feature_from_spec(op: &str, spec: &FeatureSpec) -> Result<Feature, Value> {
    match spec.kind.as_str() {
        "identity" => {
            let mut feature = Feature::empty();
            if let Some(name) = &spec.name {
                feature = feature.named(name.clone());
            }
            Ok(feature)
        }
        other => Err(err(
            op,
            "INVALID_REQUEST",
            format!(
                "Unsupported featureSpec.kind '{other}'; only 'identity' is supported in this release"
            ),
        )),
    }
}

fn load_bound_env(
    op: &str,
    ctx: &CollectionsApplication,
    dataset_name: &str,
    preview_rows: Option<usize>,
) -> Result<PlanEnv, Value> {
    if dataset_name.trim().is_empty() {
        return Err(err(op, "INVALID_REQUEST", "datasetName missing or empty"));
    }

    let catalog_handle = ctx.dataset_catalog().map_err(|e| catalog_error(op, e))?;
    let catalog = catalog_handle
        .read()
        .expect("dataset catalog read lock poisoned");

    let dataset = catalog
        .load_table(dataset_name)
        .map_err(|e| catalog_error(op, e))?;

    let mut env = PlanEnv::new().bind_dataset(dataset_name.to_string(), dataset);
    if let Some(n) = preview_rows {
        env = env.with_preview_rows(n);
    }
    Ok(env)
}

fn eval_mode_label(mode: EvalMode) -> &'static str {
    match mode {
        EvalMode::Preview => "preview",
        EvalMode::Fit => "fit",
    }
}

pub(super) fn handle_eval_feature(
    ctx: &CollectionsApplication,
    op: &str,
    cfg: DatasetEvalFeatureConfig,
) -> Value {
    let mode = match parse_eval_mode(op, cfg.eval_mode.as_deref()) {
        Ok(v) => v,
        Err(e) => return e,
    };

    let env = match load_bound_env(op, ctx, &cfg.dataset_name, cfg.preview_rows) {
        Ok(v) => v,
        Err(e) => return e,
    };

    let feature = match feature_from_spec(op, &cfg.feature_spec) {
        Ok(v) => v,
        Err(e) => return e,
    };

    let plan = Plan::from_feature(PlanSource::var(&cfg.dataset_name), &feature);
    let produced = match plan.eval_dataset(&env, mode) {
        Ok(d) => d,
        Err(e) => return err(op, "EVAL_ERROR", e.to_string()),
    };

    let summary = EvalSummary {
        dataset_name: cfg.dataset_name,
        produced_dataset: DatasetSummary {
            name: produced
                .name()
                .map(str::to_string)
                .unwrap_or_else(|| "<unnamed>".to_string()),
            row_count: Some(produced.row_count() as u64),
            column_count: Some(produced.column_count()),
        },
        eval_mode: eval_mode_label(mode).to_string(),
        run_id: cfg.run_id,
    };

    match serde_json::to_value(summary) {
        Ok(data) => ok(op, data),
        Err(e) => err(op, "SERIALIZATION_ERROR", e.to_string()),
    }
}

pub(super) fn handle_feature_attention_report(
    ctx: &CollectionsApplication,
    op: &str,
    cfg: DatasetFeatureAttentionReportConfig,
) -> Value {
    let mode = match parse_eval_mode(op, cfg.eval_mode.as_deref()) {
        Ok(v) => v,
        Err(e) => return e,
    };

    let env = match load_bound_env(op, ctx, &cfg.dataset_name, cfg.preview_rows) {
        Ok(v) => v,
        Err(e) => return e,
    };

    let feature = match feature_from_spec(op, &cfg.feature_spec) {
        Ok(v) => v,
        Err(e) => return e,
    };

    let plan = Plan::from_feature(PlanSource::var(&cfg.dataset_name), &feature);
    let report = plan.attention_report(Some(&env), mode);
    let report_value = match serde_json::to_value(report) {
        Ok(v) => v,
        Err(e) => return err(op, "SERIALIZATION_ERROR", e.to_string()),
    };

    let summary = AttentionReportSummary {
        dataset_name: cfg.dataset_name,
        eval_mode: eval_mode_label(mode).to_string(),
        attention_report: report_value,
    };

    match serde_json::to_value(summary) {
        Ok(data) => ok(op, data),
        Err(e) => err(op, "SERIALIZATION_ERROR", e.to_string()),
    }
}
