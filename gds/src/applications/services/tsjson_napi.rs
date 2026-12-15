use crate::applications::form::capability_source::FormCapabilitySource;
use crate::applications::form::capability_source::InMemoryDatasetCapabilitySource;
use crate::applications::form::evidence;
use crate::applications::form::program_gateway;
use crate::applications::form::service_registry;
use crate::applications::services::graph_store_dispatch;
use crate::applications::services::tsjson_support::{err, ok, parse_facade_context};
use crate::core::User;
use crate::form::{FormRequest, FormServer};
use crate::projection::eval::algorithm::ExecutionMode;
use crate::task::TaskDaemon;
use crate::types::graph_store::GraphStore;
use serde_json::Value;
use std::collections::HashMap;

fn handle_graph_store(request: &serde_json::Value) -> serde_json::Value {
    let ctx = match parse_facade_context(request) {
        Ok(v) => v,
        Err(e) => return e,
    };
    graph_store_dispatch::handle_graph_store(request, &ctx)
}

fn handle_graph_store_catalog(request: &serde_json::Value) -> serde_json::Value {
    let ctx = match parse_facade_context(request) {
        Ok(v) => v,
        Err(e) => return e,
    };

    super::applications_dispatch::handle_graph_store_catalog(
        request,
        &ctx.user,
        &ctx.db,
        ctx.catalog,
    )
}

fn parse_op_inputs(request: &Value) -> HashMap<String, Value> {
    request
        .get("opInputs")
        .or_else(|| request.get("op_inputs"))
        .and_then(Value::as_object)
        .map(|obj| {
            obj.iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<HashMap<_, _>>()
        })
        .unwrap_or_default()
}

fn parse_execution_mode(request: &Value) -> ExecutionMode {
    match request
        .get("mode")
        .and_then(Value::as_str)
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("stats") => ExecutionMode::Stats,
        Some("train") => ExecutionMode::Train,
        Some("write") => ExecutionMode::WriteNodeProperty,
        Some("mutate") => ExecutionMode::MutateNodeProperty,
        _ => ExecutionMode::Stream,
    }
}

