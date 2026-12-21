//! Form Preparation under FormServer. Each call has its own evaluation
//! and evidence, kept outside the AppFrame. No managed run exists until
//! the caller consumes the server's PreparedForm.

use std::collections::HashMap;
use std::sync::Arc;

use serde_json::Value;

use super::catalog::{bind_graph, resolve_operation, FormCatalog};
use super::evaluation::{appearance_from_input, FormEvalResult};
use super::frame::{AppFrame, GraphProgram};
use super::runtime::FormRuntime;
use super::{
    FormPrint, FormRequest, FormServer, FormServerError, FormVmOperationKind, LinkedExecutableForm,
    LogicBinding,
};
use crate::collections::dataset::core::DatasetOrb;
use crate::collections::graphframe::{GraphExecutionIntent, GraphProcedureExpr};
use crate::projection::eval::algorithm::ExecutionMode;
use crate::shell::OculusPipeline;
use crate::task::frame::TaskFrame;
use crate::types::catalog::GraphCatalog;

/// One invocation of FormServer. The caller may inspect it, run it once
/// or drop it. Only the server that prepared it can judge its return.
#[must_use = "call run to execute this Form"]
pub struct PreparedForm<'server> {
    server: &'server FormServer,
    evaluation: FormEvalResult,
    runtime: FormRuntime,
    catalog: FormCatalog,
}

impl PreparedForm<'_> {
    /// Inspect the same linked executable and lifecycle that will be run.
    pub fn evaluation(&self) -> &FormEvalResult {
        &self.evaluation
    }

    pub fn logic_binding(&self) -> Option<&LogicBinding> {
        self.evaluation.executable.features.logic_binding.as_ref()
    }

    /// Inspect the execution separately from the Form that governs it.
    pub fn app_frame(&self) -> &AppFrame {
        self.runtime.app_frame()
    }

    pub fn graph_intent(&self) -> Option<&GraphExecutionIntent> {
        self.app_frame().graph_intent()
    }

    pub fn task_frame(&self) -> Option<&TaskFrame<GraphExecutionIntent>> {
        self.app_frame().task_frame()
    }

    pub fn run(self) -> Result<FormPrint, FormServerError> {
        self.run_with_dataset().map(|(print, _)| print)
    }

    pub fn run_with_dataset(self) -> Result<(FormPrint, Option<DatasetOrb>), FormServerError> {
        self.server
            .run_prepared(self.evaluation, self.runtime, self.catalog)
    }
}

impl FormServer {
    /// Link and plan one Form without registering a run or submitting a job.
    pub fn prepare(
        &self,
        request: FormRequest,
        catalog: Arc<dyn GraphCatalog>,
    ) -> Result<PreparedForm<'_>, FormServerError> {
        let catalog = FormCatalog::native(&request.username, catalog);
        self.prepare_in(request, catalog)
    }

    /// Inspect, prepare and execute using the same live resource providers.
    pub fn prepare_in(
        &self,
        request: FormRequest,
        catalog: FormCatalog,
    ) -> Result<PreparedForm<'_>, FormServerError> {
        self.prepare_form(request, catalog, None)
    }

    /// Bind native Oculus workflows to this AppFrame's graph plan only.
    pub fn prepare_with_oculus(
        &self,
        request: FormRequest,
        catalog: Arc<dyn GraphCatalog>,
        pipeline: OculusPipeline,
    ) -> Result<PreparedForm<'_>, FormServerError> {
        let catalog = FormCatalog::native(&request.username, catalog);
        self.prepare_form(request, catalog, Some(pipeline))
    }

    /// Link the program and bind inputs here. Only typed graph instructions
    /// cross into AppFrame. Relate its work back to the declarations here.
    fn prepare_form(
        &self,
        request: FormRequest,
        catalog: FormCatalog,
        oculus: Option<OculusPipeline>,
    ) -> Result<PreparedForm<'_>, FormServerError> {
        if request.username != catalog.owner() {
            return Err(FormServerError::Runtime(
                "Form owner does not match the catalog owner".into(),
            ));
        }
        let FormRequest {
            program,
            default_input,
            op_inputs,
            username,
            execution_mode,
        } = request;
        let evaluation =
            self.evaluate_with_appearance(program, appearance_from_input(&default_input))?;
        let graph = compile_graph(
            &evaluation.executable,
            &default_input,
            &op_inputs,
            execution_mode,
            oculus,
            catalog.graphs().as_ref(),
        )
        .map_err(FormServerError::Runtime)?;
        let app_frame = AppFrame::from_program(graph).map_err(FormServerError::Runtime)?;
        let runtime = FormRuntime::new(&evaluation.executable, &username, app_frame)
            .map_err(FormServerError::Runtime)?;
        Ok(PreparedForm {
            server: self,
            evaluation,
            runtime,
            catalog,
        })
    }
}

