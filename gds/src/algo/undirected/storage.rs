//! ToUndirected storage runtime.
//!
//! Translation source: `org.neo4j.gds.undirected.ToUndirectedAlgorithmFactory`.
//!
//! Builds a graph view for the requested relationship type and invokes the
//! computation runtime to produce an undirected projection.

use super::spec::{ToUndirectedConfig, ToUndirectedResult, ToUndirectedStats};
use super::ToUndirectedComputationRuntime;
use crate::core::Aggregation as CoreAggregation;
use crate::projection::{Orientation, RelationshipType};
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::ProgressTracker;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::{GraphName, GraphStore, ShellStoreControl};
use crate::types::properties::relationship::{
    DefaultRelationshipPropertyValues, RelationshipPropertyValues,
};
use crate::types::schema::{
    Aggregation as SchemaAggregation, Direction, PropertySchemaTrait, RelationshipPropertySchema,
};
use crate::types::{DefaultValue, ValueType};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

pub struct ToUndirectedStorageRuntime {
    concurrency: usize,
}

struct UndirectedProjection {
    outgoing: Vec<Vec<MappedNodeId>>,
    original_edges: Vec<(u64, u64)>,
    properties: Vec<(RelationshipPropertySchema, Vec<f64>)>,
}

impl ToUndirectedStorageRuntime {
    pub fn new(concurrency: usize) -> Self {
        Self { concurrency }
    }

    pub fn compute<Store>(
        &self,
        graph_store: &Store,
        config: &ToUndirectedConfig,
        computation: &mut ToUndirectedComputationRuntime,
    ) -> Result<ToUndirectedResult<Store>, String>
    where
        Store: GraphStore + ShellStoreControl,
    {
        let termination_flag = TerminationFlag::running_true();
        let mut progress_tracker = crate::task::progress::NoopProgressTracker;
        self.compute_with_controls(
            graph_store,
            config,
            computation,
            &termination_flag,
            &mut progress_tracker,
        )
    }

    pub fn compute_with_controls<Store>(
        &self,
        graph_store: &Store,
        config: &ToUndirectedConfig,
        computation: &mut ToUndirectedComputationRuntime,
        termination_flag: &TerminationFlag,
        progress_tracker: &mut dyn ProgressTracker,
    ) -> Result<ToUndirectedResult<Store>, String>
    where
        Store: GraphStore + ShellStoreControl,
    {
        if self.concurrency == 0 {
            return Err("concurrency must be greater than zero".into());
        }

        progress_tracker.begin_subtask();
        let result = Self::plan(
            graph_store,
            config,
            computation,
            termination_flag,
            progress_tracker,
        )
        .and_then(|plan| Self::materialize(graph_store, config, plan));

        match &result {
            Ok(_) => progress_tracker.end_subtask(),
            Err(_) => progress_tracker.end_subtask_with_failure(),
        }

        result
    }