fn parse_form_eval_hook_artifacts(request: &Value) -> Result<Value, String> {
    let Some(artifacts) = request.get("artifacts") else {
        return Ok(serde_json::json!({
            "enabled": false,
            "validated": false,
        }));
    };

    let artifact_obj = artifacts
        .as_object()
        .ok_or_else(|| "artifacts must be an object when provided".to_string())?;

    let mut validated = false;
    let mut hook_payload = serde_json::Map::new();

    if let Some(store_contract) = artifact_obj.get("storeContract") {
        let store_obj = store_contract
            .as_object()
            .ok_or_else(|| "artifacts.storeContract must be an object".to_string())?;
        if !(store_obj.contains_key("formCatalog")
            && store_obj.contains_key("factStore")
            && store_obj.contains_key("knowledgeStore"))
        {
            return Err(
                "artifacts.storeContract must contain formCatalog, factStore, and knowledgeStore"
                    .to_string(),
            );
        }

        if let Some(fact_store) = store_obj.get("factStore") {
            let fact_store_obj = fact_store
                .as_object()
                .ok_or_else(|| "artifacts.storeContract.factStore must be an object".to_string())?;

            if let Some(data_access) = fact_store_obj.get("dataAccess") {
                let data_access_obj = data_access.as_object().ok_or_else(|| {
                    "artifacts.storeContract.factStore.dataAccess must be an object".to_string()
                })?;

                let polars = data_access_obj
                    .get("polars")
                    .and_then(Value::as_object)
                    .ok_or_else(|| {
                        "artifacts.storeContract.factStore.dataAccess.polars must be an object"
                            .to_string()
                    })?;
                let kernel = data_access_obj
                    .get("kernel")
                    .and_then(Value::as_object)
                    .ok_or_else(|| {
                        "artifacts.storeContract.factStore.dataAccess.kernel must be an object"
                            .to_string()
                    })?;

                let polars_postgres = polars
                    .get("postgres")
                    .and_then(Value::as_str)
                    .ok_or_else(|| {
                        "artifacts.storeContract.factStore.dataAccess.polars.postgres must be a string"
                            .to_string()
                    })?;
                let polars_filesystem = polars
                    .get("filesystem")
                    .and_then(Value::as_str)
                    .ok_or_else(|| {
                        "artifacts.storeContract.factStore.dataAccess.polars.filesystem must be a string"
                            .to_string()
                    })?;
                let kernel_neo4j =
                    kernel.get("neo4j").and_then(Value::as_str).ok_or_else(|| {
                        "artifacts.storeContract.factStore.dataAccess.kernel.neo4j must be a string"
                            .to_string()
                    })?;
                let kernel_postgres = kernel
                    .get("postgres")
                    .and_then(Value::as_str)
                    .ok_or_else(|| {
                        "artifacts.storeContract.factStore.dataAccess.kernel.postgres must be a string"
                            .to_string()
                    })?;
                let kernel_filesystem = kernel
                    .get("filesystem")
                    .and_then(Value::as_str)
                    .ok_or_else(|| {
                        "artifacts.storeContract.factStore.dataAccess.kernel.filesystem must be a string"
                            .to_string()
                    })?;

                hook_payload.insert(
                    "factStoreDataAccess".to_string(),
                    serde_json::json!({
                        "polars": {
                            "postgres": polars_postgres,
                            "filesystem": polars_filesystem,
                        },
                        "kernel": {
                            "neo4j": kernel_neo4j,
                            "postgres": kernel_postgres,
                            "filesystem": kernel_filesystem,
                        }
                    }),
                );
            }

            if let Some(agent_monitoring) = fact_store_obj.get("agentMonitoring") {
                let monitoring_obj = agent_monitoring.as_object().ok_or_else(|| {
                    "artifacts.storeContract.factStore.agentMonitoring must be an object"
                        .to_string()
                })?;

                let enabled = monitoring_obj
                    .get("enabled")
                    .and_then(Value::as_bool)
                    .ok_or_else(|| {
                        "artifacts.storeContract.factStore.agentMonitoring.enabled must be a boolean"
                            .to_string()
                    })?;
                let scope = monitoring_obj
                    .get("scope")
                    .and_then(Value::as_str)
                    .ok_or_else(|| {
                        "artifacts.storeContract.factStore.agentMonitoring.scope must be a string"
                            .to_string()
                    })?;
                let channels = monitoring_obj
                    .get("channels")
                    .and_then(Value::as_array)
                    .ok_or_else(|| {
                        "artifacts.storeContract.factStore.agentMonitoring.channels must be an array"
                            .to_string()
                    })?;

                hook_payload.insert(
                    "factStoreAgentMonitoring".to_string(),
                    serde_json::json!({
                        "enabled": enabled,
                        "scope": scope,
                        "channelCount": channels.len(),
                    }),
                );
            }
        }

        hook_payload.insert("storeContract".to_string(), store_contract.clone());
        validated = true;
    }

    if let Some(doctrine) = artifact_obj.get("doctrine") {
        let doctrine_obj = doctrine
            .as_object()
            .ok_or_else(|| "artifacts.doctrine must be an object".to_string())?;

        let authority = doctrine_obj
            .get("authority")
            .and_then(Value::as_str)
            .ok_or_else(|| "artifacts.doctrine.authority must be a string".to_string())?;
        let substrate = doctrine_obj
            .get("substrate")
            .and_then(Value::as_str)
            .ok_or_else(|| "artifacts.doctrine.substrate must be a string".to_string())?;
        let kernel_role = doctrine_obj
            .get("kernelRole")
            .and_then(Value::as_str)
            .ok_or_else(|| "artifacts.doctrine.kernelRole must be a string".to_string())?;

        hook_payload.insert(
            "doctrine".to_string(),
            serde_json::json!({
                "authority": authority,
                "substrate": substrate,
                "kernelRole": kernel_role,
            }),
        );
        validated = true;
    }

    if let Some(boundary_contract) = artifact_obj.get("boundaryContract") {
        let boundary_obj = boundary_contract
            .as_object()
            .ok_or_else(|| "artifacts.boundaryContract must be an object".to_string())?;

        let epistemic_processor = boundary_obj
            .get("epistemicProcessor")
            .and_then(Value::as_object)
            .ok_or_else(|| {
                "artifacts.boundaryContract.epistemicProcessor must be an object".to_string()
            })?;
        let transcendental_kernel = boundary_obj
            .get("transcendentalKernel")
            .and_then(Value::as_object)
            .ok_or_else(|| {
                "artifacts.boundaryContract.transcendentalKernel must be an object".to_string()
            })?;
        let handoff = boundary_obj
            .get("handoff")
            .and_then(Value::as_object)
            .ok_or_else(|| "artifacts.boundaryContract.handoff must be an object".to_string())?;

        let epistemic_mode = epistemic_processor
            .get("mode")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                "artifacts.boundaryContract.epistemicProcessor.mode must be a string".to_string()
            })?;
        let transcendental_mode = transcendental_kernel
            .get("mode")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                "artifacts.boundaryContract.transcendentalKernel.mode must be a string".to_string()
            })?;

        let invariants = handoff
            .get("invariants")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                "artifacts.boundaryContract.handoff.invariants must be an array".to_string()
            })?;
        let proof_obligations = handoff
            .get("proofObligations")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                "artifacts.boundaryContract.handoff.proofObligations must be an array".to_string()
            })?;

        if invariants.is_empty() {
            return Err(
                "artifacts.boundaryContract.handoff.invariants must contain at least one entry"
                    .to_string(),
            );
        }
        if proof_obligations.is_empty() {
            return Err("artifacts.boundaryContract.handoff.proofObligations must contain at least one entry".to_string());
        }

        hook_payload.insert(
            "boundaryContract".to_string(),
            serde_json::json!({
                "epistemicMode": epistemic_mode,
                "transcendentalMode": transcendental_mode,
                "invariantCount": invariants.len(),
                "proofObligationCount": proof_obligations.len(),
            }),
        );
        validated = true;
    }

    if let Some(ontology_image) = artifact_obj.get("ontologyImage") {
        let image_obj = ontology_image
            .as_object()
            .ok_or_else(|| "artifacts.ontologyImage must be an object".to_string())?;

        let tables = image_obj
            .get("tables")
            .and_then(Value::as_object)
            .ok_or_else(|| "artifacts.ontologyImage.tables must be an object".to_string())?;

        let models = tables
            .get("models")
            .and_then(Value::as_array)
            .ok_or_else(|| "artifacts.ontologyImage.tables.models must be an array".to_string())?;
        let features = tables
            .get("features")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                "artifacts.ontologyImage.tables.features must be an array".to_string()
            })?;
        let queries = tables
            .get("queries")
            .and_then(Value::as_array)
            .ok_or_else(|| "artifacts.ontologyImage.tables.queries must be an array".to_string())?;
        let constraints = tables
            .get("constraints")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                "artifacts.ontologyImage.tables.constraints must be an array".to_string()
            })?;

        hook_payload.insert(
            "ontologyImage".to_string(),
            serde_json::json!({
                "imageId": image_obj.get("imageId").cloned().unwrap_or(Value::Null),
                "engine": image_obj.get("engine").cloned().unwrap_or(Value::Null),
                "tableCounts": {
                    "models": models.len(),
                    "features": features.len(),
                    "queries": queries.len(),
                    "constraints": constraints.len(),
                }
            }),
        );
        validated = true;
    }

    Ok(serde_json::json!({
        "enabled": validated,
        "validated": validated,
        "hooks": hook_payload,
    }))
}

/// Describe the prepared work without exporting component inputs, native
/// bindings, or a run handle. The frame is dropped after this response.
fn preview_form(frame: &crate::form::AppFrame<'_>, graph_name: &str) -> Value {
    let eval = frame.evaluation();
    let graph = frame.graph_intent().map(|intent| {
        serde_json::json!({
            "name": graph_name,
            "nodes": intent.store().node_count(),
            "links": intent.store().relationship_count(),
        })
    });
    let task = frame.task_frame().map(|task| {
        let intent = task.program();
        let stages: Vec<_> = task
            .workflow()
            .frames()
            .iter()
            .map(|stage| stage.pipeline().to_string())
            .collect();
        serde_json::json!({
            "graphName": graph_name,
            "nodeCount": intent.store().node_count(),
            "relationshipCount": intent.store().relationship_count(),
            "outputGraphName": intent.persist_as(),
            "stages": stages,
            "outputs": task.return_contract().outputs(),
            "gdsl": super::task_monitor::component_plan(&intent.component_plan()),
        })
    });
    serde_json::json!({
        "version": 1,
        "operator": "form_server.prepare",
        "linkedFormId": eval.linked_form_id,
        "state": eval.vm_lifecycle.state,
        "selectedForms": eval.plan.selected_forms,
        "logicBinding": frame.logic_binding(),
        "graph": graph,
        "task": task,
    })
}

