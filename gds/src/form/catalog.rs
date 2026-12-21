//! A live Form Catalog binds an owner to the providers used for preparation
//! and execution. Only the read-only snapshot crosses the transport boundary.

pub(crate) mod record;

use std::sync::Arc;

use super::FormServer;
use crate::collections::dataset::core::catalog::{
    dataset_file_status, frame_components, DatasetCatalogSlot, DatasetFileStatus, DatasetSource,
};
use crate::collections::dataset::core::frame::FrameSchema;
use crate::collections::graphframe::SharedGraphStore;
use crate::procedures::pipelines::{catalog::GmlCatalog, LocalPipelinesProcedureFacade};
use crate::projection::eval::algorithm::algorithm;
use crate::shell::ShellEvaluator;
use crate::shell::{ShellComponent, ShellComponentKind};
use crate::types::catalog::GraphCatalog;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// A cheap handle to one Agent's catalog in a selected database.
/// Clones share registrations. A snapshot contains descriptions only.
#[derive(Clone)]
pub struct FormCatalog {
    owner: String,
    graphs: Arc<dyn GraphCatalog>,
    gml: GmlCatalog,
    datasets: DatasetCatalogSlot,
}

impl FormCatalog {
    pub(crate) fn new(
        owner: &str,
        graphs: Arc<dyn GraphCatalog>,
        gml: GmlCatalog,
        datasets: DatasetCatalogSlot,
    ) -> Self {
        Self {
            owner: owner.to_owned(),
            graphs,
            gml,
            datasets,
        }
    }

    /// Preserve the stores used by native FormServer and procedure clients.
    pub(super) fn native(owner: &str, graphs: Arc<dyn GraphCatalog>) -> Self {
        Self::new(
            owner,
            graphs,
            GmlCatalog::shared(),
            DatasetCatalogSlot::default(),
        )
    }

    pub fn owner(&self) -> &str {
        &self.owner
    }

    pub fn graphs(&self) -> Arc<dyn GraphCatalog> {
        self.graphs.clone()
    }

    pub fn pipelines(&self) -> LocalPipelinesProcedureFacade {
        self.gml.procedures(&self.owner, self.graphs())
    }

    pub fn snapshot(&self) -> FormCatalogSnapshot {
        FormCatalogSnapshot::collect(&self.owner, self.graphs.as_ref(), &self.gml, &self.datasets)
    }

    pub(super) fn shell(&self) -> ShellEvaluator {
        ShellEvaluator::with_stores(
            self.owner(),
            self.gml.recipes.clone(),
            self.gml.models.clone(),
        )
    }

    pub fn publish_graph(&self, name: &str, store: SharedGraphStore) {
        self.graphs.set(name, store);
    }
}

