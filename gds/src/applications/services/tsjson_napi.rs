//! TS-JSON string transport shared by the CLI and optional Node adapter.

use super::ApplicationServer;
use crate::applications::response::err;
use crate::task::TaskDaemon;

/// Run one request with a fresh job table.
pub fn invoke(request_json: String) -> String {
    invoke_on(&request_json, &ApplicationServer::native(TaskDaemon::new()))
}

/// Existing hosts can continue to supply their own TaskDaemon.
pub fn invoke_with_daemon(request_json: String, daemon: &TaskDaemon) -> String {
    invoke_on(&request_json, &ApplicationServer::native(daemon.clone()))
}

/// Decode one request for an existing application session.
pub fn invoke_on(request_json: &str, server: &ApplicationServer) -> String {
    match serde_json::from_str(request_json) {
        Ok(request) => server.dispatch(&request),
        Err(error) => err("", "INVALID_JSON", format!("Invalid JSON request: {error}")),
    }
    .to_string()
}

pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::applications::graph_store_catalog::loaders::GraphStoreCatalogService;
    use crate::applications::services::context::{ApplicationUser, GRAPH_CATALOG_SERVICE};
    use crate::types::catalog::GraphCatalog;
    use crate::types::graph_store::DatabaseId;
    use serde_json::Value;
    use std::sync::Arc;

    use crate::types::graph_store::{DefaultGraphStore, GraphStore};
    use crate::types::random::{RandomGraphConfig, Randomizable};
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn test_catalog(username: &str, is_admin: bool, database_id: &str) -> Arc<dyn GraphCatalog> {
        let user = ApplicationUser::new(username.to_string(), is_admin);
        let db = DatabaseId::new(database_id);
        GRAPH_CATALOG_SERVICE.clone().graph_catalog(&user, &db)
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
    fn form_catalog_limits_graphs_to_the_selected_scope() {
        let server = ApplicationServer::new();
        let catalog = server
            .agent("catalog-a")
            .catalog(&DatabaseId::new("catalog-db"))
            .graphs();
        let store = DefaultGraphStore::random(&RandomGraphConfig::seeded(37)).unwrap();
        let count = store.node_count();
        catalog.set("model", Arc::new(store));
        let inspect = |username: &str, database: &str| {
            let response = server.dispatch(&serde_json::json!({
                "facade": "form_eval", "op": "catalog",
                "user": {"username": username}, "databaseId": database
            }));
            assert_eq!(response["ok"], true);
            response["data"]["entries"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|item| item["name"] == "model")
                .cloned()
                .collect::<Vec<_>>()
        };
        let names = inspect("catalog-a", "catalog-db");
        assert_eq!(names.len(), 2);
        let graph = names.iter().find(|item| item["type"] == "graph").unwrap();
        assert_eq!(graph["nodeCount"], count);
        for other in [
            inspect("catalog-a", "elsewhere"),
            inspect("catalog-b", "catalog-db"),
        ] {
            assert_eq!(other.len(), 1);
            assert_eq!(other[0]["type"], "component");
        }
        assert!(server.task_daemon().jobs().is_empty());
        assert!(catalog.get("model").is_some());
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

#[cfg(test)]
mod analytics_gql_tests {
    use super::ApplicationServer;
    use serde_json::{json, Value};

    fn call(server: &ApplicationServer, graph: &str, mut request: Value) -> Value {
        request["user"] = json!({"username":"oculus-gql"});
        request["databaseId"] = json!("oculus-test");
        request["graphName"] = json!(graph);
        server.dispatch(&request)
    }

    fn seed(graph: &str) -> ApplicationServer {
        let server = ApplicationServer::new();
        let response = call(
            &server,
            graph,
            json!({
                "facade":"graph_store", "op":"put",
                "snapshot":{"nodes":[10,30,90],"relationships":[
                    {"source":10,"target":30,"type":"REFERS_TO"},
                    {"source":90,"target":30,"type":"REFERS_TO"},
                    {"source":30,"target":90,"type":"KNOWS"}
                ]}
            }),
        );
        assert_eq!(response["ok"], true, "{response}");
        server
    }

    fn query(op: &str, statement: &str) -> Value {
        json!({"facade":"form_eval","op":op,
            "program":{"morph":{"patterns":["shell.analytics.gql","form.return"]}},
            "opInputs":{"analytics.gql":{"query":statement}}})
    }

    #[test]
    fn preview_then_evaluate_the_same_analytic_component() {
        let graph = "gql-preview";
        let server = seed(graph);
        let text = "MATCH (a)-[:REFERS_TO]->(b) RETURN b.id";
        let preview = call(&server, graph, query("preview", text));
        assert_eq!(
            preview["data"]["task"]["gdsl"]["components"],
            json!([
                {"component":"analytics.gql","intension":"analytic","mode":"stream","index":0,"requires":[]}
            ]),
            "{preview}"
        );
        assert!(!preview.to_string().contains(text));
        assert!(server.task_daemon().jobs().is_empty());
        let result = call(&server, graph, query("evaluate", text));
        let proof = &result["data"]["proof"];
        let form = &proof["programForm"];
        assert_eq!(
            form["linked_form"]["formId"],
            preview["data"]["linkedFormId"]
        );
        let job = &form["task_job_receipt"];
        assert_eq!(job["state"], "succeeded", "{job}");
        let receipt = &job["pipelineOutputs"][0]["rows"];
        assert_eq!(receipt["judgment"], "admitted");
        assert_eq!(receipt["artifactIds"], json!(["baseframe.gql.matches"]));
        assert_eq!(
            receipt["result"],
            json!({"column":"b.id","values":["30","30"],"rowCount":2,"truncated":false})
        );
        assert!(proof["serviceManifest"]["machines"]
            .as_array()
            .unwrap()
            .iter()
            .any(
                |m| m["serviceId"] == "form.shell" && m["components"][0]["name"] == "analytics.gql"
            ));
        for (statement, expected) in [
            ("MATCH (s)-[e:KNOWS]->(t) RETURN e.kind", json!(["KNOWS"])),
            ("MATCH (s)-[:ABSENT]->(t) RETURN s.id", json!([])),
        ] {
            let result = call(&server, graph, query("evaluate", statement));
            let job = &result["data"]["proof"]["programForm"]["task_job_receipt"];
            assert_eq!(
                job["pipelineOutputs"][0]["rows"]["result"]["values"], expected,
                "{job}"
            );
        }
    }

    #[test]
    fn earlier_gql_forms_keep_their_input_and_receipt_keys() {
        let graph = "gql-legacy";
        let server = seed(graph);
        let request = json!({"facade":"form_eval","op":"evaluate",
            "program":{"morph":{"patterns":["shell.oculus.gql","form.return"]}},
            "opInputs":{"oculus.gql":{"query":"MATCH (a)-[:REFERS_TO]->(b) RETURN b.id"}}});
        let result = call(&server, graph, request);
        let job = &result["data"]["proof"]["programForm"]["task_job_receipt"];
        let output = &job["pipelineOutputs"][0];
        assert_eq!(output["component"], "oculus.gql", "{result}");
        assert_eq!(output["rows"]["result"]["values"], json!(["30", "30"]));
    }

    #[test]
    fn invalid_requests_never_create_jobs() {
        let graph = "gql-negative";
        let server = seed(graph);
        for text in [
            "",
            "MATCH (a)-->(b) RETURN b.name",
            "MATCH (a)-->(b) RETURN a.id LIMIT 1",
            "MATCH (a)-->(b)-->(c) RETURN c.id",
            "MATCH (a:X)-->(b) RETURN a.id",
            "MATCH (a)-[a]->(b) RETURN a.id",
        ] {
            let result = call(&server, graph, query("preview", text));
            assert_eq!(result["ok"], false, "{result}");
        }
        let valid = query("evaluate", "MATCH (a)-->(b) RETURN b.id");
        for pattern in [
            "procedure.analytics.gql",
            "procedure.analytics.execute",
            "shell.analytics.unknown",
            "procedure.oculus.gql",
            "shell.oculus.unknown",
        ] {
            let mut request = valid.clone();
            request["program"]["morph"]["patterns"][0] = json!(pattern);
            let result = call(&server, graph, request);
            assert_eq!(result["ok"], false, "{result}");
        }
        let mut extra = valid;
        extra["opInputs"]["analytics.gql"]["workflow"] = json!("other");
        assert_eq!(call(&server, graph, extra)["ok"], false);
        assert!(server.task_daemon().jobs().is_empty());
    }

    #[test]
    fn receipt_is_bounded_and_retains_the_full_match_count() {
        let server = ApplicationServer::new();
        let graph = "gql-many";
        let links = (0..105)
            .map(|i| json!({"source": i, "target": 105, "type": "REFERS_TO"}))
            .collect::<Vec<_>>();
        let seed = call(
            &server,
            graph,
            json!({
                "facade":"graph_store","op":"put",
                "snapshot":{"nodes":(0..106).collect::<Vec<_>>(),"relationships":links}
            }),
        );
        assert_eq!(seed["ok"], true, "{seed}");
        let result = call(
            &server,
            graph,
            query("evaluate", "MATCH (s)-->(t) RETURN t.id"),
        );
        let job = &result["data"]["proof"]["programForm"]["task_job_receipt"];
        let projection = &job["pipelineOutputs"][0]["rows"]["result"];
        assert_eq!(projection["rowCount"], 105, "{job}");
        assert_eq!(projection["values"], json!(vec!["105"; 100]));
        assert_eq!(projection["truncated"], true);
    }
}