    fn plan(
        graph_store: &(impl crate::types::graph_store::GraphStoreRead + ?Sized),
        config: &ToUndirectedConfig,
        computation: &ToUndirectedComputationRuntime,
        termination_flag: &TerminationFlag,
        progress_tracker: &mut dyn ProgressTracker,
    ) -> Result<UndirectedProjection, String> {
        config.validate()?;
        let source_relationship_type = RelationshipType::of(&config.relationship_type);
        let rels = HashSet::from([source_relationship_type.clone()]);
        let property_schemas =
            relationship_property_schemas(graph_store, &source_relationship_type, config)?;
        progress_tracker.set_volume(
            graph_store
                .node_count()
                .saturating_mul(property_schemas.len().saturating_add(1)),
        );
        if !termination_flag.running() {
            return Err("ToUndirected terminated".to_string());
        }

        let graph = graph_store
            .get_graph_with_types_and_orientation(&rels, Orientation::Natural)
            .map_err(|e| {
                format!(
                    "failed to build graph for relationship type '{}': {e}",
                    config.relationship_type
                )
            })?;

        let edges = computation.compute_with_controls(
            graph.as_ref(),
            &config.mutate_relationship_type,
            termination_flag,
            |done| progress_tracker.log_progress(done),
        )?;
        let outgoing = build_outgoing(graph_store.node_count(), edges)?;
        let mapped_edges: Vec<(MappedNodeId, MappedNodeId)> = outgoing
            .iter()
            .enumerate()
            .flat_map(|(source, targets)| {
                let source = MappedNodeId::try_from(source)
                    .expect("graph node count must fit the mapped ID domain");
                targets.iter().map(move |target| (source, *target))
            })
            .collect();
        let edges_for_result = mapped_edges
            .iter()
            .map(|&(source, target)| {
                let source = graph
                    .to_original_node_id(source)
                    .ok_or_else(|| format!("mapped node {source} has no original node ID"))?;
                let target = graph
                    .to_original_node_id(target)
                    .ok_or_else(|| format!("mapped node {target} has no original node ID"))?;
                Ok((
                    u64::try_from(source.get()).map_err(|_| {
                        format!("original node ID {source} cannot be represented in the result")
                    })?,
                    u64::try_from(target.get()).map_err(|_| {
                        format!("original node ID {target} cannot be represented in the result")
                    })?,
                ))
            })
            .collect::<Result<Vec<_>, String>>()?;

        let target_schemas = target_property_schemas(&property_schemas, config);
        let mut properties = Vec::with_capacity(property_schemas.len());
        for (source_schema, target_schema) in property_schemas.iter().zip(target_schemas) {
            let values = aggregate_property_values(
                graph_store,
                computation,
                &rels,
                &source_relationship_type,
                source_schema,
                effective_core_aggregation(config, source_schema),
                &mapped_edges,
                termination_flag,
                progress_tracker,
            )?;
            properties.push((target_schema, values));
        }
        validate_output(graph_store, config, mapped_edges.len(), &properties)?;
        Ok(UndirectedProjection {
            outgoing,
            original_edges: edges_for_result,
            properties,
        })
    }

    fn materialize<Store: ShellStoreControl>(
        graph_store: &Store,
        config: &ToUndirectedConfig,
        plan: UndirectedProjection,
    ) -> Result<ToUndirectedResult<Store>, String> {
        let mutate_relationship_type = RelationshipType::of(&config.mutate_relationship_type);
        let schemas = plan
            .properties
            .iter()
            .map(|(schema, _)| schema.clone())
            .collect();
        let mut store = graph_store
            .with_added_relationship_type_and_properties(
                GraphName::new(&config.mutate_graph_name),
                mutate_relationship_type.clone(),
                plan.outgoing,
                Direction::Undirected,
                schemas,
            )
            .map_err(|error| error.to_string())?;

        for (schema, property_values) in plan.properties {
            if property_values.is_empty() {
                continue;
            }
            let element_count = property_values.len();
            let fallback = schema.default_value().double_value().unwrap_or(f64::NAN);
            let values: Arc<dyn RelationshipPropertyValues> =
                Arc::new(DefaultRelationshipPropertyValues::with_values(
                    property_values,
                    fallback,
                    element_count,
                ));
            store
                .add_relationship_property(mutate_relationship_type.clone(), schema.key(), values)
                .map_err(|error| error.to_string())?;
        }

        Ok(ToUndirectedResult {
            graph_name: config.mutate_graph_name.clone(),
            mutate_relationship_type: config.mutate_relationship_type.clone(),
            node_count: GraphStore::node_count(&store) as u64,
            relationship_count: GraphStore::relationship_count(&store) as u64,
            edges: plan.original_edges,
            graph_store: store,
        })
    }

    pub(crate) fn preview(
        graph_store: &(impl crate::types::graph_store::GraphStoreRead + ?Sized),
        config: &ToUndirectedConfig,
    ) -> Result<ToUndirectedStats, String> {
        let plan = Self::plan(
            graph_store,
            config,
            &ToUndirectedComputationRuntime::new(),
            &TerminationFlag::running_true(),
            &mut crate::task::progress::NoopProgressTracker,
        )?;
        let output_type = RelationshipType::of(&config.mutate_relationship_type);
        let previous = graph_store.relationship_count_for_type(&output_type);
        Ok(ToUndirectedStats {
            graph_name: config.mutate_graph_name.clone(),
            mutate_relationship_type: config.mutate_relationship_type.clone(),
            node_count: graph_store.node_count() as u64,
            relationship_count: (graph_store.relationship_count() - previous
                + plan.original_edges.len()) as u64,
        })
    }

