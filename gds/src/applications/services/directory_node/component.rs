//! Read-only projections for Pinakes. Addresses name declared tables, never files.
use super::error;
use crate::collections::{
    dataframe::pl::AnyValue,
    dataset::{
        base_frame::api::{Link, Node, Path},
        core::{idea::FrameIdea, ComponentTable, ConceptDriver, FrameFolder},
        corpus::CorpusFrames,
        feature::FeatureFrames,
        language::LanguageFrames,
        logic::LogicFrames,
        model::ModelFrames,
        plan::PlanFrames,
    },
};
use serde_json::{json, Value};

const PAGE_SIZE: usize = 20;

pub(super) fn inspect(
    folder: &FrameFolder,
    path: &str,
    view: &str,
    offset: u32,
) -> napi::Result<Value> {
    let parts = path.split('/').collect::<Vec<_>>();
    let ["", "schemas", frame, component, table] = parts.as_slice() else {
        return Err(error("Expected a Component table path"));
    };
    let address = Address {
        folder,
        frame,
        table,
        view,
        offset: offset as usize,
    };
    match *component {
        Node::COMPONENT => address.read::<Node>(|o| json!({
            "rows": o.row_count(), "columns": o.column_names()
        })),
        Link::COMPONENT => address.read::<Link>(|o| json!({
            "stored_links": o.column().map(|c| c.len()), "computation_loaded": true
        })),
        Path::COMPONENT => address.read::<Path>(|o| json!({
            "graph_sources_bound": o.graph_sources().is_some(),
            "patterns": o.patterns().patterns().len(), "walks": o.walks().len()
        })),
        ModelFrames::COMPONENT => address.read::<ModelFrames>(|o| json!({
            "models": o.models.len(),
            "model_ids": o.models.iter().map(|m| &m.spec.id.0).collect::<Vec<_>>(),
            "feature_links": o.models.iter().map(|m| m.features.len()).sum::<usize>()
        })),
        FeatureFrames::COMPONENT => address.read::<FeatureFrames>(|o| json!({
            "features": o.features.len(), "refusals": o.refusals().len(),
            "marks": o.features.iter().filter(|f| f.featstruct.is_some()).count()
        })),
        PlanFrames::COMPONENT => address.read::<PlanFrames>(|o| json!({
            "plans": o.plans.len(),
            "plan_ids": o.plans.iter().map(|p| &p.id).collect::<Vec<_>>(),
            "steps": o.plans.iter().map(|p| p.steps.len()).sum::<usize>(),
            "unrestorable_steps": o.plans.iter().map(|p| p.unrestorable().len()).sum::<usize>()
        })),
        CorpusFrames::COMPONENT => address.read::<CorpusFrames>(|o| json!({
            "documents": o.corpus.document_count(), "layer_forms": o.layers.len(),
            "corpus_id": o.corpus.spec().id,
            "subject": o.corpus.spec().subject,
            "scope": o.corpus.spec().scope
        })),
        LanguageFrames::COMPONENT => address.read::<LanguageFrames>(|o| json!({
            "structures": o.structures().len(), "modules": o.modules().len(), "first_module": o.modules().first().map(|m| m.id())
        })),
        LogicFrames::COMPONENT => address.read::<LogicFrames>(|o| json!({
            "logic_id": o.spec.id(), "theory_id": o.theory_id(),
            "corpus_id": o.spec.corpus_id(),
            "admitted_modules": o.admitted.len(), "refused_modules": o.refused.len(),
            "formulas": o.formulas.len(), "proof_attempts": o.proofs.len(),
            "recorded_proofs": o.proofs.iter().filter(|p| p.proved).count()
        })),
        _ => Err(error("Unknown Component")),
    }
}

struct Address<'a> {
    folder: &'a FrameFolder,
    frame: &'a str,
    table: &'a str,
    view: &'a str,
    offset: usize,
}

impl Address<'_> {
    fn read<D: ConceptDriver>(&self, describe: impl FnOnce(&D) -> Value) -> napi::Result<Value> {
        if FrameIdea::of::<D>().map(|f| f.name) != Some(self.frame) {
            return Err(error("Wrong Frame for this Component"));
        }
        if self.view == "object" {
            if !D::schemas()
                .iter()
                .chain(&D::optional_schemas())
                .any(|s| s.name() == self.table)
            {
                return Err(error("Unknown Component table"));
            }
            return Ok(match self.folder.collect_optional::<D>().map_err(error)? {
                None => json!({"state": "absent"}),
                Some(object) => {
                    json!({"state": "object", "component": D::COMPONENT, "facts": describe(&object)})
                }
            });
        }
        // An open schema can have extra saved columns. Request a zero-row
        // slice for their names and dtypes, even for whole-document text.
        let limit = match self.view {
            "schema" => 0,
            "data" => PAGE_SIZE,
            _ => return Err(error("Unknown Component view")),
        };
        match self
            .folder
            .table_page::<D>(self.table, self.offset, limit)
            .map_err(error)?
        {
            ComponentTable::AbsentComponent => Ok(json!({"state": "absent"})),
            ComponentTable::OmittedOptionalTable => Ok(json!({"state": "omitted"})),
            ComponentTable::Page { total, base } => {
                let columns = base.dataframe().dataframe().columns();
                let headers: Vec<_> = columns
                    .iter()
                    .map(|c| json!({"name": c.name().as_str(), "dtype": c.dtype().to_string()}))
                    .collect();
                if self.view == "schema" {
                    return Ok(json!({"state": "schema", "component": D::COMPONENT,
                        "table": self.table, "columns": headers}));
                }
                let rows: Vec<_> = (0..base.row_count())
                    .map(|i| {
                        columns
                            .iter()
                            .map(|c| c.get(i).map(cell).map_err(error))
                            .collect::<napi::Result<Vec<_>>>()
                    })
                    .collect::<napi::Result<_>>()?;
                Ok(
                    json!({"state":"data", "component": D::COMPONENT, "table": self.table,
                    "offset": self.offset, "total": total, "limit": PAGE_SIZE,
                    "columns": headers, "rows": rows}),
                )
            }
        }
    }
}

// Preserve integer text across the JS boundary. Never send an executable plan.
fn cell(value: AnyValue<'_>) -> Option<String> {
    Some(match value {
        AnyValue::Null => return None,
        AnyValue::String(s) => s.to_owned(),
        AnyValue::StringOwned(s) => s.to_string(),
        AnyValue::Binary(bytes) => format!("{} bytes", bytes.len()),
        AnyValue::BinaryOwned(bytes) => format!("{} bytes", bytes.len()),
        AnyValue::Int64(v) => v.to_string(),
        AnyValue::UInt64(v) => v.to_string(),
        AnyValue::Float64(v) => v.to_string(),
        other => other.to_string(),
    })
}
