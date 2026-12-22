use super::CollectionsApplication;
use crate::applications::collections::loaders::PerUserDbDatasetCatalogService;
use crate::core::BasicUser;
use crate::types::graph_store::DatabaseId;
use serde_json::Value;
use std::sync::Arc;

fn tempdir() -> std::path::PathBuf {
    let base = std::env::temp_dir().join(format!(
        "gds-collections-test-{}-{}",
        std::process::id(),
        uuid_like()
    ));
    std::fs::create_dir_all(&base).unwrap();
    base
}

fn uuid_like() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{nanos}")
}

fn execute(svc: &PerUserDbDatasetCatalogService, op: &str, request: &Value) -> Value {
    CollectionsApplication::new(&BasicUser::new("alice"), &DatabaseId::new("db1"), svc)
        .execute(op, request)
}

#[test]
fn list_catalog_is_empty_for_fresh_root() {
    let svc = Arc::new(PerUserDbDatasetCatalogService::with_base_root(tempdir()));
    let request = serde_json::json!({ "op": "datasetListCatalog" });
    let response = execute(&svc, "datasetListCatalog", &request);
    assert_eq!(response.get("ok").and_then(|v| v.as_bool()), Some(true));
    let entries = response
        .get("data")
        .and_then(|v| v.get("entries"))
        .and_then(|v| v.as_array())
        .unwrap();
    assert!(entries.is_empty());
}

#[test]
fn register_table_path_then_list_and_load_roundtrip() {
    let root = tempdir();

    // Seed a tiny parquet file so datasetLoad has something to read.
    use polars::prelude::{DataFrame, NamedFrom, ParquetWriter, Series};
    let mut df = DataFrame::new_infer_height(vec![
        Series::new("id".into(), &[1_i64, 2, 3]).into(),
        Series::new("name".into(), &["a", "b", "c"]).into(),
    ])
    .unwrap();
    let data_path = root.join("alice/db1/widgets.parquet");
    std::fs::create_dir_all(data_path.parent().unwrap()).unwrap();
    let file = std::fs::File::create(&data_path).unwrap();
    ParquetWriter::new(file).finish(&mut df).unwrap();

    let svc = Arc::new(PerUserDbDatasetCatalogService::with_base_root(root));

    // register
    {
        let request = serde_json::json!({
            "op": "datasetRegisterTablePath",
            "datasetName": "widgets",
            "dataPath": "widgets.parquet",
            "format": "parquet"
        });
        let response = execute(&svc, "datasetRegisterTablePath", &request);
        assert_eq!(
            response.get("ok").and_then(|v| v.as_bool()),
            Some(true),
            "register response: {response}"
        );
    }

    // list
    {
        let request = serde_json::json!({ "op": "datasetListCatalog" });
        let response = execute(&svc, "datasetListCatalog", &request);
        let entries = response
            .get("data")
            .and_then(|v| v.get("entries"))
            .and_then(|v| v.as_array())
            .unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(
            entries[0].get("name").and_then(|v| v.as_str()),
            Some("widgets")
        );
        assert_eq!(
            entries[0].get("columnCount").and_then(|v| v.as_u64()),
            Some(2)
        );
    }

    // schema should resolve from the catalog snapshot, not via a dataset fallback.
    {
        let request = serde_json::json!({
            "op": "datasetSchema",
            "datasetName": "widgets"
        });
        let response = execute(&svc, "datasetSchema", &request);
        assert_eq!(
            response.get("ok").and_then(|v| v.as_bool()),
            Some(true),
            "schema response: {response}"
        );
        let data = response.get("data").unwrap();
        assert_eq!(data.get("source").and_then(|v| v.as_str()), Some("catalog"));
    }

    // load
    {
        let request = serde_json::json!({
            "op": "datasetLoad",
            "datasetName": "widgets"
        });
        let response = execute(&svc, "datasetLoad", &request);
        assert_eq!(
            response.get("ok").and_then(|v| v.as_bool()),
            Some(true),
            "load response: {response}"
        );
        let data = response.get("data").unwrap();
        assert_eq!(data.get("rowCount").and_then(|v| v.as_u64()), Some(3));
        assert_eq!(data.get("columnCount").and_then(|v| v.as_u64()), Some(2));
    }
}

