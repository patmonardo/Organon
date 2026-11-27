use crate::procedures::pipelines::PipelinesProcedureFacade;
use crate::procedures::pipelines::{AnyMap, LocalPipelinesProcedureFacade};
use crate::shell::builtin_component;
use crate::shell::ShellComponentCall;
use crate::types::graph_store::DefaultGraphStore;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;

use super::inputs::optional_str;
use super::inputs::required_string;
use super::inputs::{optional_bool, optional_object};
use super::ShellPipelineProcedure;
use super::ShellProcedureBinding;
use super::ShellProcedureError;
use super::ShellProcedureResult;

pub(super) fn bind_pipeline(
    facade: Arc<LocalPipelinesProcedureFacade>,
    store: &Arc<DefaultGraphStore>,
    call: &ShellComponentCall,
) -> Result<ShellProcedureBinding, ShellProcedureError> {
    let component = builtin_component(call.component.as_str())
        .ok_or(ShellProcedureError::UnknownComponent(call.component))?
        .descriptor();

    if !component.supports(call.mode) {
        return Err(ShellProcedureError::UnsupportedMode {
            component: component.id,
            mode: call.mode,
        });
    }

    let procedure = match component.alias {
        "create_link_prediction_pipeline" => ShellPipelineProcedure::CreateLinkPrediction {
            pipeline_name: required_string(call, "pipelineName", &["pipeline_name"])?,
        },
        "create_node_classification_pipeline" => ShellPipelineProcedure::CreateNodeClassification {
            pipeline_name: required_string(call, "pipelineName", &["pipeline_name"])?,
        },
        "create_node_regression_pipeline" => ShellPipelineProcedure::CreateNodeRegression {
            pipeline_name: required_string(call, "pipelineName", &["pipeline_name"])?,
        },
        "train_node_classification" | "stream_node_classification" => {
            let graph_name = required_string(call, "graphName", &["graph_name"])?;
            let catalog_store = facade.graph_catalog().get(&graph_name).ok_or_else(|| {
                crate::projection::eval::algorithm::AlgorithmError::Graph(format!(
                    "Graph not found: {graph_name}"
                ))
            })?;
            if !Arc::ptr_eq(store, &catalog_store) {
                return Err(ShellProcedureError::ObjectiveStoreMismatch);
            }
            let configuration: AnyMap = optional_object(call, "configuration", &[])?
                .ok_or(ShellProcedureError::MissingInput("configuration"))?
                .iter()
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect();
            if component.alias == "train_node_classification" {
                ShellPipelineProcedure::TrainNodeClassification {
                    graph_name,
                    configuration,
                }
            } else {
                ShellPipelineProcedure::StreamNodeClassification {
                    graph_name,
                    configuration,
                }
            }
        }
        "list_pipelines" => ShellPipelineProcedure::List {
            pipeline_name: optional_str(call, "pipelineName", &["pipeline_name"])?
                .map(str::to_string),
        },
        "pipeline_exists" => ShellPipelineProcedure::Exists {
            pipeline_name: required_string(call, "pipelineName", &["pipeline_name"])?,
        },
        "drop_pipeline" => ShellPipelineProcedure::Drop {
            pipeline_name: required_string(call, "pipelineName", &["pipeline_name"])?,
            fail_if_missing: optional_bool(call, "failIfMissing", &["fail_if_missing"])?
                .unwrap_or(true),
        },
        _ => return Err(ShellProcedureError::UnboundComponent(component.id)),
    };

    Ok(ShellProcedureBinding::Pipeline {
        component: component.id,
        mode: call.mode,
        facade,
        procedure,
    })
}

pub(super) fn invoke_pipeline(
    facade: &LocalPipelinesProcedureFacade,
    procedure: ShellPipelineProcedure,
) -> Result<ShellProcedureResult, ShellProcedureError> {
    Ok(match procedure {
        ShellPipelineProcedure::CreateLinkPrediction { pipeline_name } => {
            ShellProcedureResult::LinkPredictionPipeline(
                facade.link_prediction().create_pipeline(&pipeline_name),
            )
        }
        ShellPipelineProcedure::CreateNodeClassification { pipeline_name } => {
            ShellProcedureResult::NodePipeline(
                facade.node_classification().create_pipeline(&pipeline_name),
            )
        }
        ShellPipelineProcedure::CreateNodeRegression { pipeline_name } => {
            ShellProcedureResult::NodePipeline(
                facade.node_regression().create_pipeline(&pipeline_name),
            )
        }
        ShellPipelineProcedure::TrainNodeClassification {
            graph_name,
            configuration,
        } => invoke_node_classification(|| {
            ShellProcedureResult::NodeClassificationTrain(
                facade
                    .node_classification()
                    .train(&graph_name, configuration),
            )
        })?,
        ShellPipelineProcedure::StreamNodeClassification {
            graph_name,
            configuration,
        } => invoke_node_classification(|| {
            ShellProcedureResult::NodeClassificationStream(
                facade
                    .node_classification()
                    .stream(&graph_name, configuration),
            )
        })?,
        ShellPipelineProcedure::List { pipeline_name } => ShellProcedureResult::PipelineCatalog(
            facade.list(
                pipeline_name
                    .as_deref()
                    .unwrap_or(LocalPipelinesProcedureFacade::NO_VALUE),
            ),
        ),
        ShellPipelineProcedure::Exists { pipeline_name } => {
            ShellProcedureResult::PipelineExists(facade.exists(&pipeline_name))
        }
        ShellPipelineProcedure::Drop {
            pipeline_name,
            fail_if_missing,
        } => ShellProcedureResult::PipelineCatalog(facade.drop(&pipeline_name, fail_if_missing)),
    })
}

// The native facade reports execution failures by panicking. Convert them into
// a Shell error so the TaskDaemon can close the job with a failure receipt.
fn invoke_node_classification(
    call: impl FnOnce() -> ShellProcedureResult,
) -> Result<ShellProcedureResult, ShellProcedureError> {
    catch_unwind(AssertUnwindSafe(call)).map_err(|error| {
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap_or("Node Classification Procedure failed");
        crate::projection::eval::algorithm::AlgorithmError::Execution(message.to_owned()).into()
    })
}
