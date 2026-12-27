//! Application adapter for previewing and evaluating one Form.

use super::context::FacadeContext;
use crate::applications::form::capability_source::FormCapabilitySource;
use crate::applications::form::capability_source::InMemoryDatasetCapabilitySource;
use crate::applications::form::evidence;
use crate::applications::form::hook_artifacts::parse_form_eval_hook_artifacts;
use crate::applications::form::program_gateway;
use crate::applications::form::service_registry;
use crate::applications::response::{err, ok};
use crate::applications::server::AppDaemon;
use crate::core::User;
use crate::form::{FormCatalog, FormRequest, PreparedForm};
use crate::projection::eval::algorithm::ExecutionMode;
use crate::types::graph_store::GraphStore;
use serde_json::Value;
use std::collections::HashMap;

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

/// Describe the prepared work without exporting component inputs, native
/// bindings, or a run handle. The prepared Form is dropped after this response.
fn preview_form(prepared: &PreparedForm<'_>) -> Value {
    let eval = prepared.evaluation();
    let frame = prepared.app_frame();
    let graph_name = frame.graph_name();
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
        let mut task = serde_json::json!({
            "graphName": graph_name,
            "nodeCount": intent.store().node_count(),
            "relationshipCount": intent.store().relationship_count(),
            "outputGraphName": intent.persist_as(),
            "stages": stages,
            "outputs": task.return_contract().outputs(),
            "gdsl": super::task_monitor::component_plan(&intent.component_plan()),
        });
        if let Some(review) = intent.pipeline_graph().model_review() {
            task["modelReview"] = review.clone();
        }
        task
    });
    let mut preview = serde_json::json!({
        "version": 1,
        "operator": "form_server.prepare",
        "linkedFormId": eval.linked_form_id,
        "state": eval.vm_lifecycle.state,
        "selectedForms": eval.plan.selected_forms,
        "logicBinding": prepared.logic_binding(),
        "graph": graph,
        "task": task,
    });
    // Report the actual VM decomposition, including its pending seventh
    // moment. Old Programs retain their original preview shape.
    if eval.contract.application_forms.iter().any(|app| {
        app.specifications.contains_key("principle.shape")
            && eval.plan.selected_forms.contains(&app.name)
    }) {
        preview["givenForms"] = serde_json::json!(eval.pre_eval.given_forms);
    }
    preview
}

pub(in crate::applications) fn handle_form_eval(
    request: &Value,
    ctx: &FacadeContext,
    agent: &AppDaemon,
    catalog: FormCatalog,
) -> Value {
    if let Some(response) =
        crate::applications::form::graphs::dispatch(&ctx.op, request, catalog.graphs().as_ref())
    {
        return response;
    }
    if ctx.op == "catalog" {
        return ok(&ctx.op, serde_json::json!(catalog.snapshot()));
    }
    if ctx.op == "saveCatalog" {
        // Always capture the ordinary owner's view, even on an admin request.
        let snapshot = agent.catalog(&ctx.db).snapshot();
        return match agent.catalog_file(&ctx.db).save(snapshot) {
            Ok(record) => ok(&ctx.op, serde_json::json!({"record": record})),
            Err(_) => err(
                &ctx.op,
                "CATALOG_SAVE_FAILED",
                "Cannot save this Form Catalog. Check the scope, Dataset manifest and storage.",
            ),
        };
    }
    if ctx.op == "savedCatalog" {
        return match agent.catalog_file(&ctx.db).read() {
            Ok(record) => ok(&ctx.op, serde_json::json!({"record": record})),
            Err(_) => err(
                &ctx.op,
                "CATALOG_READ_FAILED",
                "Cannot read the saved Form Catalog for this scope.",
            ),
        };
    }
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

    let server = agent.form_server();
    let prepared = match server.prepare_in(form_request, catalog) {
        Ok(prepared) => prepared,
        Err(error) => {
            return err(
                &ctx.op,
                "FORM_PROGRAM_ERROR",
                format!("Form Program {} failed: {error}", ctx.op),
            )
        }
    };
    if ctx.op == "preview" {
        return ok(&ctx.op, preview_form(&prepared));
    }
    // A later publication can replace the name while the job runs.
    // Report dimensions from the actual bound graph.
    let (node_count, relationship_count) = prepared
        .graph_intent()
        .map(|intent| {
            (
                intent.store().node_count(),
                intent.store().relationship_count(),
            )
        })
        .unwrap_or((0, 0));
    let print = match prepared.run() {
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