fn handle_form_eval(request: &Value, daemon: &TaskDaemon) -> Value {
    let ctx = match parse_facade_context(request) {
        Ok(v) => v,
        Err(e) => return e,
    };

    if !matches!(ctx.op.as_str(), "evaluate" | "preview") {
        return err(
            &ctx.op,
            "UNSUPPORTED_OP",
            "Unsupported form_eval operation.",
        );
    }

    let graph_name = match request
        .get("graphName")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(name) => name.to_string(),
        // A graph-free AppFrame needs no catalog name. Preparation itself
        // rejects a missing name if the Form requests graph work.
        None if ctx.op == "preview" && request.get("graphName").is_none() => String::new(),
        None => return err(&ctx.op, "INVALID_REQUEST", "graphName missing or empty"),
    };

    let output_graph_name = request
        .get("outputGraphName")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);

    let program_value = match program_gateway::parse_program_value(request) {
        Ok(value) => value,
        Err(message) => return err(&ctx.op, "INVALID_REQUEST", message),
    };

    let program = match program_gateway::parse_program_spec(program_value) {
        Ok(program) => program,
        Err(message) => return err(&ctx.op, "INVALID_REQUEST", message),
    };

    let program_features = match program_gateway::program_features_json(&program) {
        Ok(features) => features,
        Err(message) => return err(&ctx.op, "FORM_PROGRAM_ERROR", message),
    };

    let form_capabilities = match InMemoryDatasetCapabilitySource::new().snapshot(&program) {
        Ok(capabilities) => capabilities,
        Err(message) => return err(&ctx.op, "FORM_PROGRAM_ERROR", message),
    };

    let service_id = match program_gateway::parse_service_id(request) {
        Ok(service_id) => service_id,
        Err(message) => return err(&ctx.op, "INVALID_REQUEST", message),
    };
    let service_manifest = match service_registry::service_manifest(&program, service_id) {
        Ok(manifest) => manifest,
        Err(message) => return err(&ctx.op, "FORM_PROGRAM_ERROR", message),
    };

    let mut form_request = FormRequest::new(program, ctx.user.username());
    form_request.execution_mode = parse_execution_mode(request);
    form_request.default_input = serde_json::json!({
        "graphName": graph_name,
        "outputGraphName": output_graph_name,
        "databaseId": request.get("databaseId").cloned().unwrap_or(Value::Null),
        "user": request.get("user").cloned().unwrap_or(Value::Null),
        "projectionId": request.get("projectionId").cloned().unwrap_or(Value::Null),
    });
    form_request.op_inputs = parse_op_inputs(request);

    let hook_artifacts = match parse_form_eval_hook_artifacts(request) {
        Ok(hooks) => hooks,
        Err(message) => return err(&ctx.op, "INVALID_REQUEST", message),
    };

    let server = FormServer::new().with_task_daemon(daemon.clone());
    let frame = match server.prepare(form_request, ctx.catalog.clone()) {
        Ok(frame) => frame,
        Err(error) => {
            return err(
                &ctx.op,
                "FORM_PROGRAM_ERROR",
                format!("Form Program {} failed: {error}", ctx.op),
            )
        }
    };
    if ctx.op == "preview" {
        return ok(&ctx.op, preview_form(&frame, &graph_name));
    }
    let print = match frame.run() {
        Ok(result) => result,
        Err(error) => {
            return err(
                &ctx.op,
                "FORM_PROGRAM_ERROR",
                format!("Form Program evaluate failed: {error}"),
            )
        }
    };

    let persisted_output_graph = print
        .task_job_receipt
        .as_ref()
        .and_then(|receipt| receipt.persisted_graph.as_deref())
        .is_some_and(|persisted| output_graph_name.as_deref() == Some(persisted));
    let (node_count, relationship_count) = ctx
        .catalog
        .get(&graph_name)
        .map(|store| {
            (
                GraphStore::node_count(store.as_ref()) as u64,
                GraphStore::relationship_count(store.as_ref()) as u64,
            )
        })
        .unwrap_or((0, 0));

    let proof = match evidence::compose(
        &print,
        program_features,
        &form_capabilities,
        &service_manifest,
        hook_artifacts,
    ) {
        Ok(proof) => proof,
        Err(message) => return err(&ctx.op, "FORM_PROGRAM_ERROR", message),
    };

    ok(
        &ctx.op,
        serde_json::json!({
            "graphName": graph_name,
            "outputGraphName": output_graph_name,
            "persistedOutputGraph": persisted_output_graph,
            "operator": "form_server.run",
            "nodeCount": node_count,
            "relationshipCount": relationship_count,
            "proof": proof,
        }),
    )
}

fn handle_algorithms(request: &serde_json::Value) -> serde_json::Value {
    use super::applications_dispatch;

    let ctx = match parse_facade_context(request) {
        Ok(v) => v,
        Err(e) => return e,
    };

    applications_dispatch::handle_algorithms(request, ctx.catalog)
}

/// TS-JSON boundary for GDS.
///
/// This module is intentionally small and FFI-friendly:
/// - accepts/returns JSON strings
/// - uses stable operation names (`op`)
/// - returns handles for large results instead of materializing data
///
/// The internal Rust "applications" layer is free to mirror Java GDS closely.
pub fn invoke(request_json: String) -> String {
    invoke_with_daemon(request_json, &TaskDaemon::new())
}

