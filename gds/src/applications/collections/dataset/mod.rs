//! Named Datasets, compilation, Feature evaluation and inspection.
use super::CollectionsApplication;
use crate::applications::response::err;
use crate::collections::catalog::CatalogError;
use serde::de::DeserializeOwned;
use serde_json::Value;

pub mod catalog_applications;
pub mod compilation_applications;
pub mod feature_applications;
pub mod introspection_applications;

#[cfg(test)]
mod tests;

fn catalog_error(op: &str, error: CatalogError) -> Value {
    let code = match &error {
        CatalogError::NotFound(_) => "NOT_FOUND",
        _ => "CATALOG_ERROR",
    };
    err(op, code, error.to_string())
}

struct Request<'a> {
    app: &'a CollectionsApplication<'a>,
    op: &'a str,
    body: &'a Value,
}

impl Request<'_> {
    fn run<C: DeserializeOwned>(
        &self,
        handler: fn(&CollectionsApplication, &str, C) -> Value,
    ) -> Value {
        match C::deserialize(self.body) {
            Ok(config) => handler(self.app, self.op, config),
            Err(error) => err(self.op, "INVALID_REQUEST", error.to_string()),
        }
    }
}

pub(super) fn dispatch(app: &CollectionsApplication, op: &str, body: &Value) -> Value {
    use catalog_applications as catalog;
    use compilation_applications as compilation;
    use feature_applications as feature;
    use introspection_applications as inspection;

    let request = Request { app, op, body };
    match op {
        "datasetListCatalog" => request.run(catalog::handle_list_catalog),
        "datasetRegisterTablePath" => request.run(catalog::handle_register_table_path),
        "datasetIngestTable" => request.run(catalog::handle_ingest_table),
        "datasetLoad" => request.run(catalog::handle_load),
        "datasetSchema" => request.run(catalog::handle_schema),
        "datasetPreview" => request.run(catalog::handle_preview),
        "datasetRemove" => request.run(catalog::handle_remove),
        "datasetCapabilities" => request.run(inspection::handle_capabilities),
        "datasetCompileGdslSource" => request.run(compilation::handle_compile_gdsl_source),
        "datasetMaterializeCompilation" => request.run(compilation::handle_materialize_compilation),
        "datasetEvalFeature" => request.run(feature::handle_eval_feature),
        "datasetFeatureAttentionReport" => request.run(feature::handle_feature_attention_report),
        "datasetCompilePipeline" => err(
            op,
            "UNSUPPORTED_OP",
            "Collections op is scaffolded but not yet implemented.",
        ),
        _ => err(op, "UNSUPPORTED_OP", "Unsupported operation."),
    }
}
