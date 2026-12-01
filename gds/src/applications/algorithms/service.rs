//! The algorithms service: every cataloged algorithm, by name.
//!
//! A request names an algorithm (`op`), a `mode`, the `graphName` of a graph in
//! the caller's catalog, and the algorithm's `config`:
//!
//! ```json
//! {"op": "pagerank", "mode": "stream", "graphName": "g", "config": {"maxIterations": 20}}
//! ```
//!
//! The config is parsed by the algorithm's own spec configuration: camelCase
//! keys, one name per setting, unknown keys refused. The run goes through the
//! Eval catalog, the same entries the Shell runs, and the response echoes the
//! configuration the algorithm used. A mutate run writes its property to a copy
//! of the graph, which replaces the graph in the catalog under its name.
//!
//! `op: "list"` returns every algorithm with the modes the service offers for it.

use std::sync::Arc;

use serde_json::{json, Value};

use crate::projection::eval::algorithm::{
    algorithm, algorithms, ConfigError, ExecutionMode, ExecutorError,
};
use crate::types::catalog::GraphCatalog;

/// The modes the service offers. Write has no database to write to, and Train
/// belongs to the pipelines.
const SERVICE_MODES: &[ExecutionMode] = &[
    ExecutionMode::Stream,
    ExecutionMode::Stats,
    ExecutionMode::MutateNodeProperty,
];

/// Request keys: the transport's (`kind`, `facade`, `op`, `user`, `databaseId`)
/// and the service's (`mode`, `graphName`, `config`).
const REQUEST_KEYS: &[&str] = &[
    "kind",
    "facade",
    "op",
    "user",
    "databaseId",
    "mode",
    "graphName",
    "config",
];

/// Handle one algorithms request against the caller's catalog.
pub fn handle_algorithms(request: &Value, catalog: Arc<dyn GraphCatalog>) -> Value {
    let op = request.get("op").and_then(Value::as_str).unwrap_or("");
    match run(op, request, catalog) {
        Ok(data) => json!({"ok": true, "op": op, "data": data}),
        Err((code, message)) => {
            json!({"ok": false, "op": op, "error": {"code": code, "message": message}})
        }
    }
}