/// Preparation also accepts a borrowed graph provider from low-level Rust callers.
pub(super) fn bind_graph(
    graphs: &dyn GraphCatalog,
    name: &str,
) -> Result<SharedGraphStore, String> {
    graphs
        .get(name)
        .ok_or_else(|| format!("graph `{name}` was not found for FormVM"))
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormCatalogSnapshot {
    version: u8,
    dataset_source: DatasetSource,
    entries: Vec<Entry>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Entry {
    name: String,
    #[serde(flatten)]
    definition: Definition,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum Definition {
    Operation {
        operator: String,
        kind: String,
        intension: Option<String>,
        modes: Vec<String>,
        // Only populated when the algorithm accepts an empty settings object.
        defaults: Option<Value>,
    },
    Component {
        frame: String,
        tables: Vec<ObjectTable>,
        object_index: Option<String>,
    },
    Graph {
        node_count: u64,
        relationship_count: u64,
    },
    Dataset {
        format: String,
        column_count: Option<usize>,
        file_status: DatasetFileStatus,
    },
    Recipe {
        family: String,
    },
    Model {
        family: String,
    },
}

#[derive(Debug, Serialize, Deserialize)]
struct ObjectTable {
    name: String,
    optional: bool,
    open: bool,
    columns: Vec<(String, String)>,
}

fn table(schema: FrameSchema, optional: bool) -> ObjectTable {
    ObjectTable {
        name: schema.name().to_owned(),
        optional,
        open: schema.is_open(),
        columns: schema
            .columns()
            .iter()
            .map(|(name, dtype)| (name.clone(), dtype.to_string()))
            .collect(),
    }
}

/// Shell Components use `shell.<name>`. Preserve the earlier Procedure spelling
/// for GML and already published host-bound Oculus workflows.
pub fn form_pipeline_component(operator: &str) -> Option<ShellComponent> {
    let name = operator
        .strip_prefix("shell.")
        .or_else(|| operator.strip_prefix("procedure."))?;
    ShellComponent::named(name).filter(|component| {
        component.kind() == ShellComponentKind::Pipeline
            && (operator.starts_with("shell.")
                || (!name.starts_with("analytics.") && component.graph_workflow().is_none()))
    })
}

/// Whether an operator becomes a Shell call: algorithm operators and
/// registered Shell pipeline operators do.
pub fn is_runnable_operator(service: &str, operator: &str) -> bool {
    service == "form.algorithms" || form_pipeline_component(operator).is_some()
}

/// Selected ApplicationForms can qualify an algorithm with a family.
pub(crate) fn algorithm_alias(pattern: &str) -> Option<&str> {
    if let Some(path) = pattern.strip_prefix("applications.algorithms.") {
        return path.rsplit('.').next().filter(|name| !name.is_empty());
    }
    for prefix in ["algo.", "algorithm."] {
        if let Some(name) = pattern.strip_prefix(prefix) {
            return (!name.is_empty()).then_some(name);
        }
    }
    (!pattern.is_empty() && !pattern.contains('.')).then_some(pattern)
}

/// The Shell Component name an operator lowers to.
pub fn operator_component(operator: &str) -> String {
    if let Some(component) = form_pipeline_component(operator) {
        return component.name().to_string();
    }
    algorithm_alias(operator).unwrap_or(operator).to_owned()
}

/// Resolve the same public names and compatibility spellings that the
/// linker and judgment use. Dataset-only operators have no Shell call.
pub(crate) fn resolve_operation(
    service: &str,
    operator: &str,
) -> Result<Option<ShellComponent>, String> {
    if service == "form.algorithms" {
        let name = operator_component(operator);
        return ShellComponent::named(&name)
            .filter(|component| component.kind() == ShellComponentKind::Algorithm)
            .map(Some)
            .ok_or_else(|| format!("Unsupported algorithm operator `{operator}`"));
    }
    let component = form_pipeline_component(operator);
    if component.is_none()
        && [
            "shell.analytics.",
            "procedure.analytics.",
            "shell.oculus.",
            "procedure.oculus.",
        ]
        .iter()
        .any(|prefix| operator.starts_with(prefix))
    {
        return Err(format!("Unsupported Analytics operator `{operator}`. Use a registered shell.analytics Component."));
    }
    if component.is_none() && (operator.starts_with("shell.") || operator.starts_with("procedure."))
    {
        return Err(format!("Unsupported Shell operator `{operator}`"));
    }
    Ok(component)
}

fn operation(call: ShellComponent) -> Entry {
    let name = call.canonical_name();
    let (prefix, defaults) = match call.kind() {
        ShellComponentKind::Algorithm => (
            "algo",
            algorithm(name).and_then(|a| a.parse(&json!({})).ok()),
        ),
        ShellComponentKind::Pipeline => ("shell", None),
    };
    Entry {
        name: name.to_owned(),
        definition: Definition::Operation {
            operator: format!("{prefix}.{name}"),
            kind: call.kind().as_str().to_owned(),
            intension: call.intension().map(|i| i.as_str().to_owned()),
            modes: call
                .modes()
                .iter()
                .map(|mode| mode.as_str().to_owned())
                .collect(),
            defaults,
        },
    }
}

impl FormServer {
    /// Inspect a native graph provider together with the native GML stores.
    pub fn catalog(&self, username: &str, graphs: &dyn GraphCatalog) -> FormCatalogSnapshot {
        FormCatalogSnapshot::collect(
            username,
            graphs,
            &GmlCatalog::shared(),
            &DatasetCatalogSlot::default(),
        )
    }
}

impl FormCatalogSnapshot {
    fn collect(
        username: &str,
        graphs: &dyn GraphCatalog,
        gml: &GmlCatalog,
        datasets: &DatasetCatalogSlot,
    ) -> Self {
        let mut entries: Vec<_> = ShellComponent::all().into_iter().map(operation).collect();
        entries.extend(graphs.list(None, false).into_iter().map(|g| Entry {
            name: g.name,
            definition: Definition::Graph {
                node_count: g.node_count,
                relationship_count: g.relationship_count,
            },
        }));
        entries.extend(
            gml.recipes
                .get_all_pipelines(username)
                .into_iter()
                .map(|recipe| Entry {
                    name: recipe.pipeline_name().to_owned(),
                    definition: Definition::Recipe {
                        family: recipe.pipeline_type().to_owned(),
                    },
                }),
        );
        entries.extend(
            gml.models
                .model_names(username)
                .into_iter()
                .map(|(family, name)| Entry {
                    name,
                    definition: Definition::Model {
                        family: family.to_owned(),
                    },
                }),
        );
        let dataset_source = datasets.inspect(|catalog| {
            entries.extend(catalog.list().iter().map(|entry| Entry {
                name: entry.name.clone(),
                definition: Definition::Dataset {
                    format: format!("{:?}", entry.io_policy.format),
                    column_count: entry.schema.as_ref().map(|schema| schema.fields.len()),
                    file_status: dataset_file_status(catalog.root(), entry.data_path.as_ref()),
                },
            }));
        });
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        // Preserve the three triads in Frame order, including in filtered views.
        entries.extend(frame_components().into_iter().map(|component| {
            Entry {
                name: component.name.to_owned(),
                definition: Definition::Component {
                    frame: component.frame.to_owned(),
                    tables: component
                        .required
                        .into_iter()
                        .map(|s| table(s, false))
                        .chain(component.optional.into_iter().map(|s| table(s, true)))
                        .collect(),
                    object_index: component.object_index.map(str::to_owned),
                },
            }
        }));
        Self {
            version: 1,
            dataset_source,
            entries,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::applications::services::ApplicationServer;
    use crate::collections::dataset::{core::frame::ConceptDriver, plan::PlanFrames};
    use crate::form::{form_pipeline_component, operator_component};
    use std::collections::BTreeSet;

    #[test]
    fn form_catalog_reports_the_registered_commands_and_driver_schemas_without_a_job() {
        let server = ApplicationServer::new();
        let request = json!({"facade":"form_eval", "op":"catalog",
            "user":{"username":"catalog-review"}, "databaseId":"catalog-review"});
        let result = server.dispatch(&request);
        assert_eq!(result["ok"], true, "{result}");
        assert_eq!(result, server.dispatch(&request));
        assert!(server.task_daemon().jobs().is_empty());
        let data = &result["data"];
        assert_eq!(data["version"], 1);
        let entries = data["entries"].as_array().unwrap();
        let mut operations = BTreeSet::new();
        for item in entries.iter().filter(|item| item["type"] == "operation") {
            let name = item["name"].as_str().unwrap();
            let op = item["operator"].as_str().unwrap();
            assert!(operations.insert(name));
            assert_eq!(operator_component(op), name);
            let service = if item["kind"] == "pipeline" {
                "form.shell"
            } else {
                "form.algorithms"
            };
            assert_eq!(
                resolve_operation(service, op)
                    .unwrap()
                    .unwrap()
                    .canonical_name(),
                name
            );
            if item["kind"] == "pipeline" {
                assert_eq!(form_pipeline_component(op).unwrap().canonical_name(), name);
            }
        }
        assert_eq!(
            operations,
            ShellComponent::all().iter().map(|c| c.name()).collect()
        );
        let find = |name: &str| entries.iter().find(|item| item["name"] == name).unwrap();
        assert_eq!(find("pagerank")["defaults"]["maxIterations"], 20);
        assert_eq!(find("wcc")["operator"], "algo.wcc");
        assert_eq!(find("analytics.gql")["intension"], "analytic");
        assert_eq!(find("node_classification.train")["intension"], "synthetic");
        assert_eq!(find("node")["tables"][0]["open"], true);
        assert_eq!(find("feature")["frame"], "MetaFrame");
        assert_eq!(
            find("plan")["tables"].as_array().unwrap().len(),
            PlanFrames::schemas().len()
        );
        assert_eq!(
            entries
                .iter()
                .filter(|item| item["type"] == "component")
                .count(),
            9
        );
    }
}
