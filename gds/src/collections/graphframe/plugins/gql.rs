//! A read-only Oculus workflow over the graph selected for a Shell call.
//! Preparation checks only the query. Projection and collection happen in the task.
pub(super) mod stage;
use super::{GraphWorkflow, PreparedWorkflow};
use crate::collections::dataset::base_frame::api::{
    AstNode, BaseFrame, GraphSources, KnowledgeGraph, GQL_COMPONENT,
};
use crate::shell::SML_OUTPUT;
use serde_json::{json, Value};
use std::sync::Arc;

use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::core::{
    bus::ConceptEnvelope, DatasetArtifactKind, DatasetConcept, DatasetEmpiricalConcept,
    DatasetLanguagePlugin, DatasetOrb, DatasetPluginArtifact, DatasetPluginCapabilities,
    DatasetPluginError, DatasetPluginErrorClass, DatasetPluginOperation, DatasetPluginPayload,
    DatasetPluginRequest, DatasetPluginResponse, DatasetPluginValidationReport,
    DatasetPluginValidationRequest, DatasetRationalConcept, FrameObject,
};
use crate::collections::dataset::oculus::OculusHandle;
use crate::collections::graphframe::gql::parse_match;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::{DefaultGraphStore, GraphStore};

pub(super) const WORKFLOW_SPEC: GraphWorkflow = GraphWorkflow {
    name: GQL_COMPONENT,
    output: OUTPUT,
    prepare: |settings| {
        let text = settings
            .get("query")
            .and_then(Value::as_str)
            .ok_or("analytics.gql requires a query string")?;
        let query = match settings.get("source") {
            None if settings.len() == 1 => GqlQuery::parse(text)?,
            Some(Value::String(source)) if settings.len() == 2 && source == SML_OUTPUT => {
                let (ast, fields) = stage::compile(text)?;
                GqlQuery {
                    ast,
                    fields,
                    stage: true,
                }
            }
            _ => {
                return Err(format!(
                    "Supply only a query and optionally source {SML_OUTPUT}"
                ))
            }
        };
        Ok(Box::new(query))
    },
};
pub(crate) const OUTPUT: &str = "baseframe.gql.matches";
const PLUGIN: &str = "graphframe.gql";
const WORKFLOW: &str = "baseframe.gql";

struct GqlQuery {
    ast: AstNode,
    fields: Vec<String>,
    stage: bool,
}

struct BoundMatch {
    ast: AstNode,
    sources: GraphSources,
    stage: bool,
}

impl GqlQuery {
    fn parse(text: &str) -> Result<Self, String> {
        let query = parse_match(text).map_err(|e| e.to_string())?;
        let [link] = query.links.as_slice() else {
            return Err("The topology view supports one link per MATCH".into());
        };
        if query.start.label.is_some() || link.target.label.is_some() {
            return Err("The topology view has no node labels".into());
        }
        let field = &query.projection;
        if link.variable.as_ref() == Some(&query.start.variable)
            || link.variable.as_ref() == Some(&link.target.variable)
        {
            return Err("Use different names for nodes and links".into());
        }
        if link.variable.as_ref() == Some(&field.variable) {
            if !matches!(field.name.as_str(), "source" | "target" | "kind") {
                return Err("Select source, target or kind from a link".into());
            }
        } else if field.name != "id" {
            return Err("Select id from a node".into());
        }
        let fields = vec![format!("{}.{}", field.variable, field.name)];
        Ok(Self {
            ast: query.into(),
            fields,
            stage: false,
        })
    }
}