type Failure = (&'static str, String);

fn run(op: &str, request: &Value, catalog: Arc<dyn GraphCatalog>) -> Result<Value, Failure> {
    let fields = request.as_object().ok_or((
        "INVALID_REQUEST",
        "the request must be an object".to_string(),
    ))?;
    if let Some(key) = fields
        .keys()
        .find(|key| !REQUEST_KEYS.contains(&key.as_str()))
    {
        return Err((
            "INVALID_REQUEST",
            format!(
                "unknown request key `{key}`; algorithm settings go in `config`, and the request keys are {}",
                REQUEST_KEYS.join(", ")
            ),
        ));
    }
    if op == "list" {
        return Ok(list());
    }

    let entry = algorithm(op).ok_or_else(|| {
        (
            "UNSUPPORTED_OP",
            format!("no algorithm `{op}`; `list` names them"),
        )
    })?;
    let modes = service_modes(entry.modes());
    let mode_name = fields
        .get("mode")
        .and_then(Value::as_str)
        .ok_or(("INVALID_REQUEST", "missing `mode`".to_string()))?;
    let mode = ExecutionMode::from_name(mode_name)
        .filter(|mode| modes.contains(mode))
        .ok_or_else(|| {
            (
                "UNSUPPORTED_MODE",
                format!(
                    "{op} does not offer mode `{mode_name}`; it offers {}",
                    names(&modes)
                ),
            )
        })?;
    let graph_name = fields
        .get("graphName")
        .and_then(Value::as_str)
        .ok_or(("INVALID_REQUEST", "missing `graphName`".to_string()))?;
    let config = fields.get("config").cloned().unwrap_or_else(|| json!({}));
    if !config.is_object() {
        return Err(("INVALID_CONFIG", "`config` must be an object".to_string()));
    }

    // The configuration is checked before any graph is read.
    entry
        .check(&config)
        .map_err(|error| ("INVALID_CONFIG", config_message(error)))?;
    let configuration = entry
        .parse(&config)
        .map_err(|error| ("INVALID_CONFIG", config_message(error)))?;
    let graph = catalog.get(graph_name).ok_or_else(|| {
        (
            "GRAPH_NOT_FOUND",
            format!("no graph `{graph_name}` in the catalog"),
        )
    })?;

    let run = entry
        .run(&graph, &config, mode)
        .map_err(|error| match error {
            ExecutorError::Config(_) => ("INVALID_CONFIG", config_message(error)),
            _ => ("EXECUTION_FAILED", error.to_string()),
        })?;

    let mut data = json!({
        "algorithm": entry.name(),
        "mode": mode.as_str(),
        "graphName": graph_name,
        "configuration": configuration,
        "result": run.output,
    });
    if let Some(successor) = run.successor {
        catalog.set(graph_name, successor);
        data["mutateProperty"] = config["mutateProperty"].clone();
    }
    Ok(data)
}

/// What is wrong with a configuration, without the layers of error context
/// around it: "unknown field `max_iterations`, expected one of ...".
fn config_message(error: ExecutorError) -> String {
    match error {
        ExecutorError::Config(ConfigError::InvalidValue { message, .. }) => {
            for prefix in ["JSON parsing failed: ", "Validation failed: "] {
                if let Some(rest) = message.strip_prefix(prefix) {
                    return rest.to_string();
                }
            }
            message
        }
        ExecutorError::Config(error) => error.to_string(),
        error => error.to_string(),
    }
}

fn service_modes(declared: &[ExecutionMode]) -> Vec<ExecutionMode> {
    SERVICE_MODES
        .iter()
        .copied()
        .filter(|mode| declared.contains(mode))
        .collect()
}

fn names(modes: &[ExecutionMode]) -> String {
    modes
        .iter()
        .map(|mode| mode.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

fn list() -> Value {
    Value::Array(
        algorithms()
            .iter()
            .map(|entry| {
                json!({
                    "name": entry.name(),
                    "modes": service_modes(entry.modes())
                        .iter()
                        .map(|mode| mode.as_str())
                        .collect::<Vec<_>>(),
                })
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::catalog::InMemoryGraphCatalog;
    use crate::types::graph_store::{DefaultGraphStore, GraphStore};
    use crate::types::random::{RandomGraphConfig, RandomRelationshipConfig};

    fn catalog_with(name: &str, graph: Arc<DefaultGraphStore>) -> Arc<dyn GraphCatalog> {
        let catalog: Arc<dyn GraphCatalog> = Arc::new(InMemoryGraphCatalog::new());
        catalog.set(name, graph);
        catalog
    }

    fn random_graph() -> Arc<DefaultGraphStore> {
        Arc::new(
            DefaultGraphStore::random(&RandomGraphConfig {
                seed: Some(3),
                node_count: 12,
                relationships: vec![RandomRelationshipConfig::new("REL", 0.5)],
                ..RandomGraphConfig::default()
            })
            .unwrap(),
        )
    }

    /// a -> b -> c -> d, projected from Dataset tables, with no weight property.
    fn weightless_chain() -> Arc<DefaultGraphStore> {
        use crate::collections::dataframe::TableBuilder;
        use crate::collections::dataset::base_frame::graph_source::{
            GraphSources, LinkSource, NodeSource,
        };
        use crate::types::graph_store::GraphSnapshotIdentity;

        let names = |values: &[&str]| values.iter().map(|v| (*v).to_owned()).collect::<Vec<_>>();
        let nodes = TableBuilder::new()
            .with_string_column("id", &names(&["a", "b", "c", "d"]))
            .build()
            .unwrap();
        let links = TableBuilder::new()
            .with_string_column("id", &names(&["ab", "bc", "cd"]))
            .with_string_column("source", &names(&["a", "b", "c"]))
            .with_string_column("target", &names(&["b", "c", "d"]))
            .build()
            .unwrap();
        GraphSources::new(
            NodeSource::from_lazy(nodes.lazy()).unwrap(),
            LinkSource::from_lazy(links.lazy()).unwrap(),
        )
        .collect_graph_store(GraphSnapshotIdentity::new("chain", "service", 0))
        .unwrap()
        .store()
    }

    fn request(op: &str, mode: &str, config: Value) -> Value {
        json!({"facade": "algorithms", "op": op, "mode": mode, "graphName": "g", "config": config})
    }

    #[test]
    fn path_algorithms_run_unweighted_on_a_graph_without_weights() {
        let catalog = catalog_with("g", weightless_chain());
        for (op, config) in [
            ("dijkstra", json!({"sourceNode": 0, "targetNodes": [3]})),
            ("yens", json!({"sourceNode": 0, "targetNode": 3})),
            ("bellman_ford", json!({"sourceNode": 0})),
            ("delta_stepping", json!({"sourceNode": 0})),
        ] {
            let response = handle_algorithms(&request(op, "stream", config), Arc::clone(&catalog));
            assert_eq!(response["ok"], true, "{op}: {response}");
            assert!(
                response["data"]["result"].to_string().contains("3.0"),
                "{op}: {response}"
            );
            assert_eq!(response["data"]["configuration"]["sourceNode"], 0, "{op}");
        }
    }

    #[test]
    fn requests_and_configurations_are_strict() {
        let catalog = catalog_with("g", random_graph());
        let code = |request: Value| {
            handle_algorithms(&request, Arc::clone(&catalog))["error"]["code"].clone()
        };

        let mut flat = request("pagerank", "stream", json!({}));
        flat["maxIterations"] = 5.into();
        assert_eq!(code(flat), "INVALID_REQUEST");
        assert_eq!(
            code(request("pagerank", "stream", json!({"max_iterations": 5}))),
            "INVALID_CONFIG"
        );
        assert_eq!(
            code(request("pagerank", "write", json!({}))),
            "UNSUPPORTED_MODE"
        );
        assert_eq!(
            code(request("page_rank", "stream", json!({}))),
            "UNSUPPORTED_OP"
        );
        let mut elsewhere = request("pagerank", "stream", json!({}));
        elsewhere["graphName"] = "missing".into();
        assert_eq!(code(elsewhere), "GRAPH_NOT_FOUND");

        let refused = handle_algorithms(
            &request("pagerank", "stream", json!({"max_iterations": 5})),
            Arc::clone(&catalog),
        );
        let message = refused["error"]["message"].as_str().unwrap();
        assert!(
            message.starts_with("unknown field `max_iterations`"),
            "{message}"
        );

        let response = handle_algorithms(
            &request("pagerank", "stream", json!({"maxIterations": 5})),
            Arc::clone(&catalog),
        );
        assert_eq!(response["ok"], true, "{response}");
        assert_eq!(response["data"]["configuration"]["maxIterations"], 5);
    }

    #[test]
    fn mutate_replaces_the_graph_in_the_catalog() {
        let graph = random_graph();
        let catalog = catalog_with("g", Arc::clone(&graph));

        let response = handle_algorithms(
            &request("wcc", "mutate", json!({"mutateProperty": "component"})),
            Arc::clone(&catalog),
        );

        assert_eq!(response["ok"], true, "{response}");
        assert_eq!(response["data"]["mutateProperty"], "component");
        assert!(catalog.get("g").unwrap().has_node_property("component"));
        assert!(!graph.has_node_property("component"));
    }

    #[test]
    fn list_names_every_cataloged_algorithm_with_its_modes() {
        let response = handle_algorithms(
            &json!({"op": "list"}),
            Arc::new(InMemoryGraphCatalog::new()),
        );
        let listed = response["data"].as_array().unwrap();
        assert_eq!(listed.len(), algorithms().len());
        let pagerank = listed
            .iter()
            .find(|entry| entry["name"] == "pagerank")
            .unwrap();
        assert_eq!(pagerank["modes"], json!(["stream", "stats", "mutate"]));
        assert!(listed
            .iter()
            .all(|entry| !entry["modes"].to_string().contains("write")));
    }
}