    pub fn concurrency(&self) -> usize {
        self.concurrency
    }
}

fn validate_output(
    graph_store: &(impl crate::types::graph_store::GraphStoreRead + ?Sized),
    config: &ToUndirectedConfig,
    count: usize,
    properties: &[(RelationshipPropertySchema, Vec<f64>)],
) -> Result<(), String> {
    let output_type = RelationshipType::of(&config.mutate_relationship_type);
    let retained = graph_store.relationship_property_keys_for_type(&output_type);
    if !retained.is_empty() && graph_store.relationship_count_for_type(&output_type) != count {
        return Err(format!("cannot replace '{output_type}' with a different relationship count while retaining its properties"));
    }
    for (schema, values) in properties {
        if !values.is_empty() && retained.contains(schema.key()) {
            return Err(format!(
                "output relationship type '{output_type}' already has property '{}'",
                schema.key()
            ));
        }
    }
    Ok(())
}

fn build_outgoing(
    node_count: usize,
    mut edges: Vec<(MappedNodeId, MappedNodeId)>,
) -> Result<Vec<Vec<MappedNodeId>>, String> {
    let mut outgoing: Vec<Vec<MappedNodeId>> = vec![Vec::new(); node_count];
    for (src, tgt) in edges.drain(..) {
        let src_usize = src
            .to_usize()
            .ok_or_else(|| format!("mapped source {src} exceeds the dense index domain"))?;
        let tgt_usize = tgt
            .to_usize()
            .ok_or_else(|| format!("mapped target {tgt} exceeds the dense index domain"))?;
        if src_usize >= node_count || tgt_usize >= node_count {
            return Err(format!(
                "edge ({src},{tgt}) is out of bounds for node_count={node_count}"
            ));
        }
        outgoing[src_usize].push(tgt);
    }

    for adj in outgoing.iter_mut() {
        adj.sort_unstable();
        adj.dedup();
    }

    Ok(outgoing)
}