impl PreparedWorkflow for GqlQuery {
    fn meta_input(&self) -> Option<&'static str> {
        self.stage.then_some(SML_OUTPUT)
    }

    fn result(&self, dataset: &DatasetOrb) -> Result<Value, String> {
        // Keep the complete table in the Dataset. Bound the JSON receipt.
        let table = dataset
            .artifact(OUTPUT)
            .ok_or("Missing GQL result")?
            .table();
        if self.stage {
            let mut columns = Vec::new();
            for column in table.dataframe().columns() {
                let values: Vec<_> = column
                    .str()
                    .map_err(|e| e.to_string())?
                    .iter()
                    .take(100)
                    .collect();
                columns.push(json!({"name":column.name().as_str(),"values":values}));
            }
            return Ok(
                json!({"source":SML_OUTPUT, "columns":columns, "rowCount": table.row_count(),
                "truncated": table.row_count() > 100}),
            );
        }
        let column = table
            .dataframe()
            .columns()
            .first()
            .ok_or("Missing projection")?;
        let values: Vec<_> = column
            .str()
            .map_err(|e| e.to_string())?
            .iter()
            .take(100)
            .collect();
        Ok(json!({
            "column": column.name().as_str(), "values": values,
            "rowCount": table.row_count(), "truncated": table.row_count() > values.len(),
        }))
    }

    fn bind(
        &self,
        store: &DefaultGraphStore,
        world: &mut Option<DatasetOrb>,
    ) -> Result<ConceptEnvelope, String> {
        let (dataset, sources, source) = if self.stage {
            let dataset = world.as_mut().ok_or("Missing SML Dataset")?;
            let Some(FrameObject::Meta(stage)) =
                dataset.artifact(SML_OUTPUT).and_then(|a| a.frame())
            else {
                return Err(format!("Expected a MetaFrame in {SML_OUTPUT}"));
            };
            let sources = stage.typed_stage_sources().map_err(|e| e.to_string())?;
            (dataset, sources, SML_OUTPUT)
        } else {
            let graph = topology(store)?;
            let dataset =
                world.get_or_insert_with(|| DatasetOrb::named(WORKFLOW, graph.nodes().clone()));
            (dataset, graph.sources(), "graphstore")
        };
        if dataset.artifact(OUTPUT).is_some() {
            return Err(format!("Dataset already contains {OUTPUT}"));
        }
        OculusHandle::new()
            .register_plugin(dataset, Arc::new(GqlPlugin))
            .map_err(|e| e.to_string())?;
        // Both Shell readers build a single chain wrapped by a projection
        // and an optional predicate. Report the pattern actually executed.
        let arrowless = std::iter::successors(Some(&self.ast), |n| n.children().next())
            .any(|n| matches!(n, AstNode::Match { links, .. } if links.iter().any(|l| l.direction.is_none())));
        let mut request = DatasetPluginRequest::new(
            PLUGIN,
            DatasetPluginOperation::Execute,
            DatasetConcept::new(
                DatasetRationalConcept::new(
                    if self.stage {
                        "metaframe.stage"
                    } else {
                        "graph.topology"
                    },
                    self.fields.iter().cloned().map(Into::into).collect(),
                    "baseframe.match",
                ),
                DatasetEmpiricalConcept::new(
                    source,
                    "gql",
                    if arrowless {
                        "undirected.match"
                    } else {
                        "directed.match"
                    },
                ),
            ),
            DatasetPluginValidationRequest::new(
                "gql",
                WORKFLOW,
                DatasetPluginPayload::typed(BoundMatch {
                    ast: self.ast.clone(),
                    sources,
                    stage: self.stage,
                }),
            ),
        )
        .with_output_artifact(OUTPUT);
        if let Some(input) = self.meta_input() {
            request = request.with_input_artifact(input);
        }
        Ok(ConceptEnvelope::from_request(request))
    }
}