pub(super) fn compile_graph(
    executable: &LinkedExecutableForm,
    default_input: &Value,
    op_inputs: &HashMap<String, Value>,
    execution_mode: ExecutionMode,
    oculus: Option<OculusPipeline>,
    graphs: &dyn GraphCatalog,
) -> Result<Option<GraphProgram>, String> {
    let mut name = None;
    let mut task_concurrency = None;
    let mut procedures = Vec::new();
    for candidate in &executable.operations {
        match &candidate.kind {
            FormVmOperationKind::DetermineGraph { .. } => {
                name = Some(graph_name(default_input)?);
            }
            FormVmOperationKind::ConstituteTask { .. } => {
                if name.is_none() {
                    return Err("TaskFrame constitution requires a prior GraphFrame plan".into());
                }
                task_concurrency = Some(
                    default_input
                        .get("concurrency")
                        .and_then(Value::as_u64)
                        .and_then(|value| usize::try_from(value).ok())
                        .unwrap_or(1)
                        .max(1),
                );
            }
            FormVmOperationKind::ExecuteTask { .. } if task_concurrency.is_none() => {
                return Err("Task execution requires a prior GraphFrame plan".into());
            }
            FormVmOperationKind::InvokeOperator { service, operator } => {
                if let Some(procedure) =
                    compile_procedure(service, operator, op_inputs, execution_mode)?
                {
                    procedures.push(procedure);
                }
            }
            _ => {}
        }
    }
    let output = default_input
        .get("outputGraphName")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned);
    let Some(name) = name else { return Ok(None) };
    Ok(Some(GraphProgram {
        store: bind_graph(graphs, name)?,
        name: name.to_owned(),
        procedures,
        output,
        task_concurrency,
        oculus,
    }))
}

fn compile_procedure(
    service: &str,
    operator: &str,
    op_inputs: &HashMap<String, Value>,
    execution_mode: ExecutionMode,
) -> Result<Option<GraphProcedureExpr>, String> {
    let Some(component) = resolve_operation(service, operator)? else {
        return Ok(None);
    };
    let name = component.name();
    let default_mode = if service == "form.algorithms" || component.supports(execution_mode) {
        execution_mode
    } else {
        component.modes()[0]
    };
    // An operator's inputs may name its own mode; the rest is its
    // Component's configuration.
    let inputs = op_inputs.get(name).and_then(Value::as_object);
    let mode = match inputs.and_then(|inputs| inputs.get("mode")) {
        Some(Value::String(mode)) => ExecutionMode::from_name(mode)
            .ok_or_else(|| format!("operator `{name}` names unknown mode `{mode}`"))?,
        Some(other) => {
            return Err(format!(
                "operator `{name}` mode must be a name, not {other}"
            ))
        }
        None => default_mode,
    };
    let mut procedure = GraphProcedureExpr::new(name, mode);
    for (key, value) in inputs.into_iter().flatten() {
        if key != "mode" {
            procedure = procedure.with_input(key, value.clone());
        }
    }
    Ok(Some(procedure))
}

fn graph_name(default_input: &Value) -> Result<&str, String> {
    default_input
        .get("graphName")
        .or_else(|| default_input.get("graph_name"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .ok_or_else(|| "DetermineGraph requires default_input.graphName".to_string())
}
