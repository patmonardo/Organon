//! Describe the storage backend, format and modifiers of a catalog entry.

use crate::applications::response::{err, ok};
use serde_json::Value;

use super::{catalog_error, CollectionsApplication};
use crate::applications::collections::configs::DatasetCapabilitiesConfig;
use crate::applications::collections::results::CapabilitySummary;
use crate::collections::catalog::CollectionsCatalogDiskEntry;

fn entry_to_summary(dataset_name: &str, entry: &CollectionsCatalogDiskEntry) -> CapabilitySummary {
    let mut storage_modifiers = Vec::new();
    if let Some(compression) = entry.io_policy.compression.as_deref() {
        if !compression.trim().is_empty() {
            storage_modifiers.push(format!("compression:{compression}"));
        }
    }
    if let Some(batch_size) = entry.io_policy.batch_size {
        storage_modifiers.push(format!("batchSize:{batch_size}"));
    }

    CapabilitySummary {
        dataset_name: dataset_name.to_string(),
        backend: format!("{:?}", entry.backend),
        format: format!("{:?}", entry.io_policy.format),
        execution_capabilities: Vec::new(),
        storage_modifiers,
        extensions: entry.extensions.clone(),
    }
}

pub(super) fn handle_capabilities(
    ctx: &CollectionsApplication,
    op: &str,
    cfg: DatasetCapabilitiesConfig,
) -> Value {
    if cfg.dataset_name.trim().is_empty() {
        return err(op, "INVALID_REQUEST", "datasetName missing or empty");
    }

    let catalog_handle = match ctx.dataset_catalog() {
        Ok(v) => v,
        Err(e) => return catalog_error(op, e),
    };
    let catalog = catalog_handle
        .read()
        .expect("dataset catalog read lock poisoned");

    let Some(entry) = catalog.catalog().get(&cfg.dataset_name) else {
        return err(
            op,
            "NOT_FOUND",
            format!("Catalog entry '{}' not found", cfg.dataset_name),
        );
    };

    let summary = entry_to_summary(&cfg.dataset_name, entry);
    match serde_json::to_value(summary) {
        Ok(data) => ok(op, data),
        Err(e) => err(op, "SERIALIZATION_ERROR", e.to_string()),
    }
}