// A GraphStore may map sparse original IDs into a dense internal space.
// Preserve the originals as strings, including values beyond JS integer precision.
fn topology(store: &DefaultGraphStore) -> Result<KnowledgeGraph, String> {
    let graph = store.get_graph();
    let ids = (0..graph.node_count())
        .map(|i| {
            let mapped = MappedNodeId::try_from(i).map_err(|e| e.to_string())?;
            graph
                .to_original_node_id(mapped)
                .map(|id| id.get().to_string())
                .ok_or_else(|| format!("Missing original ID for node {i}"))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let mut kinds = Vec::new();
    let mut sources = Vec::new();
    let mut targets = Vec::new();
    let mut types: Vec<_> = store.relationship_types().into_iter().collect();
    types.sort_by(|a, b| a.name().cmp(b.name()));
    for kind in types {
        let view = store
            .get_graph_with_types(&[kind.clone()].into_iter().collect())
            .map_err(|e| e.to_string())?;
        for i in 0..view.node_count() {
            let mapped = MappedNodeId::try_from(i).map_err(|e| e.to_string())?;
            let source = view
                .to_original_node_id(mapped)
                .ok_or("Missing link source")?;
            for cursor in view.stream_relationships(mapped, f64::NAN) {
                let target = view
                    .to_original_node_id(cursor.target_id())
                    .ok_or("Missing link target")?;
                sources.push(source.get().to_string());
                targets.push(target.get().to_string());
                kinds.push(kind.name().to_owned());
            }
        }
    }
    let edges: Vec<_> = (0..sources.len()).map(|i| i.to_string()).collect();
    let nodes = polars::df!("id" => ids).map_err(|e| e.to_string())?;
    let links =
        polars::df!("id" => edges, "source" => sources, "target" => targets, "kind" => kinds)
            .map_err(|e| e.to_string())?;
    KnowledgeGraph::new(GDSDataFrame::new(nodes), GDSDataFrame::new(links))
        .map_err(|e| e.to_string())
}

struct GqlPlugin;

impl DatasetLanguagePlugin for GqlPlugin {
    fn plugin_id(&self) -> &'static str {
        PLUGIN
    }
    fn language_id(&self) -> &'static str {
        "gql"
    }
    fn capabilities(&self) -> DatasetPluginCapabilities {
        DatasetPluginCapabilities::new(vec![DatasetPluginOperation::Execute])
            .with_produces(vec![DatasetArtifactKind::Table])
            .with_polars_lazy(true)
    }

    fn validate(
        &self,
        request: &DatasetPluginValidationRequest,
    ) -> Result<DatasetPluginValidationReport, DatasetPluginError> {
        if request.language_id != self.language_id()
            || request.workflow_id != WORKFLOW
            || request.payload.downcast_ref::<BoundMatch>().is_none()
        {
            return Err(DatasetPluginError::new(
                DatasetPluginErrorClass::InvalidPayload,
                "Expected a checked MATCH and its graph",
            ));
        }
        Ok(DatasetPluginValidationReport::success(
            PLUGIN,
            if request
                .payload
                .downcast_ref::<BoundMatch>()
                .is_some_and(|m| m.stage)
            {
                "MATCH over a fitted MetaFrame"
            } else {
                "Directed MATCH over GraphStore topology"
            },
        ))
    }

    fn execute(
        &self,
        request: &DatasetPluginRequest,
    ) -> Result<DatasetPluginResponse, DatasetPluginError> {
        let report = self.validate(&request.validation)?;
        let query = request
            .validation
            .payload
            .downcast_ref::<BoundMatch>()
            .expect("validated GQL payload");
        let result = BaseFrame::match_pattern(&query.ast, &query.sources).map_err(|e| {
            DatasetPluginError::new(DatasetPluginErrorClass::PluginExecution, e.to_string())
        })?;
        let table = result.node().dataframe();
        Ok(DatasetPluginResponse::new(
            request.operation,
            report.with_fact("matches", table.row_count().to_string()),
        )
        .with_artifact(DatasetPluginArtifact::from_frame(
            OUTPUT,
            FrameObject::Base(Arc::new(result)),
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projection::eval::algorithm::ExecutionMode;
    use crate::shell::{ShellEvaluator, ShellPlan};
    use crate::types::random::{RandomGraphConfig, RandomRelationshipConfig};

    #[test]
    fn native_dataset_keeps_every_match_while_the_receipt_is_bounded() {
        let graph = Arc::new(
            DefaultGraphStore::random(&RandomGraphConfig {
                seed: Some(11),
                node_count: 32,
                relationships: vec![RandomRelationshipConfig::new("LINK", 0.5)],
                ..RandomGraphConfig::default()
            })
            .unwrap(),
        );
        let plan = ShellPlan::new()
            .call(WORKFLOW_SPEC.name, ExecutionMode::Stream)
            .unwrap()
            .with("query", "MATCH (a)-[e]->(b) RETURN e.source")
            .finish();
        let run = ShellEvaluator::new("gql")
            .run(&plan, graph.clone())
            .unwrap();
        let dataset = run.dataset.unwrap();
        let matches = dataset.artifact(OUTPUT).unwrap().table();
        assert_eq!(matches.row_count(), graph.relationship_count());
        assert!(matches.row_count() > 100);
        assert!(Arc::ptr_eq(&graph, &run.graph));
        let result = &run.calls[0].output["result"];
        assert_eq!(result["values"].as_array().unwrap().len(), 100);
        assert_eq!(result["truncated"], true);
    }
}