/// A session keeps one job table across independent Form evaluations.
pub fn invoke_with_daemon(request_json: String, daemon: &TaskDaemon) -> String {
    let request: serde_json::Value = match serde_json::from_str(&request_json) {
        Ok(v) => v,
        Err(e) => {
            return err("", "INVALID_JSON", &format!("Invalid JSON request: {e}")).to_string();
        }
    };

    let op = request.get("op").and_then(|v| v.as_str()).unwrap_or("");

    // Prefer facade-based routing when present.
    if let Some(facade) = request.get("facade").and_then(|v| v.as_str()) {
        let response = match facade {
            "graph_store" => handle_graph_store(&request),
            "graph_store_catalog" => handle_graph_store_catalog(&request),
            "algorithms" => handle_algorithms(&request),
            "collections" => super::collections_dispatch::handle_collections(&request),
            "form_eval" => handle_form_eval(&request, daemon),
            _ => err(op, "UNSUPPORTED_FACADE", "Unsupported facade."),
        };
        return response.to_string();
    }

    let response = match op {
        "task.snapshot" => super::task_monitor::snapshot(daemon),
        "ping" => {
            let nonce = request
                .get("nonce")
                .cloned()
                .unwrap_or(serde_json::Value::Null);
            ok("ping", serde_json::json!({ "nonce": nonce }))
        }
        "version" => ok(
            "version",
            serde_json::json!({
                "crate": "gds",
                "version": env!("CARGO_PKG_VERSION")
            }),
        ),
        _ => err(op, "UNSUPPORTED_OP", "Unsupported operation."),
    };

    response.to_string()
}