#[test]
fn compile_then_materialize_roundtrip() {
    let svc = Arc::new(PerUserDbDatasetCatalogService::with_base_root(tempdir()));

    let gdsl_source = "module demo\nfeature hello : signal\n";

    // compile
    {
        let request = serde_json::json!({
            "op": "datasetCompileGdslSource",
            "compilationName": "demo",
            "gdslSource": gdsl_source
        });
        let response = execute(&svc, "datasetCompileGdslSource", &request);
        assert_eq!(
            response.get("ok").and_then(|v| v.as_bool()),
            Some(true),
            "compile response: {response}"
        );
        let node_count = response
            .get("data")
            .and_then(|v| v.get("nodeCount"))
            .and_then(|v| v.as_u64())
            .unwrap();
        assert!(node_count >= 1);
    }

    // materialize
    {
        let request = serde_json::json!({
            "op": "datasetMaterializeCompilation",
            "baseName": "demo-base",
            "compilationName": "demo"
        });
        let response = execute(&svc, "datasetMaterializeCompilation", &request);
        assert_eq!(
            response.get("ok").and_then(|v| v.as_bool()),
            Some(true),
            "materialize response: {response}"
        );
        let data = response.get("data").unwrap();
        assert_eq!(
            data.get("artifactsDataset").and_then(|v| v.as_str()),
            Some("demo-base.artifacts")
        );
    }
}

/// Shared setup: build an isolated service with a cataloged `widgets`
/// parquet so feature/capability ops can run end-to-end.
fn register_widgets() -> (Arc<PerUserDbDatasetCatalogService>, std::path::PathBuf) {
    let root = tempdir();

    use polars::prelude::{DataFrame, NamedFrom, ParquetWriter, Series};
    let mut df = DataFrame::new_infer_height(vec![
        Series::new("id".into(), &[1_i64, 2, 3, 4, 5]).into(),
        Series::new("name".into(), &["a", "b", "c", "d", "e"]).into(),
    ])
    .unwrap();
    let data_path = root.join("alice/db1/widgets.parquet");
    std::fs::create_dir_all(data_path.parent().unwrap()).unwrap();
    let file = std::fs::File::create(&data_path).unwrap();
    ParquetWriter::new(file).finish(&mut df).unwrap();

    let svc = Arc::new(PerUserDbDatasetCatalogService::with_base_root(root.clone()));

    let request = serde_json::json!({
        "op": "datasetRegisterTablePath",
        "datasetName": "widgets",
        "dataPath": "widgets.parquet",
        "format": "parquet"
    });
    let response = execute(&svc, "datasetRegisterTablePath", &request);
    assert_eq!(response.get("ok").and_then(|v| v.as_bool()), Some(true));

    (svc, root)
}

#[test]
fn eval_feature_identity_returns_summary() {
    let (svc, _root) = register_widgets();

    let request = serde_json::json!({
        "op": "datasetEvalFeature",
        "datasetName": "widgets",
        "featureSpec": { "kind": "identity" },
        "evalMode": "fit",
        "runId": "run-1"
    });
    let response = execute(&svc, "datasetEvalFeature", &request);
    assert_eq!(
        response.get("ok").and_then(|v| v.as_bool()),
        Some(true),
        "eval response: {response}"
    );
    let data = response.get("data").unwrap();
    assert_eq!(data.get("evalMode").and_then(|v| v.as_str()), Some("fit"));
    assert_eq!(data.get("runId").and_then(|v| v.as_str()), Some("run-1"));
    let produced = data.get("producedDataset").unwrap();
    assert_eq!(produced.get("rowCount").and_then(|v| v.as_u64()), Some(5));
    assert_eq!(
        produced.get("columnCount").and_then(|v| v.as_u64()),
        Some(2)
    );
}

#[test]
fn eval_feature_preview_caps_rows() {
    let (svc, _root) = register_widgets();

    let request = serde_json::json!({
        "op": "datasetEvalFeature",
        "datasetName": "widgets",
        "featureSpec": { "kind": "identity" },
        "evalMode": "preview",
        "previewRows": 2
    });
    let response = execute(&svc, "datasetEvalFeature", &request);
    let data = response.get("data").unwrap();
    assert_eq!(
        data.get("producedDataset")
            .and_then(|v| v.get("rowCount"))
            .and_then(|v| v.as_u64()),
        Some(2)
    );
}

#[test]
fn eval_feature_rejects_unknown_kind() {
    let (svc, _root) = register_widgets();

    let request = serde_json::json!({
        "op": "datasetEvalFeature",
        "datasetName": "widgets",
        "featureSpec": { "kind": "bogus" }
    });
    let response = execute(&svc, "datasetEvalFeature", &request);
    assert_eq!(
        response
            .get("error")
            .and_then(|e| e.get("code"))
            .and_then(|v| v.as_str()),
        Some("INVALID_REQUEST")
    );
}