fn relationship_property_schemas(
    graph_store: &(impl crate::types::graph_store::GraphStoreRead + ?Sized),
    rel_type: &RelationshipType,
    config: &ToUndirectedConfig,
) -> Result<Vec<RelationshipPropertySchema>, String> {
    let mut schemas: Vec<_> = graph_store
        .schema()
        .relationship_schema()
        .get(rel_type)
        .map(|entry| {
            entry
                .properties()
                .values()
                .filter(|schema| {
                    matches!(
                        schema.value_type(),
                        ValueType::Byte
                            | ValueType::Short
                            | ValueType::Int
                            | ValueType::Long
                            | ValueType::Float
                            | ValueType::Double
                    )
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    if let Some(overrides) = &config.aggregation {
        for key in overrides.properties.keys() {
            if !schemas
                .iter()
                .any(|schema: &RelationshipPropertySchema| schema.key() == key)
            {
                return Err(format!("cannot aggregate '{key}': it must be a numeric relationship property of '{rel_type}'"));
            }
        }
    }
    schemas.sort_by(|left: &RelationshipPropertySchema, right| left.key().cmp(right.key()));
    Ok(schemas)
}

fn target_property_schemas(
    property_schemas: &[RelationshipPropertySchema],
    config: &ToUndirectedConfig,
) -> Vec<RelationshipPropertySchema> {
    property_schemas
        .iter()
        .map(|schema| {
            let aggregation = config
                .aggregation
                .as_ref()
                .and_then(|aggregations| aggregations.local_aggregation(schema.key()))
                .map(core_to_schema_aggregation)
                .unwrap_or_else(|| schema.aggregation());

            RelationshipPropertySchema::with_aggregation(
                schema.key().to_string(),
                ValueType::Double,
                if schema.value_type() == ValueType::Double {
                    schema.default_value().clone()
                } else {
                    schema
                        .default_value()
                        .double_value()
                        .ok()
                        .filter(|value| value.is_finite())
                        .map_or_else(DefaultValue::for_double, DefaultValue::double)
                },
                schema.state(),
                aggregation,
            )
        })
        .collect()
}

fn aggregate_property_values(
    graph_store: &(impl crate::types::graph_store::GraphStoreRead + ?Sized),
    computation: &ToUndirectedComputationRuntime,
    rels: &HashSet<RelationshipType>,
    source_relationship_type: &RelationshipType,
    property_schema: &RelationshipPropertySchema,
    aggregation: CoreAggregation,
    mapped_edges: &[(MappedNodeId, MappedNodeId)],
    termination_flag: &TerminationFlag,
    progress_tracker: &mut dyn ProgressTracker,
) -> Result<Vec<f64>, String> {
    let property_key = property_schema.key().to_string();
    let mut selectors = HashMap::new();
    selectors.insert(source_relationship_type.clone(), property_key.clone());

    let property_graph = graph_store
        .get_graph_with_types_selectors_and_orientation(rels, &selectors, Orientation::Natural)
        .map_err(|e| {
            format!(
                "failed to build graph for relationship property '{}': {e}",
                property_key
            )
        })?;

    let aggregated = computation.aggregate_property_with_controls(
        property_graph.as_ref(),
        aggregation,
        termination_flag,
        |done| progress_tracker.log_progress(done),
    )?;
    let default_value = property_schema
        .default_value()
        .double_value()
        .unwrap_or(f64::NAN);
    let mut values = Vec::with_capacity(mapped_edges.len());

    for &(source, target) in mapped_edges {
        let key = if source <= target {
            (source, target)
        } else {
            (target, source)
        };
        let value = aggregated.get(&key).copied().unwrap_or(default_value);
        values.push(value);
    }

    Ok(values)
}

fn effective_core_aggregation(
    config: &ToUndirectedConfig,
    property_schema: &RelationshipPropertySchema,
) -> CoreAggregation {
    config
        .aggregation
        .as_ref()
        .and_then(|aggregations| aggregations.local_aggregation(property_schema.key()))
        .unwrap_or_else(|| schema_to_core_aggregation(property_schema.aggregation()))
}

fn schema_to_core_aggregation(aggregation: SchemaAggregation) -> CoreAggregation {
    match aggregation {
        SchemaAggregation::None => CoreAggregation::None,
        SchemaAggregation::Min => CoreAggregation::Min,
        SchemaAggregation::Max => CoreAggregation::Max,
        SchemaAggregation::Sum => CoreAggregation::Sum,
        SchemaAggregation::Count => CoreAggregation::Count,
        SchemaAggregation::Single => CoreAggregation::Single,
        SchemaAggregation::Default => CoreAggregation::Default,
    }
}

fn core_to_schema_aggregation(aggregation: CoreAggregation) -> SchemaAggregation {
    match aggregation {
        CoreAggregation::Default => SchemaAggregation::Default,
        CoreAggregation::None => SchemaAggregation::None,
        CoreAggregation::Single => SchemaAggregation::Single,
        CoreAggregation::Sum => SchemaAggregation::Sum,
        CoreAggregation::Min => SchemaAggregation::Min,
        CoreAggregation::Max => SchemaAggregation::Max,
        CoreAggregation::Count => SchemaAggregation::Count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::GraphStoreConfig;
    use crate::types::graph::RelationshipIndex;
    use crate::types::graph::{RelationshipTopology, SimpleIdMap};
    use crate::types::graph_store::{
        Capabilities, DatabaseId, DatabaseInfo, DatabaseLocation, DefaultGraphStore,
    };
    use crate::types::properties::relationship::DefaultRelationshipPropertyValues;
    use crate::types::schema::{MutableGraphSchema, RelationshipPropertySchema};
    use crate::types::{DefaultValue, PropertyState, ValueType};

    fn store_with_weighted_reciprocal_edges(
        aggregation: SchemaAggregation,
        values: Vec<f64>,
    ) -> DefaultGraphStore {
        let rel_type = RelationshipType::of("REL");
        let mut schema_builder = MutableGraphSchema::empty();
        schema_builder
            .relationship_schema_mut()
            .get_or_create_type(rel_type.clone(), Direction::Directed)
            .add_property_schema(RelationshipPropertySchema::with_aggregation(
                "weight",
                ValueType::Double,
                DefaultValue::system_default(None),
                PropertyState::Persistent,
                aggregation,
            ));

        let mut topologies = HashMap::new();
        topologies.insert(
            rel_type.clone(),
            RelationshipTopology::new(
                vec![vec![MappedNodeId::new(1)], vec![MappedNodeId::ZERO]],
                None,
            ),
        );

        let id_map = SimpleIdMap::from_original_ids(vec![0, 1]);
        let mut store = DefaultGraphStore::new(
            GraphStoreConfig::default(),
            GraphName::new("g"),
            DatabaseInfo::new(
                DatabaseId::new("db"),
                DatabaseLocation::remote("localhost", 7687, None, None),
            ),
            schema_builder.build(),
            Capabilities::default(),
            id_map,
            topologies,
        );

        let element_count = values.len();
        let property_values: Arc<dyn RelationshipPropertyValues> = Arc::new(
            DefaultRelationshipPropertyValues::with_values(values, f64::NAN, element_count),
        );
        store
            .add_relationship_property(rel_type, "weight", property_values)
            .expect("add weight property");
        store
    }

    fn undirected_config() -> ToUndirectedConfig {
        ToUndirectedConfig {
            relationship_type: "REL".to_string(),
            mutate_graph_name: "mutated".to_string(),
            mutate_relationship_type: "UNDIRECTED".to_string(),
            concurrency: 1,
            aggregation: None,
        }
    }

    #[test]
    fn sums_reciprocal_relationship_property_values_from_schema() {
        let store = store_with_weighted_reciprocal_edges(SchemaAggregation::Sum, vec![2.0, 3.0]);
        let mut computation = ToUndirectedComputationRuntime::new();
        let storage = ToUndirectedStorageRuntime::new(1);

        let result = storage
            .compute(&store, &undirected_config(), &mut computation)
            .expect("to undirected with sum aggregation");

        assert_eq!(result.edges, vec![(0, 1), (1, 0)]);
        let rel_type = RelationshipType::of("UNDIRECTED");
        let values = result
            .graph_store
            .relationship_property_values(&rel_type, "weight")
            .expect("mutated weight values");
        assert_eq!(values.double_value(RelationshipIndex::ZERO).unwrap(), 5.0);
        assert_eq!(values.double_value(RelationshipIndex::new(1)).unwrap(), 5.0);

        let schema_aggregation = result
            .graph_store
            .schema()
            .relationship_schema()
            .get(&rel_type)
            .and_then(|entry| entry.properties().get("weight"))
            .map(|schema| schema.aggregation());
        assert_eq!(schema_aggregation, Some(SchemaAggregation::Sum));
    }

    #[test]
    fn per_property_override_replaces_schema_aggregation() {
        let store = store_with_weighted_reciprocal_edges(SchemaAggregation::None, vec![2.0, 3.0]);
        let mut config = undirected_config();
        config.aggregation = Some(
            super::super::spec::ToUndirectedAggregations::new()
                .with_property("weight", CoreAggregation::Max),
        );

        let mut computation = ToUndirectedComputationRuntime::new();
        let storage = ToUndirectedStorageRuntime::new(1);
        let result = storage
            .compute(&store, &config, &mut computation)
            .expect("to undirected with max override");

        let rel_type = RelationshipType::of("UNDIRECTED");
        let values = result
            .graph_store
            .relationship_property_values(&rel_type, "weight")
            .expect("mutated weight values");
        assert_eq!(values.double_value(RelationshipIndex::ZERO).unwrap(), 3.0);
        assert_eq!(values.double_value(RelationshipIndex::new(1)).unwrap(), 3.0);

        let schema_aggregation = result
            .graph_store
            .schema()
            .relationship_schema()
            .get(&rel_type)
            .and_then(|entry| entry.properties().get("weight"))
            .map(|schema| schema.aggregation());
        assert_eq!(schema_aggregation, Some(SchemaAggregation::Max));
    }

    #[test]
    fn none_aggregation_rejects_duplicate_unordered_pairs() {
        let store = store_with_weighted_reciprocal_edges(SchemaAggregation::None, vec![2.0, 3.0]);
        let mut computation = ToUndirectedComputationRuntime::new();
        let storage = ToUndirectedStorageRuntime::new(1);

        let error = storage
            .compute(&store, &undirected_config(), &mut computation)
            .expect_err("NONE aggregation should reject reciprocal duplicates");

        assert!(error.contains("NONE"));
    }
}
