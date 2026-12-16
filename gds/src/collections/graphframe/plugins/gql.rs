//! A read-only Oculus workflow over the graph selected for a Shell call.
//! Preparation checks only the query. Projection and collection happen in the task.
use super::{GraphWorkflow, PreparedWorkflow};
use serde_json::{json, Value};
use std::sync::Arc;

use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::base_frame::{kg::KnowledgeGraph, BaseFrame};
use crate::collections::dataset::core::{
    bus::ConceptEnvelope, DatasetArtifactKind, DatasetArtifactProfile, DatasetConcept,
    DatasetEmpiricalConcept, DatasetLanguagePlugin, DatasetOrb, DatasetPluginArtifact,
    DatasetPluginCapabilities, DatasetPluginError, DatasetPluginErrorClass, DatasetPluginOperation,
    DatasetPluginPayload, DatasetPluginRequest, DatasetPluginResponse,
    DatasetPluginValidationReport, DatasetPluginValidationRequest, DatasetRationalConcept,
};
use crate::collections::dataset::oculus::OculusHandle;
use crate::collections::graphframe::gql::{parse_match, MatchQuery};
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::{DefaultGraphStore, GraphStore};

pub(super) const WORKFLOW_SPEC: GraphWorkflow = GraphWorkflow {
    name: "analytics.gql",
    output: OUTPUT,
    prepare: |settings| {
        let text = settings
            .get("query")
            .and_then(Value::as_str)
            .filter(|_| settings.len() == 1)
            .ok_or("analytics.gql requires only a query string")?;
        Ok(Box::new(GqlQuery::parse(text)?))
    },
};
const OUTPUT: &str = "baseframe.gql.matches";
const PLUGIN: &str = "graphframe.gql";
const WORKFLOW: &str = "baseframe.gql";

struct GqlQuery(MatchQuery);

impl GqlQuery {
    fn parse(text: &str) -> Result<Self, String> {
        let query = parse_match(text).map_err(|e| e.to_string())?;
        let [link] = query.links.as_slice() else {
            return Err("The topology view supports one directed link per MATCH".into());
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
        Ok(Self(query))
    }
}

impl PreparedWorkflow for GqlQuery {
    fn result(&self, dataset: &DatasetOrb) -> Result<Value, String> {
        // Keep the complete table in the Dataset. Bound the JSON receipt.
        let table = dataset
            .artifact(OUTPUT)
            .ok_or("Missing GQL result")?
            .table();
        let column = table
            .dataframe()
            .columns()
            .first()
            .ok_or("Missing projection")?;
        let values: Vec<_> = column
            .str()
            .map_err(|e| e.to_string())?
            .into_iter()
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
        let graph = topology(store)?;
        let dataset =
            world.get_or_insert_with(|| DatasetOrb::named(WORKFLOW, graph.nodes().clone()));
        if dataset.artifact(OUTPUT).is_some() {
            return Err(format!("Dataset already contains {OUTPUT}"));
        }
        OculusHandle::new()
            .register_plugin(dataset, Arc::new(GqlPlugin))
            .map_err(|e| e.to_string())?;
        let field = &self.0.projection;
        let request = DatasetPluginRequest::new(
            PLUGIN,
            DatasetPluginOperation::Execute,
            DatasetConcept::new(
                DatasetRationalConcept::new(
                    "graph.topology",
                    vec![format!("{}.{}", field.variable, field.name).into()],
                    "baseframe.match",
                ),
                DatasetEmpiricalConcept::new("graphstore", "gql", "directed.match"),
            ),
            DatasetPluginValidationRequest::new(
                "gql",
                WORKFLOW,
                DatasetPluginPayload::typed((self.0.clone(), graph)),
            ),
        )
        .with_output_artifact(OUTPUT);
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
            || request
                .payload
                .downcast_ref::<(MatchQuery, KnowledgeGraph)>()
                .is_none()
        {
            return Err(DatasetPluginError::new(
                DatasetPluginErrorClass::InvalidPayload,
                "Expected a checked MATCH and its graph",
            ));
        }
        Ok(DatasetPluginValidationReport::success(
            PLUGIN,
            "Directed MATCH over GraphStore topology",
        ))
    }

    fn execute(
        &self,
        request: &DatasetPluginRequest,
    ) -> Result<DatasetPluginResponse, DatasetPluginError> {
        let report = self.validate(&request.validation)?;
        let (query, graph) = request
            .validation
            .payload
            .downcast_ref::<(MatchQuery, KnowledgeGraph)>()
            .expect("validated GQL payload");
        let result =
            BaseFrame::match_pattern(&query.clone().into(), &graph.sources()).map_err(|e| {
                DatasetPluginError::new(DatasetPluginErrorClass::PluginExecution, e.to_string())
            })?;
        let table = result.node().dataframe();
        Ok(DatasetPluginResponse::new(
            request.operation,
            report.with_fact("matches", table.row_count().to_string()),
        )
        .with_artifact(DatasetPluginArtifact::new(
            OUTPUT,
            table.clone(),
            DatasetArtifactProfile::new(DatasetArtifactKind::Table),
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