#[test]
fn feature_attention_report_identity_returns_report() {
    let (svc, _root) = register_widgets();

    let request = serde_json::json!({
        "op": "datasetFeatureAttentionReport",
        "datasetName": "widgets",
        "featureSpec": { "kind": "identity" },
        "evalMode": "preview"
    });
    let response = execute(&svc, "datasetFeatureAttentionReport", &request);
    assert_eq!(
        response.get("ok").and_then(|v| v.as_bool()),
        Some(true),
        "attention response: {response}"
    );
    let report = response
        .get("data")
        .and_then(|v| v.get("attentionReport"))
        .unwrap();
    assert!(report.get("source").is_some());
    assert!(report.get("steps").is_some());
}

#[test]
fn capabilities_reports_backend_and_format() {
    let (svc, _root) = register_widgets();

    let request = serde_json::json!({
        "op": "datasetCapabilities",
        "datasetName": "widgets"
    });
    let response = execute(&svc, "datasetCapabilities", &request);
    assert_eq!(
        response.get("ok").and_then(|v| v.as_bool()),
        Some(true),
        "capabilities response: {response}"
    );
    let data = response.get("data").unwrap();
    assert_eq!(
        data.get("datasetName").and_then(|v| v.as_str()),
        Some("widgets")
    );
    assert_eq!(data.get("format").and_then(|v| v.as_str()), Some("Parquet"));
    assert_eq!(data.get("backend").and_then(|v| v.as_str()), Some("Arrow"));
}

#[test]
fn capabilities_not_found_for_missing_dataset() {
    let (svc, _root) = register_widgets();

    let request = serde_json::json!({
        "op": "datasetCapabilities",
        "datasetName": "missing"
    });
    let response = execute(&svc, "datasetCapabilities", &request);
    assert_eq!(
        response
            .get("error")
            .and_then(|e| e.get("code"))
            .and_then(|v| v.as_str()),
        Some("NOT_FOUND")
    );
}

#[test]
fn ingest_table_then_load_roundtrip() {
    let svc = Arc::new(PerUserDbDatasetCatalogService::with_base_root(tempdir()));

    let request = serde_json::json!({
        "op": "datasetIngestTable",
        "datasetName": "inline",
        "format": "parquet",
        "table": [
            { "id": 1, "name": "a" },
            { "id": 2, "name": "b" },
            { "id": 3, "name": "c" }
        ]
    });
    let response = execute(&svc, "datasetIngestTable", &request);
    assert_eq!(
        response.get("ok").and_then(|v| v.as_bool()),
        Some(true),
        "ingest response: {response}"
    );

    // Load it back and verify row/column shape.
    let request = serde_json::json!({
        "op": "datasetLoad",
        "datasetName": "inline"
    });
    let response = execute(&svc, "datasetLoad", &request);
    let data = response.get("data").unwrap();
    assert_eq!(data.get("rowCount").and_then(|v| v.as_u64()), Some(3));
    assert_eq!(data.get("columnCount").and_then(|v| v.as_u64()), Some(2));

    // Evaluate an identity feature over the freshly ingested dataset.
    let request = serde_json::json!({
        "op": "datasetEvalFeature",
        "datasetName": "inline",
        "featureSpec": { "kind": "identity" },
        "evalMode": "fit"
    });
    let response = execute(&svc, "datasetEvalFeature", &request);
    assert_eq!(
        response.get("ok").and_then(|v| v.as_bool()),
        Some(true),
        "eval response: {response}"
    );
    let produced = response
        .get("data")
        .and_then(|v| v.get("producedDataset"))
        .unwrap();
    assert_eq!(produced.get("rowCount").and_then(|v| v.as_u64()), Some(3));
}

#[test]
fn ingest_table_rejects_empty_payload() {
    let svc = Arc::new(PerUserDbDatasetCatalogService::with_base_root(tempdir()));

    let request = serde_json::json!({
        "op": "datasetIngestTable",
        "datasetName": "inline",
        "format": "parquet",
        "table": []
    });
    let response = execute(&svc, "datasetIngestTable", &request);
    assert_eq!(
        response
            .get("error")
            .and_then(|e| e.get("code"))
            .and_then(|v| v.as_str()),
        Some("INVALID_REQUEST")
    );
}