/// Convenience: returns the Rust crate version.
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::applications::graph_store_catalog::loaders::GraphStoreCatalogService;
    use crate::applications::services::tsjson_support::{TsjsonUser, TSJSON_CATALOG_SERVICE};
    use crate::types::catalog::GraphCatalog;
    use crate::types::graph_store::DatabaseId;
    use std::sync::Arc;

    use crate::types::graph_store::{DefaultGraphStore, GraphStore};
    use crate::types::random::{RandomGraphConfig, Randomizable};
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn test_catalog(username: &str, is_admin: bool, database_id: &str) -> Arc<dyn GraphCatalog> {
        let user = TsjsonUser::new(username.to_string(), is_admin);
        let db = DatabaseId::new(database_id);
        TSJSON_CATALOG_SERVICE.clone().graph_catalog(&user, &db)
    }

    /// Give a Form request the graph it names; a Form refuses to run without it.
    fn seed_form_graph(graph_name: &str) {
        let store = DefaultGraphStore::random(&RandomGraphConfig::seeded(31)).unwrap();
        test_catalog("alice", true, "db1").set(graph_name, Arc::new(store));
    }

    #[test]
    fn invoke_graph_store_catalog_list_graphs_round_trip() {
        let config = RandomGraphConfig {
            graph_name: "graph1".to_string(),
            database_name: "db1".to_string(),
            ..Default::default()
        };
        let mut rng = StdRng::seed_from_u64(0);
        let store = DefaultGraphStore::random_with_rng(&config, &mut rng).unwrap();
        let catalog = test_catalog("alice", true, "db1");
        catalog.set("graph1", Arc::new(store));

        let request = serde_json::json!({
            "facade": "graph_store_catalog",
            "op": "listGraphs",
            "user": { "username": "alice", "isAdmin": true },
            "databaseId": "db1"
        });

        let response_json = invoke(request.to_string());
        let response: serde_json::Value = serde_json::from_str(&response_json).unwrap();

        assert_eq!(response.get("ok").and_then(|v| v.as_bool()), Some(true));
        assert_eq!(
            response.get("op").and_then(|v| v.as_str()),
            Some("listGraphs")
        );

        let entries = response
            .get("data")
            .and_then(|v| v.get("entries"))
            .and_then(|v| v.as_array())
            .unwrap();

        assert!(entries
            .iter()
            .any(|e| e.get("name").and_then(|v| v.as_str()) == Some("graph1")));

        let _ = GraphCatalog::drop(catalog.as_ref(), &["graph1"], false);
    }

    #[test]
    fn invoke_graph_store_catalog_graph_memory_usage_round_trip() {
        let config = RandomGraphConfig {
            graph_name: "graph2".to_string(),
            database_name: "db1".to_string(),
            ..Default::default()
        };
        let mut rng = StdRng::seed_from_u64(1);
        let store = DefaultGraphStore::random_with_rng(&config, &mut rng).unwrap();
        let expected_nodes = GraphStore::node_count(&store) as u64;
        let expected_rels = GraphStore::relationship_count(&store) as u64;
        let catalog = test_catalog("alice", true, "db1");
        catalog.set("graph2", Arc::new(store));

        let request = serde_json::json!({
            "facade": "graph_store_catalog",
            "op": "graphMemoryUsage",
            "user": { "username": "alice", "isAdmin": true },
            "databaseId": "db1",
            "graphName": "graph2"
        });

        let response_json = invoke(request.to_string());
        let response: serde_json::Value = serde_json::from_str(&response_json).unwrap();

        assert_eq!(response.get("ok").and_then(|v| v.as_bool()), Some(true));
        assert_eq!(
            response.get("op").and_then(|v| v.as_str()),
            Some("graphMemoryUsage")
        );

        let data = response.get("data").unwrap();
        assert_eq!(
            data.get("graphName").and_then(|v| v.as_str()),
            Some("graph2")
        );
        assert_eq!(
            data.get("nodeCount").and_then(|v| v.as_u64()),
            Some(expected_nodes)
        );
        assert_eq!(
            data.get("relationshipCount").and_then(|v| v.as_u64()),
            Some(expected_rels)
        );

        let _ = GraphCatalog::drop(catalog.as_ref(), &["graph2"], false);
    }

    #[test]
    fn invoke_graph_store_catalog_drop_graph_round_trip() {
        let config = RandomGraphConfig {
            graph_name: "graph_drop_1".to_string(),
            database_name: "db1".to_string(),
            ..Default::default()
        };
        let mut rng = StdRng::seed_from_u64(30);
        let store = DefaultGraphStore::random_with_rng(&config, &mut rng).unwrap();
        let catalog = test_catalog("alice", true, "db1");
        catalog.set("graph_drop_1", Arc::new(store));

        let request = serde_json::json!({
            "facade": "graph_store_catalog",
            "op": "dropGraph",
            "user": { "username": "alice", "isAdmin": true },
            "databaseId": "db1",
            "graphName": "graph_drop_1",
            "failIfMissing": true
        });

        let response_json = invoke(request.to_string());
        let response: serde_json::Value = serde_json::from_str(&response_json).unwrap();
        assert_eq!(response.get("ok").and_then(|v| v.as_bool()), Some(true));
        assert_eq!(
            response.get("op").and_then(|v| v.as_str()),
            Some("dropGraph")
        );

        // Verify it is gone.
        let list_request = serde_json::json!({
            "facade": "graph_store_catalog",
            "op": "listGraphs",
            "user": { "username": "alice", "isAdmin": true },
            "databaseId": "db1"
        });
        let list_json = invoke(list_request.to_string());
        let list_response: serde_json::Value = serde_json::from_str(&list_json).unwrap();
        let entries = list_response
            .get("data")
            .and_then(|v| v.get("entries"))
            .and_then(|v| v.as_array())
            .unwrap();
        assert!(!entries
            .iter()
            .any(|e| e.get("name").and_then(|v| v.as_str()) == Some("graph_drop_1")));
    }

    #[test]
    fn invoke_graph_store_catalog_drop_graphs_round_trip() {
        let mut rng = StdRng::seed_from_u64(31);
        let catalog = test_catalog("alice", true, "db1");
        for name in ["graph_drop_a", "graph_drop_b"] {
            let config = RandomGraphConfig {
                graph_name: name.to_string(),
                database_name: "db1".to_string(),
                ..Default::default()
            };
            let store = DefaultGraphStore::random_with_rng(&config, &mut rng).unwrap();
            catalog.set(name, Arc::new(store));
        }

        let request = serde_json::json!({
            "facade": "graph_store_catalog",
            "op": "dropGraphs",
            "user": { "username": "alice", "isAdmin": true },
            "databaseId": "db1",
            "graphNames": ["graph_drop_a", "graph_drop_b"],
            "failIfMissing": true
        });

        let response_json = invoke(request.to_string());
        let response: serde_json::Value = serde_json::from_str(&response_json).unwrap();
        assert_eq!(response.get("ok").and_then(|v| v.as_bool()), Some(true));
        assert_eq!(
            response.get("op").and_then(|v| v.as_str()),
            Some("dropGraphs")
        );

        let dropped = response
            .get("data")
            .and_then(|v| v.get("dropped"))
            .and_then(|v| v.as_array())
            .unwrap();
        assert_eq!(dropped.len(), 2);
    }

    #[test]
    fn preview_matches_the_job_plan_without_starting_or_publishing_work() {
        seed_form_graph("preview-source");
        let daemon = TaskDaemon::new();
        let invoke = |request: &Value| {
            serde_json::from_str::<Value>(&invoke_with_daemon(request.to_string(), &daemon))
                .unwrap()
        };
        let mut request = serde_json::json!({
            "facade": "form_eval", "op": "preview",
            "user": { "username": "alice", "isAdmin": true }, "databaseId": "db1",
            "graphName": "preview-source", "outputGraphName": "preview-result",
            "program": {
                "gdsl": {"name": "form.program", "attributes": {"form.logic": "MVC"}},
                "sdsl": [{"name": "MVC"}],
                "morph": {"patterns": ["algo.pagerank"]}
            },
            "mode": "mutate",
            "opInputs": { "pagerank": { "mutateProperty": "never-export-this" } }
        });
        let preview = invoke(&request);
        assert_eq!(preview["ok"], true, "{preview}");
        let plan = &preview["data"];
        assert_eq!(plan["state"], "ready_for_evaluation");
        assert_eq!(plan["logicBinding"]["name"], "MVC");
        assert_eq!(plan["task"]["outputGraphName"], "preview-result");
        assert_eq!(
            plan["task"]["gdsl"]["components"][0]["component"],
            "pagerank"
        );
        assert!(!preview.to_string().contains("never-export-this"));
        assert_eq!(invoke(&request), preview);
        assert!(daemon.jobs().is_empty());
        let catalog = test_catalog("alice", true, "db1");
        assert!(catalog.get("preview-result").is_none());

        request["op"] = "evaluate".into();
        let evaluated = invoke(&request);
        let form = &evaluated["data"]["proof"]["programForm"];
        assert_eq!(form["linked_form"]["formId"], plan["linkedFormId"]);
        assert_eq!(form["task_job_receipt"]["state"], "succeeded");
        assert!(catalog.get("preview-result").is_some());
        let jobs = invoke(&serde_json::json!({"op": "task.snapshot"}));
        assert_eq!(jobs["data"]["jobs"][0]["gdsl"], plan["task"]["gdsl"]);
    }

    #[test]
    fn preview_reports_producer_first_with_original_declaration_indices() {
        seed_form_graph("preview-training");
        let daemon = TaskDaemon::new();
        let request = serde_json::json!({
            "facade": "form_eval", "op": "preview",
            "user": {"username": "alice", "isAdmin": true}, "databaseId": "db1",
            "graphName": "preview-training",
            "program": { "morph": { "patterns": [
                "procedure.node_classification.predict",
                "procedure.node_classification.train"
            ] } },
            "opInputs": {
                "node_classification.train": {"pipeline": "clusters", "modelName": "groups"},
                "node_classification.predict": {"modelName": "groups"}
            }
        });
        let response: Value =
            serde_json::from_str(&invoke_with_daemon(request.to_string(), &daemon)).unwrap();
        assert_eq!(response["ok"], true, "{response}");
        let calls = &response["data"]["task"]["gdsl"]["components"];
        assert_eq!(calls[0]["index"], 1);
        assert_eq!(calls[0]["intension"], "synthetic");
        assert_eq!(calls[1]["index"], 0);
        assert_eq!(calls[1]["requires"], serde_json::json!([1]));
        assert!(daemon.jobs().is_empty());
    }

    #[test]
    fn preview_allows_a_graph_free_form_and_refuses_unresolved_work() {
        let daemon = TaskDaemon::new();
        let mut request = serde_json::json!({
            "facade": "form_eval", "op": "preview",
            "user": {"username": "astra"}, "databaseId": "db1",
            "givenForm": {
                "morph": {"patterns": ["form.return"]},
                "applicationForms": [{"name": "Contact"}]
            }
        });
        let invoke = |request: &Value| {
            serde_json::from_str::<Value>(&invoke_with_daemon(request.to_string(), &daemon))
                .unwrap()
        };
        let plain = invoke(&request);
        assert_eq!(
            plain["data"]["selectedForms"],
            serde_json::json!(["Contact"])
        );
        assert_eq!(plain["data"].get("task"), Some(&Value::Null));
        assert_eq!(plain["data"].get("graph"), Some(&Value::Null));
        request["givenForm"]["morph"]["patterns"] = serde_json::json!(["algo.pagerank"]);
        assert_eq!(invoke(&request)["error"]["code"], "FORM_PROGRAM_ERROR");
        request["graphName"] = "missing-preview-input".into();
        assert_eq!(invoke(&request)["error"]["code"], "FORM_PROGRAM_ERROR");
        assert!(daemon.jobs().is_empty());
    }

    #[test]
    fn determining_a_graph_does_not_announce_or_run_a_compute_stage() {
        seed_form_graph("inspect-only");
        let daemon = TaskDaemon::new();
        let mut request = serde_json::json!({
            "facade": "form_eval", "op": "preview",
            "user": { "username": "alice", "isAdmin": true }, "databaseId": "db1",
            "graphName": "inspect-only",
            "program": {"morph": {"patterns": ["graphframe.determine", "form.return"]}}
        });
        let invoke = |request: &Value| {
            serde_json::from_str::<Value>(&invoke_with_daemon(request.to_string(), &daemon))
                .unwrap()
        };
        let preview = invoke(&request);
        assert_eq!(preview["data"]["graph"]["name"], "inspect-only");
        assert_eq!(preview["data"].get("task"), Some(&Value::Null));
        request["op"] = "evaluate".into();
        let result = invoke(&request);
        let report = &result["data"]["proof"]["programForm"]["run_report"];
        assert_eq!(report["graphPlans"].as_array().unwrap().len(), 1);
        assert_eq!(report["taskFrames"], serde_json::json!([]));
        assert_eq!(report["terminalDisposition"], "succeeded");
        assert!(daemon.jobs().is_empty());
    }

    #[test]
    fn mvc_binding_reaches_both_program_features_and_the_executed_form() {
        seed_form_graph("mvc-form");
        let mut request = serde_json::json!({
            "facade": "form_eval", "op": "evaluate",
            "user": { "username": "alice", "isAdmin": true },
            "databaseId": "db1", "graphName": "mvc-form",
            "givenForm": {
                "gdsl": { "name": "form.program", "attributes": { "form.logic": "MVC" } },
                "sdsl": [{ "name": "Other" }, { "name": "MVC", "version": "1" }],
                "morph": { "patterns": ["algo.pagerank"] },
                "applicationForms": [{ "name": "MVC", "patterns": ["algo.pagerank"] }]
            }
        });
        let run =
            |request: &Value| serde_json::from_str::<Value>(&invoke(request.to_string())).unwrap();
        let response = run(&request);
        assert_eq!(response["ok"], true, "{response}");
        let proof = &response["data"]["proof"];
        let binding = serde_json::json!({
            "name": "MVC", "version": "1", "sourceFeature": {"origin": "sdsl", "index": 1}
        });
        assert_eq!(proof["programFeatures"]["logicBinding"], binding);
        let form = &proof["programForm"];
        assert_eq!(form["linked_form"]["linkReport"]["logicBinding"], binding);
        assert_eq!(form["contract"]["sdsl"][1]["name"], "MVC");
        assert_eq!(form["task_job_receipt"]["state"], "succeeded");
        assert_eq!(
            form["task_job_receipt"]["calls"].as_array().unwrap().len(),
            2
        );
        // The identically named SDSL and the base pattern belong to the program.
        let app = &proof["formCapabilities"]["applicationForms"][0];
        assert_eq!(app["resolvedProgramFeatures"].as_array().unwrap().len(), 2);

        request["givenForm"]["sdsl"] = serde_json::json!([]);
        let refused = run(&request);
        assert_eq!(refused["ok"], false);
        assert_eq!(refused["error"]["code"], "FORM_PROGRAM_ERROR");
        assert!(refused["error"]["message"]
            .as_str()
            .unwrap()
            .contains("undeclared SDSL"));
        request["givenForm"]["sdsl"] = serde_json::json!({"name":"MVC"});
        let invalid = run(&request);
        assert_eq!(invalid["error"]["code"], "INVALID_REQUEST");
        assert!(invalid["error"]["message"]
            .as_str()
            .unwrap()
            .contains("invalid program.sdsl"));
    }

    #[test]
    fn invoke_form_eval_with_store_contract_and_ontology_image_hooks() {
        seed_form_graph("hook-graph");
        let request = serde_json::json!({
            "facade": "form_eval",
            "op": "evaluate",
            "user": { "username": "alice", "isAdmin": true },
            "databaseId": "db1",
            "graphName": "hook-graph",
            "program": {
                "morph": {
                    "patterns": ["algo.pagerank"]
                },
                "applicationForms": [
                    {
                        "name": "centrality",
                        "domain": "ontology-runtime",
                        "features": ["feature.centrality.pagerank"],
                        "patterns": ["algo.pagerank"],
                        "specifications": { "binding": "spec.pagerank" }
                    }
                ],
                "selectedForms": ["centrality"]
            },
            "artifacts": {
                "boundaryContract": {
                    "epistemicProcessor": {
                        "runtime": "ts-agent-logic",
                        "processor": "reflective-form",
                        "mode": "epistemic",
                        "authority": "sdsl/zod"
                    },
                    "transcendentalKernel": {
                        "runtime": "gds-rust-kernel",
                        "processor": "program-form-evaluate-apply-print",
                        "mode": "transcendental-logic",
                        "role": "cache"
                    },
                    "handoff": {
                        "substrate": "cypher-driven",
                        "invariants": ["program-features-precede-kernel-compilation"],
                        "proofObligations": ["artifact-hooks-validated"]
                    }
                },
                "storeContract": {
                    "formCatalog": {"listRef": "neo4j://formdb/specifications/spec-1"},
                    "factStore": {
                        "graphRef": "neo4j://factstore/spec-1",
                        "dataAccess": {
                            "polars": {
                                "postgres": "partial-direct",
                                "filesystem": "partial-direct"
                            },
                            "kernel": {
                                "neo4j": "direct",
                                "postgres": "direct",
                                "filesystem": "direct"
                            }
                        },
                        "agentMonitoring": {
                            "enabled": true,
                            "scope": "factstore-structure-observability",
                            "channels": ["agent-runtime", "dataset-health", "cache-health"]
                        }
                    },
                    "knowledgeStore": {"targetRef": "spec-1-knowledge-store"}
                },
                "ontologyImage": {
                    "imageId": "ontology-image:spec-1",
                    "engine": "polars",
                    "tables": {
                        "models": [{"modelId": "m1"}],
                        "features": [{"featureId": "f1"}],
                        "queries": [{"queryId": "q1"}],
                        "constraints": [{"constraintId": "c1"}],
                        "provenance": []
                    }
                }
            }
        });

        let response_json = invoke(request.to_string());
        let response: serde_json::Value = serde_json::from_str(&response_json).unwrap();

        assert_eq!(response.get("ok").and_then(|v| v.as_bool()), Some(true));

        let program_features = response
            .get("data")
            .and_then(|v| v.get("proof"))
            .and_then(|v| v.get("programFeatures"))
            .expect("programFeatures expected in proof payload");

        assert_eq!(
            program_features
                .get("selectedForms")
                .and_then(|v| v.as_array())
                .map(Vec::len),
            Some(1)
        );
        assert!(program_features
            .get("features")
            .and_then(|v| v.as_array())
            .map(|rows| rows.iter().any(|row| {
                row.get("kind").and_then(|v| v.as_str()) == Some("operator-pattern")
                    && row.get("value").and_then(|v| v.as_str()) == Some("algo.pagerank")
            }))
            .unwrap_or(false));

        let hooks = response
            .get("data")
            .and_then(|v| v.get("proof"))
            .and_then(|v| v.get("artifactHooks"))
            .expect("artifactHooks expected in proof payload");

        assert_eq!(hooks.get("enabled").and_then(|v| v.as_bool()), Some(true));
        assert_eq!(hooks.get("validated").and_then(|v| v.as_bool()), Some(true));

        let boundary = hooks
            .get("hooks")
            .and_then(|v| v.get("boundaryContract"))
            .expect("boundary contract hook expected");
        assert_eq!(
            boundary.get("epistemicMode").and_then(|v| v.as_str()),
            Some("epistemic")
        );
        assert_eq!(
            boundary.get("transcendentalMode").and_then(|v| v.as_str()),
            Some("transcendental-logic")
        );
        assert_eq!(
            boundary.get("invariantCount").and_then(|v| v.as_u64()),
            Some(1)
        );

        let data_access = hooks
            .get("hooks")
            .and_then(|v| v.get("factStoreDataAccess"))
            .expect("fact store data access hook expected");
        assert_eq!(
            data_access
                .get("polars")
                .and_then(|v| v.get("postgres"))
                .and_then(|v| v.as_str()),
            Some("partial-direct")
        );
        assert_eq!(
            data_access
                .get("kernel")
                .and_then(|v| v.get("neo4j"))
                .and_then(|v| v.as_str()),
            Some("direct")
        );

        let monitoring = hooks
            .get("hooks")
            .and_then(|v| v.get("factStoreAgentMonitoring"))
            .expect("fact store agent monitoring hook expected");
        assert_eq!(
            monitoring.get("enabled").and_then(|v| v.as_bool()),
            Some(true)
        );
        assert_eq!(
            monitoring.get("channelCount").and_then(|v| v.as_u64()),
            Some(3)
        );

        let table_counts = hooks
            .get("hooks")
            .and_then(|v| v.get("ontologyImage"))
            .and_then(|v| v.get("tableCounts"))
            .expect("ontology image table counts expected");

        assert_eq!(table_counts.get("models").and_then(|v| v.as_u64()), Some(1));
        assert_eq!(
            table_counts.get("features").and_then(|v| v.as_u64()),
            Some(1)
        );
    }

    #[test]
    fn invoke_form_eval_accepts_given_form_alias() {
        seed_form_graph("given-form-graph");
        let request = serde_json::json!({
            "facade": "form_eval",
            "op": "evaluate",
            "user": { "username": "alice", "isAdmin": true },
            "databaseId": "db1",
            "graphName": "given-form-graph",
            "givenForm": {
                "morph": {
                    "patterns": ["algo.pagerank"]
                },
                "applicationForms": [
                    {
                        "name": "centrality",
                        "domain": "ontology-runtime",
                        "features": ["feature.centrality.pagerank"],
                        "patterns": ["algo.pagerank"],
                        "specifications": { "binding": "spec.pagerank" }
                    }
                ],
                "selectedForms": ["centrality"]
            }
        });

        let daemon = crate::task::TaskDaemon::new();
        let response_json = super::invoke_with_daemon(request.to_string(), &daemon);
        let snapshot = super::invoke_with_daemon(r#"{"op":"task.snapshot"}"#.into(), &daemon);
        let snapshot: Value = serde_json::from_str(&snapshot).unwrap();
        let jobs = snapshot["data"]["jobs"].as_array().unwrap();
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0]["state"], "succeeded");
        assert_eq!(jobs[0]["events"][0]["observation"]["event"], "job_ended");
        assert_eq!(jobs[0]["id"], daemon.jobs()[0].job_id.as_string());

        let response: serde_json::Value = serde_json::from_str(&response_json).unwrap();

        assert_eq!(response.get("ok").and_then(|v| v.as_bool()), Some(true));
        assert_eq!(
            response
                .get("data")
                .and_then(|v| v.get("proof"))
                .and_then(|v| v.get("programFeatures"))
                .and_then(|v| v.get("selectedForms"))
                .and_then(|v| v.as_array())
                .map(Vec::len),
            Some(1)
        );
    }

    #[test]
    fn invoke_form_eval_accepts_pureform_component_aliases() {
        seed_form_graph("pureform-components-graph");
        let request = serde_json::json!({
            "facade": "form_eval",
            "op": "evaluate",
            "user": { "username": "alice", "isAdmin": true },
            "databaseId": "db1",
            "graphName": "pureform-components-graph",
            "program": {
                "morph": {
                    "patterns": ["algo.pagerank"]
                },
                "pureFormComponents": [
                    {
                        "name": "centrality",
                        "domain": "ontology-runtime",
                        "features": ["feature.centrality.pagerank"],
                        "patterns": ["algo.pagerank"],
                        "specifications": { "binding": "spec.pagerank" }
                    }
                ],
                "selectedPureFormComponents": ["centrality"]
            }
        });

        let response_json = invoke(request.to_string());
        let response: serde_json::Value = serde_json::from_str(&response_json).unwrap();

        assert_eq!(response.get("ok").and_then(|v| v.as_bool()), Some(true));

        let proof = response
            .get("data")
            .and_then(|v| v.get("proof"))
            .expect("proof expected");

        assert_eq!(
            proof
                .get("programFeatures")
                .and_then(|v| v.get("selectedForms"))
                .and_then(|v| v.as_array())
                .map(Vec::len),
            Some(1)
        );
        assert_eq!(
            proof
                .get("programFeatures")
                .and_then(|v| v.get("selectedComponents"))
                .and_then(|v| v.as_array())
                .map(Vec::len),
            Some(1)
        );

        let form_capabilities = proof
            .get("formCapabilities")
            .expect("formCapabilities expected");
        assert_eq!(
            form_capabilities
                .get("source")
                .and_then(|v| v.get("kind"))
                .and_then(|v| v.as_str()),
            Some("dataset_mock")
        );
        assert_eq!(
            form_capabilities
                .get("source")
                .and_then(|v| v.get("persistent"))
                .and_then(|v| v.as_bool()),
            Some(false)
        );
        let centrality = form_capabilities
            .get("applicationForms")
            .and_then(|v| v.as_array())
            .and_then(|forms| forms.first())
            .expect("centrality capability expected");
        assert_eq!(
            centrality.get("name").and_then(|v| v.as_str()),
            Some("centrality")
        );
        assert_eq!(
            centrality.get("selected").and_then(|v| v.as_bool()),
            Some(true)
        );
        assert!(centrality
            .get("resolvedProgramFeatures")
            .and_then(|v| v.as_array())
            .map(|features| features.iter().any(|feature| {
                feature.get("kind").and_then(|v| v.as_str()) == Some("operator-pattern")
                    && feature.get("value").and_then(|v| v.as_str()) == Some("algo.pagerank")
            }))
            .unwrap_or(false));

        let service_manifest = proof
            .get("serviceManifest")
            .expect("serviceManifest expected");
        assert_eq!(
            service_manifest
                .get("activatedServices")
                .and_then(|v| v.as_array())
                .and_then(|services| services.get(1))
                .and_then(|v| v.as_str()),
            Some("form.algorithms")
        );
        assert_eq!(
            service_manifest
                .get("machines")
                .and_then(|v| v.as_array())
                .and_then(|machines| machines.get(1))
                .and_then(|machine| machine.get("executionState"))
                .and_then(|v| v.as_str()),
            Some("bindable")
        );
        assert_eq!(
            service_manifest
                .get("machines")
                .and_then(|v| v.as_array())
                .and_then(|machines| machines.get(1))
                .and_then(|machine| machine.get("components"))
                .and_then(|v| v.as_array())
                .and_then(|components| components.first())
                .and_then(|component| component.get("name"))
                .and_then(|v| v.as_str()),
            Some("pagerank")
        );
        assert_eq!(
            service_manifest
                .get("activatedServices")
                .and_then(|v| v.as_array())
                .and_then(|services| services.get(2))
                .and_then(|v| v.as_str()),
            Some("form.shell")
        );
        assert_eq!(
            service_manifest
                .get("machines")
                .and_then(|v| v.as_array())
                .and_then(|machines| machines.get(2))
                .and_then(|machine| machine.get("executionState"))
                .and_then(|v| v.as_str()),
            Some("actual")
        );
        assert_eq!(
            service_manifest
                .get("machines")
                .and_then(|v| v.as_array())
                .and_then(|machines| machines.get(2))
                .and_then(|machine| machine.get("runtimeBinding"))
                .and_then(|v| v.as_str()),
            Some("ShellEvaluator")
        );
        assert!(service_manifest
            .get("machines")
            .and_then(|v| v.as_array())
            .and_then(|machines| machines.get(2))
            .and_then(|machine| machine.get("daemonRuntime"))
            .is_some_and(Value::is_null));
    }

    /// A weighted graph put through the TS boundary, then a weighted Dijkstra
    /// in the algorithms service's request shape.
    #[test]
    fn invoke_put_weighted_graph_then_run_dijkstra() {
        let user = serde_json::json!({"username": "invoke-dijkstra", "isAdmin": true});
        let put = serde_json::json!({
            "kind": "ApplicationForm", "facade": "graph_store", "op": "put",
            "user": user, "databaseId": "db-invoke", "graphName": "roads",
            "snapshot": {
                "nodes": [0, 1, 2, 3],
                "relationships": [
                    {"type": "ROAD", "source": 0, "target": 1, "properties": {"weight": 1.0}},
                    {"type": "ROAD", "source": 1, "target": 3, "properties": {"weight": 2.0}},
                    {"type": "ROAD", "source": 0, "target": 2, "properties": {"weight": 5.0}},
                    {"type": "ROAD", "source": 2, "target": 3, "properties": {"weight": 1.0}}
                ]
            }
        });
        let response: Value = serde_json::from_str(&invoke(put.to_string())).unwrap();
        assert_eq!(response["ok"], true, "{response}");

        let dijkstra = serde_json::json!({
            "kind": "ApplicationForm", "facade": "algorithms", "op": "dijkstra", "mode": "stream",
            "user": user, "databaseId": "db-invoke", "graphName": "roads",
            "config": {"sourceNode": 0, "targetNodes": [3], "relationshipWeightProperty": "weight"}
        });
        let response: Value = serde_json::from_str(&invoke(dijkstra.to_string())).unwrap();
        assert_eq!(response["ok"], true, "{response}");
        let path = &response["data"]["result"]["pathFindingResult"]["paths"][0];
        assert_eq!(path["nodeIds"], serde_json::json!([0, 1, 3]));
        assert_eq!(path["costs"], serde_json::json!([0.0, 1.0, 3.0]));
    }
}
