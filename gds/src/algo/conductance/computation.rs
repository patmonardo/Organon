use super::spec::{ConductanceConfig, ConductanceResult};
use crate::core::utils::partition::{DegreeFunction, DegreePartition, PartitionUtils};
use crate::task::concurrency::virtual_threads::Executor;
use crate::task::concurrency::{Concurrency, TerminationFlag};
use crate::types::graph::Graph;
use crate::types::graph::MappedNodeId;
use crate::types::properties::node::NodePropertyValues;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

#[derive(Default)]
pub struct ConductanceComputationRuntime {}

impl ConductanceComputationRuntime {
    pub fn new() -> Self {
        Self {}
    }

    pub fn count_relationships(
        &mut self,
        graph: Arc<dyn Graph>,
        community_properties: Arc<dyn NodePropertyValues>,
        config: &ConductanceConfig,
        termination_flag: &TerminationFlag,
    ) -> Result<Vec<LocalCounts>, String> {
        check_running(termination_flag)?;
        let node_count = graph.node_count();
        if node_count == 0 {
            return Ok(Vec::new());
        }

        let concurrency = Concurrency::of(config.concurrency.max(1));

        // Java parity: Count relationships using degree-aware partitioning with the requested concurrency.
        let partition_concurrency = concurrency.value().min(node_count).max(1);
        let degree_partitions: Vec<DegreePartition> = PartitionUtils::degree_partition(
            node_count,
            graph.relationship_count(),
            Box::new(GraphDegrees {
                graph: Arc::clone(&graph),
            }),
            partition_concurrency,
            |p| p,
            Some(config.min_batch_size.max(1)),
        );

        let has_weights = config.has_relationship_weight_property
            || config.relationship_weight_property.is_some();
        let partitions = Executor::new(concurrency)
            .parallel_map(0, degree_partitions.len(), termination_flag, |index| {
                let graph = Graph::concurrent_view(graph.as_ref());
                let partition = degree_partitions[index].as_partition();
                let mut local = LocalCounts {
                    internal: HashMap::new(),
                    external: HashMap::new(),
                };
                for node in partition.iter() {
                    check_running(termination_flag)?;
                    let source = MappedNodeId::try_from(node)
                        .map_err(|_| format!("node index {node} exceeds the mapped ID domain"))?;
                    let Some(source_community) = community_id(community_properties.as_ref(), source)
                    else {
                        continue;
                    };

                    let internal = local.internal.entry(source_community).or_insert(0.0);
                    let external = local.external.entry(source_community).or_insert(0.0);
                    for cursor in graph.stream_relationships(source, 0.0) {
                        check_running(termination_flag)?;
                        let target = cursor.target_id();
                        let weight = if has_weights { cursor.property() } else { 1.0 };
                        if !weight.is_finite() || weight < 0.0 {
                            return Err(format!(
                                "relationship {source}->{target} weight must be finite and non-negative, found {weight}"
                            ));
                        }
                        if community_id(community_properties.as_ref(), target) == Some(source_community)
                        {
                            *internal += weight;
                        } else {
                            *external += weight;
                        }
                    }
                }
                Ok(local)
            })
            .map_err(|_| "conductance terminated".to_string())?;
        check_running(termination_flag)?;
        partitions.into_iter().collect()
    }

    pub fn accumulate_counts(&mut self, locals: Vec<LocalCounts>) -> RelationshipCounts {
        let mut internal_counts: HashMap<u64, f64> = HashMap::new();
        let mut external_counts: HashMap<u64, f64> = HashMap::new();

        for local in locals {
            for (k, v) in local.internal {
                *internal_counts.entry(k).or_insert(0.0) += v;
            }
            for (k, v) in local.external {
                *external_counts.entry(k).or_insert(0.0) += v;
            }
        }

        RelationshipCounts {
            internal: internal_counts,
            external: external_counts,
        }
    }

    pub fn compute_conductances(&mut self, counts: RelationshipCounts) -> ConductanceResult {
        let mut community_conductances: HashMap<u64, f64> = HashMap::new();
        let mut sum = 0.0f64;
        let mut count = 0usize;

        for (community, external) in counts.external.iter() {
            let Some(internal) = counts.internal.get(community) else {
                continue;
            };

            let conductance = external / (external + internal);

            community_conductances.insert(*community, conductance);
            sum += conductance;
            count += 1;
        }

        let global_average_conductance = if count == 0 { 0.0 } else { sum / count as f64 };

        ConductanceResult {
            community_conductances,
            global_average_conductance,
            community_count: count,
            node_count: 0,
            execution_time: Duration::default(),
        }
    }
}

fn check_running(termination: &TerminationFlag) -> Result<(), String> {
    if termination.running() {
        Ok(())
    } else {
        Err("conductance terminated".into())
    }
}

pub(crate) fn community_id(values: &dyn NodePropertyValues, node: MappedNodeId) -> Option<u64> {
    if !values.has_value(node.get()) {
        return None;
    }
    values
        .long_value(node.get())
        .ok()
        .and_then(|id| u64::try_from(id).ok())
}

struct GraphDegrees {
    graph: Arc<dyn Graph>,
}

impl DegreeFunction for GraphDegrees {
    fn degree(&self, node: usize) -> usize {
        MappedNodeId::try_from(node)
            .map(|node_id| self.graph.degree(node_id))
            .unwrap_or(0)
    }
}

pub struct LocalCounts {
    internal: HashMap<u64, f64>,
    external: HashMap<u64, f64>,
}

pub struct RelationshipCounts {
    internal: HashMap<u64, f64>,
    external: HashMap<u64, f64>,
}

impl RelationshipCounts {
    pub(crate) fn community_count(&self) -> usize {
        self.external.len()
    }

    pub(crate) fn validate_volumes(&self) -> Result<(), String> {
        for (&community, &external) in &self.external {
            let internal = self.internal[&community];
            if !(internal + external).is_finite() {
                return Err(format!(
                    "total weight for community {community} must be finite"
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_denominator_preserves_java_nan() {
        let mut runtime = ConductanceComputationRuntime::new();
        let result = runtime.compute_conductances(RelationshipCounts {
            internal: HashMap::from([(0, 0.0)]),
            external: HashMap::from([(0, 0.0)]),
        });

        assert_eq!(result.community_count, 1);
        assert!(result.community_conductances.get(&0).unwrap().is_nan());
        assert!(result.global_average_conductance.is_nan());
    }
}