/// Register an inline table for inspection and removal tests.
fn ingest_inline(svc: &Arc<PerUserDbDatasetCatalogService>, name: &str) {
    let request = serde_json::json!({
        "op": "datasetIngestTable",
        "datasetName": name,
        "format": "parquet",
        "table": [
            { "id": 1, "name": "a" },
            { "id": 2, "name": "b" },
            { "id": 3, "name": "c" }
        ]
    });
    let response = execute(svc, "datasetIngestTable", &request);
    assert_eq!(
        response.get("ok").and_then(|v| v.as_bool()),
        Some(true),
        "ingest response: {response}"
    );
}

#[test]
fn schema_returns_fields_from_catalog() {
    let svc = Arc::new(PerUserDbDatasetCatalogService::with_base_root(tempdir()));
    ingest_inline(&svc, "widgets");

    let request = serde_json::json!({
        "op": "datasetSchema",
        "datasetName": "widgets"
    });
    let response = execute(&svc, "datasetSchema", &request);
    assert_eq!(
        response.get("ok").and_then(|v| v.as_bool()),
        Some(true),
        "schema response: {response}"
    );
    let data = response.get("data").unwrap();
    assert_eq!(data.get("source").and_then(|v| v.as_str()), Some("catalog"));
    let fields = data.get("fields").and_then(|v| v.as_array()).unwrap();
    assert_eq!(fields.len(), 2);
    let names: Vec<&str> = fields
        .iter()
        .filter_map(|f| f.get("name").and_then(|v| v.as_str()))
        .collect();
    assert!(names.contains(&"id"));
    assert!(names.contains(&"name"));
}

#[test]
fn schema_not_found_for_missing_dataset() {
    let svc = Arc::new(PerUserDbDatasetCatalogService::with_base_root(tempdir()));

    let request = serde_json::json!({
        "op": "datasetSchema",
        "datasetName": "ghost"
    });
    let response = execute(&svc, "datasetSchema", &request);
    assert_eq!(
        response
            .get("error")
            .and_then(|e| e.get("code"))
            .and_then(|v| v.as_str()),
        Some("NOT_FOUND")
    );
}

#[test]
fn preview_returns_rows_capped_by_limit() {
    let svc = Arc::new(PerUserDbDatasetCatalogService::with_base_root(tempdir()));
    ingest_inline(&svc, "widgets");

    let request = serde_json::json!({
        "op": "datasetPreview",
        "datasetName": "widgets",
        "limit": 2
    });
    let response = execute(&svc, "datasetPreview", &request);
    assert_eq!(
        response.get("ok").and_then(|v| v.as_bool()),
        Some(true),
        "preview response: {response}"
    );
    let data = response.get("data").unwrap();
    assert_eq!(data.get("rowCount").and_then(|v| v.as_u64()), Some(3));
    assert_eq!(data.get("columnCount").and_then(|v| v.as_u64()), Some(2));
    assert_eq!(data.get("limit").and_then(|v| v.as_u64()), Some(2));
    let rows = data.get("rows").and_then(|v| v.as_array()).unwrap();
    assert_eq!(rows.len(), 2);
    // First row should carry both columns.
    let first = rows[0].as_object().unwrap();
    assert!(first.contains_key("id"));
    assert!(first.contains_key("name"));
}

#[test]
fn remove_then_list_no_longer_sees_entry() {
    let svc = Arc::new(PerUserDbDatasetCatalogService::with_base_root(tempdir()));
    ingest_inline(&svc, "widgets");

    // remove
    let request = serde_json::json!({
        "op": "datasetRemove",
        "datasetName": "widgets"
    });
    let response = execute(&svc, "datasetRemove", &request);
    assert_eq!(
        response.get("ok").and_then(|v| v.as_bool()),
        Some(true),
        "remove response: {response}"
    );
    assert_eq!(
        response
            .get("data")
            .and_then(|v| v.get("removed"))
            .and_then(|v| v.as_bool()),
        Some(true)
    );

    // list should now be empty
    let request = serde_json::json!({ "op": "datasetListCatalog" });
    let response = execute(&svc, "datasetListCatalog", &request);
    let entries = response
        .get("data")
        .and_then(|v| v.get("entries"))
        .and_then(|v| v.as_array())
        .unwrap();
    assert!(entries.is_empty(), "entries should be empty: {entries:?}");
}

#[test]
fn remove_missing_dataset_returns_not_found() {
    let svc = Arc::new(PerUserDbDatasetCatalogService::with_base_root(tempdir()));

    let request = serde_json::json!({
        "op": "datasetRemove",
        "datasetName": "ghost"
    });
    let response = execute(&svc, "datasetRemove", &request);
    assert_eq!(
        response
            .get("error")
            .and_then(|e| e.get("code"))
            .and_then(|v| v.as_str()),
        Some("NOT_FOUND")
    );
}
