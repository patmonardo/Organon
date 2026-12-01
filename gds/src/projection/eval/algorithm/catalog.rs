//! Every algorithm the executor can run, behind one erased interface.
//!
//! `AlgorithmSpec` is generic over the graph store and has an associated
//! output type, so specs cannot be held side by side. A `CatalogedAlgorithm`
//! states what the catalog needs without an instance: its name, its modes and
//! how to construct it. `define_algorithm_spec!` implements it for every spec.
//! `AlgorithmEntry` erases one spec so a caller such as the Shell can look an
//! algorithm up by name and run it with a JSON configuration.

use std::marker::PhantomData;
use std::sync::Arc;

use serde::Serialize;
use serde_json::Value;

use super::{AlgorithmSpec, ExecutionContext, ExecutionMode, ExecutorError, ProcedureExecutor};
use crate::types::graph_store::DefaultGraphStore;

/// What the catalog knows about a spec type before it has an instance.
pub trait CatalogedAlgorithm: AlgorithmSpec + Sized + 'static {
    const NAME: &'static str;
    const MODES: &'static [ExecutionMode];

    fn for_graph(graph_name: String) -> Self;
}

/// The result of running one algorithm.
#[derive(Debug, Clone)]
pub struct AlgorithmRun {
    /// The spec's output, serialized.
    pub output: Value,
    /// For mutate modes: the graph with the new property. The input graph is
    /// unchanged.
    pub successor: Option<Arc<DefaultGraphStore>>,
}

/// One algorithm with its spec types erased.
pub trait AlgorithmEntry: Send + Sync {
    fn name(&self) -> &'static str;

    fn modes(&self) -> &'static [ExecutionMode];

    fn supports(&self, mode: ExecutionMode) -> bool {
        self.modes().contains(&mode)
    }

    /// The configuration as the algorithm reads it: defaults filled in and
    /// every key in its canonical, camelCase spelling.
    fn parse(&self, config: &Value) -> Result<Value, ExecutorError>;

    /// Parse and validate a configuration without a graph.
    fn check(&self, config: &Value) -> Result<(), ExecutorError>;

    /// Run on `graph`. Read modes share it; mutate modes run on a copy and
    /// return that copy as the successor.
    fn run(
        &self,
        graph: &Arc<DefaultGraphStore>,
        config: &Value,
        mode: ExecutionMode,
    ) -> Result<AlgorithmRun, ExecutorError>;
}

struct Cataloged<A>(PhantomData<fn() -> A>);

impl<A> AlgorithmEntry for Cataloged<A>
where
    A: CatalogedAlgorithm,
    A::Output: Serialize,
{
    fn name(&self) -> &'static str {
        A::NAME
    }

    fn modes(&self) -> &'static [ExecutionMode] {
        A::MODES
    }

    fn parse(&self, config: &Value) -> Result<Value, ExecutorError> {
        Ok(A::for_graph(String::new()).parse_config(&algorithm_settings(config))?)
    }

    fn check(&self, config: &Value) -> Result<(), ExecutorError> {
        let spec = A::for_graph(String::new());
        let parsed = spec.parse_config(&algorithm_settings(config))?;
        spec.validation_config(&ExecutionContext::new("shell"))
            .validate_before_load(&parsed)?;
        Ok(())
    }

    fn run(
        &self,
        graph: &Arc<DefaultGraphStore>,
        config: &Value,
        mode: ExecutionMode,
    ) -> Result<AlgorithmRun, ExecutorError> {
        let mut spec = A::for_graph(String::new());
        let mut executor = ProcedureExecutor::new(ExecutionContext::new("shell"), mode);
        let (output, successor) = if mode.is_in_memory_mutation() {
            let mut successor = graph.as_ref().clone();
            let output = executor.compute_on_graph(&mut spec, config, &mut successor)?;
            (output, Some(Arc::new(successor)))
        } else {
            let output = executor.compute_on_shared_graph(&mut spec, config, graph.as_ref())?;
            (output, None)
        };
        let output = serde_json::to_value(output).map_err(|error| {
            ExecutorError::Orchestration(format!("{} output did not serialize: {error}", A::NAME))
        })?;
        Ok(AlgorithmRun { output, successor })
    }
}

/// Parameters a mode reads from the caller's configuration rather than from
/// the algorithm's own configuration.
pub const MODE_PARAMETERS: &[&str] = &["mutateProperty", "nodeLabels", "writeProperty"];

/// The caller's configuration without its mode parameters: the settings the
/// algorithm's configuration declares. Algorithm configurations refuse any
/// key they do not declare.
pub fn algorithm_settings(config: &Value) -> Value {
    match config {
        Value::Object(map) => Value::Object(
            map.iter()
                .filter(|(key, _)| !MODE_PARAMETERS.contains(&key.as_str()))
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect(),
        ),
        other => other.clone(),
    }
}

macro_rules! algorithm_catalog {
    ($($spec:path),* $(,)?) => {
        &[$(&Cataloged::<$spec>(PhantomData) as &dyn AlgorithmEntry),*]
    };
}

// GraphSAGE is absent: its output holds a `HugeObjectArray`, which does not
// serialize, and it predicts from a trained model rather than computing alone.
static ALGORITHMS: &[&dyn AlgorithmEntry] = algorithm_catalog![
    crate::algo::all_shortest_paths::ALL_SHORTEST_PATHSAlgorithmSpec,
    crate::algo::approx_max_kcut::APPROX_MAX_KCUTAlgorithmSpec,
    crate::algo::articulation_points::ARTICULATION_POINTSAlgorithmSpec,
    crate::algo::astar::ASTARAlgorithmSpec,
    crate::algo::bellman_ford::BELLMAN_FORDAlgorithmSpec,
    crate::algo::betweenness::BETWEENNESSAlgorithmSpec,
    crate::algo::bfs::BFSAlgorithmSpec,
    crate::algo::bridges::BRIDGESAlgorithmSpec,
    crate::algo::celf::CELFAlgorithmSpec,
    crate::algo::closeness::CLOSENESSAlgorithmSpec,
    crate::algo::conductance::CONDUCTANCEAlgorithmSpec,
    crate::algo::dag_longest_path::DAG_LONGEST_PATHAlgorithmSpec,
    crate::algo::degree_centrality::DEGREE_CENTRALITYAlgorithmSpec,
    crate::algo::delta_stepping::DELTA_STEPPINGAlgorithmSpec,
    crate::algo::dfs::DFSAlgorithmSpec,
    crate::algo::dijkstra::DIJKSTRAAlgorithmSpec,
    crate::algo::embeddings::fastrp::FASTRPAlgorithmSpec,
    crate::algo::embeddings::hashgnn::algo::HASHGNNAlgorithmSpec,
    crate::algo::embeddings::node2vec::algo::NODE2VECAlgorithmSpec,
    crate::algo::harmonic::HARMONICAlgorithmSpec,
    crate::algo::hits::HITSAlgorithmSpec,
    crate::algo::index_inverse::INDEX_INVERSEAlgorithmSpec,
    crate::algo::indirect_exposure::INDIRECT_EXPOSUREAlgorithmSpec,
    crate::algo::k1coloring::K1COLORINGAlgorithmSpec,
    crate::algo::kcore::KCOREAlgorithmSpec,
    crate::algo::kspanningtree::KSPANNINGTREEAlgorithmSpec,
    crate::algo::kmeans::KMEANSAlgorithmSpec,
    crate::algo::label_propagation::spec::LABEL_PROPAGATIONAlgorithmSpec,
    crate::algo::leiden::LEIDENAlgorithmSpec,
    crate::algo::louvain::LOUVAINAlgorithmSpec,
    crate::algo::modularity::MODULARITYAlgorithmSpec,
    crate::algo::modularity_optimization::MODULARITY_OPTIMIZATIONAlgorithmSpec,
    crate::algo::pagerank::PAGERANKAlgorithmSpec,
    crate::algo::random_walk::RANDOM_WALKAlgorithmSpec,
    crate::algo::scale_properties::SCALE_PROPERTIESAlgorithmSpec,
    crate::algo::scc::SCCAlgorithmSpec,
    crate::algo::similarity::filtered_knn::FILTEREDKNNAlgorithmSpec,
    crate::algo::similarity::filtered_node_similarity::FILTERED_NODE_SIMILARITYAlgorithmSpec,
    crate::algo::similarity::knn::KNNAlgorithmSpec,
    crate::algo::similarity::node_similarity::NODE_SIMILARITYAlgorithmSpec,
    crate::algo::spanning_tree::SPANNING_TREEAlgorithmSpec,
    crate::algo::steiner_tree::STEINER_TREEAlgorithmSpec,
    crate::algo::topological_sort::TOPOLOGICAL_SORTAlgorithmSpec,
    crate::algo::triangle::TRIANGLEAlgorithmSpec,
    crate::algo::undirected::TO_UNDIRECTEDAlgorithmSpec,
    crate::algo::walking::COLLAPSE_PATHAlgorithmSpec,
    crate::algo::wcc::WCCAlgorithmSpec,
    crate::algo::yens::YENSAlgorithmSpec,
];

/// Every algorithm the executor can run, in name order of declaration.
pub fn algorithms() -> &'static [&'static dyn AlgorithmEntry] {
    ALGORITHMS
}

pub fn algorithm(name: &str) -> Option<&'static dyn AlgorithmEntry> {
    ALGORITHMS
        .iter()
        .copied()
        .find(|entry| entry.name() == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::graph_store::GraphStore;
    use crate::types::random::{RandomGraphConfig, RandomRelationshipConfig};

    fn graph() -> Arc<DefaultGraphStore> {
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

    /// Every declared mode either runs or refuses with an error; none
    /// panics. Most refusals name a required setting such as `source_node`.
    #[test]
    fn every_algorithm_runs_or_refuses_an_empty_configuration() {
        let graph = graph();
        let mut ran = Vec::new();
        for entry in algorithms() {
            for mode in entry.modes() {
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    entry.run(&graph, &serde_json::json!({}), *mode)
                }));
                match outcome {
                    Ok(Ok(run)) => {
                        assert!(run.output.is_object(), "{} {:?}", entry.name(), mode);
                        ran.push((entry.name(), *mode));
                    }
                    Ok(Err(_)) => {}
                    Err(_) => panic!("{} {:?} panicked", entry.name(), mode),
                }
            }
        }
        for name in ["pagerank", "wcc", "louvain", "bfs", "triangle", "node2vec"] {
            assert!(
                ran.iter().any(|(ran, _)| *ran == name),
                "{name} should run without configuration"
            );
        }
    }

    #[test]
    fn mutate_runs_on_a_copy_and_returns_it() {
        let graph = graph();
        let run = algorithm("pagerank")
            .unwrap()
            .run(
                &graph,
                &serde_json::json!({"mutateProperty": "rank"}),
                ExecutionMode::MutateNodeProperty,
            )
            .unwrap();

        let successor = run.successor.expect("mutate returns the changed graph");
        assert!(successor.has_node_property("rank"));
        assert!(!graph.has_node_property("rank"));
    }

    #[test]
    fn check_refuses_a_configuration_before_any_graph_is_read() {
        let error = algorithm("dijkstra")
            .unwrap()
            .check(&serde_json::json!({}))
            .unwrap_err();
        assert!(error.to_string().contains("sourceNode"));
        assert!(algorithm("pagerank")
            .unwrap()
            .check(&serde_json::json!({"maxIterations": 5}))
            .is_ok());
    }

    #[test]
    fn check_refuses_a_key_the_spec_does_not_declare() {
        let knn = algorithm("knn").unwrap();
        for (config, key) in [
            (
                serde_json::json!({"nodeProperty": "rank", "top_k": 1}),
                "top_k",
            ),
            (serde_json::json!({"nodeProperty": "rank", "k": 1}), "`k`"),
        ] {
            let error = knn.check(&config).unwrap_err();
            assert!(error.to_string().contains(key), "{error}");
        }
        // Mode parameters are not the algorithm's settings and pass through.
        assert!(knn
            .check(
                &serde_json::json!({"nodeProperty": "rank", "topK": 1, "mutateProperty": "similar"})
            )
            .is_ok());
    }

    /// A chain a -> b -> c -> d projected from Dataset tables, with no weight
    /// property.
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
        .collect_graph_store(GraphSnapshotIdentity::new("chain", "catalog", 0))
        .unwrap()
        .store()
    }

    /// Without a named weight property every relationship costs 1.0, so the
    /// path from a to d costs 3.0, its number of hops. Only the source (and
    /// target) is given; every other setting has a default.
    #[test]
    fn path_algorithms_run_unweighted_on_a_graph_without_weights() {
        let graph = weightless_chain();
        let runs = [
            (
                "dijkstra",
                serde_json::json!({"sourceNode": 0, "targetNodes": [3]}),
            ),
            (
                "yens",
                serde_json::json!({"sourceNode": 0, "targetNode": 3}),
            ),
            ("bellman_ford", serde_json::json!({"sourceNode": 0})),
            ("delta_stepping", serde_json::json!({"sourceNode": 0})),
        ];
        for (name, config) in runs {
            let run = algorithm(name)
                .unwrap()
                .run(&graph, &config, ExecutionMode::Stream)
                .unwrap_or_else(|error| panic!("{name}: {error}"));
            let output = run.output.to_string();
            assert!(
                output.contains("3.0"),
                "{name} should reach d at cost 3.0: {output}"
            );
        }

        let error = algorithm("dijkstra")
            .unwrap()
            .run(
                &graph,
                &serde_json::json!({"sourceNode": 0, "targetNodes": [3], "relationshipWeightProperty": "cost"}),
                ExecutionMode::Stream,
            )
            .unwrap_err();
        assert!(error.to_string().contains("cost"), "{error}");
    }

    /// Every algorithm that declares mutate writes its result to a copy of
    /// the graph and leaves the original alone.
    #[test]
    fn every_declared_mutate_mode_writes_a_property() {
        let graph = graph();
        let mutating: Vec<_> = algorithms()
            .iter()
            .filter(|entry| entry.supports(ExecutionMode::MutateNodeProperty))
            .collect();
        assert_eq!(
            mutating
                .iter()
                .map(|entry| entry.name())
                .collect::<Vec<_>>(),
            [
                "degree_centrality",
                "fastrp",
                "harmonic",
                "hits",
                "louvain",
                "pagerank",
                "scc",
                "wcc"
            ]
        );
        for entry in mutating {
            let run = entry
                .run(
                    &graph,
                    &serde_json::json!({"mutateProperty": "probe"}),
                    ExecutionMode::MutateNodeProperty,
                )
                .unwrap_or_else(|error| panic!("{}: {error}", entry.name()));
            let successor = run.successor.expect("mutate returns the changed graph");
            let written: Vec<String> = successor
                .node_property_keys()
                .into_iter()
                .filter(|key| key.starts_with("probe"))
                .collect();
            assert!(!written.is_empty(), "{} wrote no property", entry.name());
            assert!(written.iter().all(|key| !graph.has_node_property(key)));
        }
    }

    #[test]
    fn hits_mutate_writes_hub_and_authority_scores() {
        let run = algorithm("hits")
            .unwrap()
            .run(
                &graph(),
                &serde_json::json!({"mutateProperty": "hits_"}),
                ExecutionMode::MutateNodeProperty,
            )
            .unwrap();
        let successor = run.successor.unwrap();
        assert!(successor.has_node_property("hits_hub"));
        assert!(successor.has_node_property("hits_authority"));
    }

    #[test]
    fn community_mutate_writes_each_nodes_id() {
        let graph = graph();
        for name in ["wcc", "scc", "louvain"] {
            let entry = algorithm(name).unwrap();
            let config = serde_json::json!({"mutateProperty": "community"});
            let run = entry
                .run(&graph, &config, ExecutionMode::MutateNodeProperty)
                .unwrap();
            let ids = run
                .output
                .get("components")
                .or_else(|| run.output.get("data"))
                .and_then(Value::as_array)
                .unwrap()
                .iter()
                .map(|id| id.as_i64().unwrap())
                .collect::<Vec<_>>();
            let values = run
                .successor
                .unwrap()
                .node_property_values("community")
                .unwrap();
            let written = (0..ids.len())
                .map(|node| values.long_value(node as u64).unwrap())
                .collect::<Vec<_>>();
            assert_eq!(written, ids, "{name}");
        }
    }

    /// Each node's top-K is taken over every node it shares a neighbor with,
    /// so with a large K every pair appears from both sides, scored alike.
    #[test]
    fn node_similarity_scores_every_pair_from_both_sides() {
        let graph = graph();
        let run = algorithm("node_similarity")
            .unwrap()
            .run(
                &graph,
                &serde_json::json!({"topK": 100, "similarityCutoff": 0.0}),
                ExecutionMode::Stream,
            )
            .unwrap();
        let pairs: std::collections::HashMap<(u64, u64), f64> = run.output["similarities"]
            .as_array()
            .unwrap()
            .iter()
            .map(|pair| {
                (
                    (
                        pair["source"].as_u64().unwrap(),
                        pair["target"].as_u64().unwrap(),
                    ),
                    pair["similarity"].as_f64().unwrap(),
                )
            })
            .collect();
        assert!(!pairs.is_empty());
        for ((source, target), similarity) in &pairs {
            assert_eq!(pairs.get(&(*target, *source)), Some(similarity));
        }
        let sources: std::collections::BTreeSet<u64> =
            pairs.keys().map(|(source, _)| *source).collect();
        assert_eq!(sources.len(), graph.node_count());
    }

    /// On the chain a -> b -> c -> d, an outgoing search reaches d from a,
    /// an incoming search reaches a from d, and an undirected one both.
    #[test]
    fn all_shortest_paths_follows_the_requested_direction() {
        let graph = weightless_chain();
        for stream_results in [true, false] {
            let reaches = |direction: &str| {
                let run = algorithm("all_shortest_paths")
                    .unwrap()
                    .run(
                        &graph,
                        &serde_json::json!({
                            "algorithmType": "Unweighted",
                            "concurrency": 1,
                            "streamResults": stream_results,
                            "direction": direction,
                        }),
                        ExecutionMode::Stream,
                    )
                    .unwrap_or_else(|error| panic!("{direction}: {error}"));
                let distance = |source: u64, target: u64| {
                    run.output["results"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|path| path["source"] == source && path["target"] == target)
                        .and_then(|path| path["distance"].as_f64())
                };
                (distance(0, 3), distance(3, 0))
            };
            assert_eq!(
                reaches("outgoing"),
                (Some(3.0), None),
                "stream {stream_results}"
            );
            assert_eq!(
                reaches("incoming"),
                (None, Some(3.0)),
                "stream {stream_results}"
            );
            assert_eq!(
                reaches("undirected"),
                (Some(3.0), Some(3.0)),
                "stream {stream_results}"
            );
        }
    }

    /// A tiny delta puts each distance in its own far bin; the run must not
    /// allocate every bin up to the farthest one.
    #[test]
    fn delta_stepping_runs_with_a_tiny_delta() {
        let graph = graph();
        let config = |delta: f64| {
            serde_json::json!({
                "sourceNode": 0,
                "delta": delta,
                "concurrency": 1,
                "relationshipWeightProperty": "weight",
            })
        };
        let entry = algorithm("delta_stepping").unwrap();
        let tiny = entry
            .run(&graph, &config(1e-9), ExecutionMode::Stream)
            .unwrap();
        let usual = entry
            .run(&graph, &config(1.0), ExecutionMode::Stream)
            .unwrap();
        assert_eq!(
            tiny.output["shortest_paths"],
            usual.output["shortest_paths"]
        );
    }

    /// Modularity and conductance need integer community ids: a missing
    /// property is named, a decimal property is refused, and ids written by
    /// WCC are read.
    #[test]
    fn community_scores_require_integer_community_ids() {
        let graph = graph();
        let communities = algorithm("wcc")
            .unwrap()
            .run(
                &graph,
                &serde_json::json!({"mutateProperty": "community"}),
                ExecutionMode::MutateNodeProperty,
            )
            .unwrap()
            .successor
            .unwrap();
        for name in ["modularity", "conductance"] {
            let entry = algorithm(name).unwrap();
            let missing = entry
                .run(&graph, &serde_json::json!({}), ExecutionMode::Stream)
                .unwrap_err();
            assert!(
                missing.to_string().contains("missing field"),
                "{name}: {missing}"
            );
            let decimal = entry
                .run(
                    &graph,
                    &serde_json::json!({"communityProperty": "random_score"}),
                    ExecutionMode::Stream,
                )
                .unwrap_err();
            assert!(
                decimal.to_string().contains("must be integers"),
                "{name}: {decimal}"
            );
            entry
                .run(
                    &communities,
                    &serde_json::json!({"communityProperty": "community"}),
                    ExecutionMode::Stream,
                )
                .unwrap_or_else(|error| panic!("{name}: {error}"));
        }
    }

    /// Indirect exposure as GDS computes it: each transfer is scaled by its
    /// relationship's weight, and each node divides by its own total
    /// transfer. s -> a (0.4), a -> b (0.2), a -> c (0.3); s is sanctioned.
    #[test]
    fn indirect_exposure_scales_by_weight_and_normalizes_by_total_transfer() {
        use crate::collections::dataframe::TableBuilder;
        use crate::collections::dataset::base_frame::graph_source::{
            GraphSources, LinkSource, NodeSource,
        };
        use crate::types::graph_store::GraphSnapshotIdentity;

        let names = |values: &[&str]| values.iter().map(|v| (*v).to_owned()).collect::<Vec<_>>();
        let nodes = TableBuilder::new()
            .with_string_column("id", &names(&["s", "a", "b", "c"]))
            .with_i64_column("sanctioned", &[1, 0, 0, 0])
            .build()
            .unwrap();
        let links = TableBuilder::new()
            .with_string_column("id", &names(&["sa", "ab", "ac"]))
            .with_string_column("source", &names(&["s", "a", "a"]))
            .with_string_column("target", &names(&["a", "b", "c"]))
            .with_f64_column("weight", &[0.4, 0.2, 0.3])
            .build()
            .unwrap();
        let projected = GraphSources::new(
            NodeSource::from_lazy(nodes.lazy()).unwrap(),
            LinkSource::from_lazy(links.lazy()).unwrap(),
        )
        .collect_graph_store(GraphSnapshotIdentity::new("exposure", "catalog", 0))
        .unwrap();
        let graph = projected.store();
        let exposure = |config: serde_json::Value| {
            let run = algorithm("indirect_exposure")
                .unwrap()
                .run(&graph, &config, ExecutionMode::Stats)
                .unwrap();
            ["a", "b", "c"].map(|name| {
                let node = projected.mapped_node_id(name).unwrap().get() as usize;
                run.output["exposures"][node].as_f64().unwrap()
            })
        };
        let close = |left: [f64; 3], right: [f64; 3]| {
            left.iter()
                .zip(right)
                .all(|(left, right)| (left - right).abs() < 1e-12)
        };

        let weighted = exposure(serde_json::json!({
            "sanctionedProperty": "sanctioned",
            "relationshipWeightProperty": "weight",
        }));
        assert!(close(weighted, [0.8, 0.16, 0.24]), "{weighted:?}");
        let unweighted = exposure(serde_json::json!({"sanctionedProperty": "sanctioned"}));
        assert!(close(unweighted, [0.5, 0.5, 0.5]), "{unweighted:?}");

        let missing = algorithm("indirect_exposure")
            .unwrap()
            .run(&graph, &serde_json::json!({}), ExecutionMode::Stats)
            .unwrap_err();
        assert!(missing.to_string().contains("missing field"), "{missing}");
    }

    /// FastRP, HashGNN and Node2Vec parse into their config types, so a
    /// misspelled key or a bad value is refused before any graph is read.
    #[test]
    fn embedding_configs_are_checked_before_any_graph_is_read() {
        for (name, valid) in [
            ("fastrp", serde_json::json!({"embeddingDimension": 8})),
            (
                "hashgnn",
                serde_json::json!({"generateFeatures": {"dimension": 8, "densityLevel": 2}}),
            ),
            (
                "node2vec",
                serde_json::json!({"embeddingDimension": 8, "relationshipTypes": ["REL"]}),
            ),
        ] {
            let entry = algorithm(name).unwrap();
            entry
                .check(&valid)
                .unwrap_or_else(|error| panic!("{name}: {error}"));

            let mut misspelled = valid.clone();
            misspelled["embeddingDimensions"] = 8.into();
            let error = entry.check(&misspelled).unwrap_err();
            assert!(
                error.to_string().contains("embeddingDimensions"),
                "{name}: {error}"
            );
        }
        let error = algorithm("fastrp")
            .unwrap()
            .check(&serde_json::json!({"embeddingDimension": 0}))
            .unwrap_err();
        assert!(error.to_string().contains("mbedding"), "{error}");
        assert!(algorithm("hashgnn")
            .unwrap()
            .check(&serde_json::json!({}))
            .is_err());
    }

    /// Settings that were accepted and then ignored are gone, so the Shell's
    /// check now refuses them instead of letting them pass in silence.
    #[test]
    fn removed_settings_are_refused() {
        for (name, config, key) in [
            (
                "dijkstra",
                serde_json::json!({"sourceNode": 0, "useHeuristic": true}),
                "useHeuristic",
            ),
            ("louvain", serde_json::json!({"theta": 0.5}), "theta"),
            (
                "conductance",
                serde_json::json!({"communityProperty": "c", "hasRelationshipWeightProperty": true}),
                "hasRelationshipWeightProperty",
            ),
            (
                "approx_max_kcut",
                serde_json::json!({"hasRelationshipWeightProperty": true}),
                "hasRelationshipWeightProperty",
            ),
        ] {
            let error = algorithm(name).unwrap().check(&config).unwrap_err();
            assert!(error.to_string().contains(key), "{name}: {error}");
        }
    }

    /// Configuration keys are camelCase, one name per setting. Every
    /// cataloged algorithm's parsed configuration, as receipts record it,
    /// uses camelCase keys, and any other spelling of a key is refused.
    #[test]
    fn configuration_keys_are_camel_case_and_strict() {
        let snake = |key: &str| {
            let mut out = String::new();
            for ch in key.chars() {
                if ch.is_ascii_uppercase() {
                    out.push('_');
                    out.push(ch.to_ascii_lowercase());
                } else {
                    out.push(ch);
                }
            }
            out
        };
        for entry in algorithms() {
            let parsed = entry
                .parse(&required_settings(entry.name()))
                .unwrap_or_else(|error| panic!("{}: {error}", entry.name()));
            for (key, value) in parsed.as_object().unwrap() {
                assert!(
                    !key.contains('_'),
                    "{}: configuration key `{key}` is not camelCase",
                    entry.name()
                );
                if snake(key) == *key {
                    continue;
                }
                let mut spelled = parsed.as_object().unwrap().clone();
                spelled.remove(key);
                spelled.insert(snake(key), value.clone());
                let error = entry
                    .parse(&serde_json::Value::Object(spelled))
                    .expect_err(&format!(
                        "{}: `{}` should be refused",
                        entry.name(),
                        snake(key)
                    ));
                assert!(
                    error.to_string().contains(&snake(key)),
                    "{}: {error}",
                    entry.name()
                );
            }
        }
    }

    /// The settings an algorithm cannot run without, in canonical spelling.
    fn required_settings(name: &str) -> serde_json::Value {
        use serde_json::json;
        match name {
            "astar" => {
                json!({"sourceNode": 0, "targetNode": 1, "latitudeProperty": "lat", "longitudeProperty": "lon"})
            }
            "bellman_ford" | "delta_stepping" | "dijkstra" => json!({"sourceNode": 0}),
            "yens" => json!({"sourceNode": 0, "targetNode": 1}),
            "kspanningtree" => json!({"sourceNode": 0, "k": 2}),
            "steiner_tree" => json!({"sourceNode": 0, "targetNodes": [1]}),
            "spanning_tree" => json!({"sourceNode": 0}),
            "conductance" | "modularity" => json!({"communityProperty": "community"}),
            "indirect_exposure" => json!({"sanctionedProperty": "sanctioned"}),
            "kmeans" | "knn" | "filteredknn" => json!({"nodeProperty": "features"}),
            "scale_properties" => json!({"nodeProperties": ["features"]}),
            "hashgnn" => json!({"generateFeatures": {"dimension": 8, "densityLevel": 2}}),
            "to_undirected" => {
                json!({"relationshipType": "R", "mutateRelationshipType": "U", "mutateGraphName": "g"})
            }
            "collapse_path" => json!({"pathTemplates": [["R", "R"]]}),
            _ => json!({}),
        }
    }

    /// The application dispatchers read one weight key and default to
    /// unweighted, so a path request on a graph without weights runs.
    #[test]
    fn path_dispatchers_run_unweighted_on_a_graph_without_weights() {
        use crate::applications::algorithms::pathfinding::{
            handle_bellman_ford, handle_delta_stepping, handle_dijkstra, handle_yens,
        };
        use crate::types::catalog::{GraphCatalog, InMemoryGraphCatalog};

        let catalog: Arc<dyn GraphCatalog> = Arc::new(InMemoryGraphCatalog::new());
        catalog.set("chain", weightless_chain());
        let request = serde_json::json!({"graphName": "chain", "sourceNode": 0, "targetNode": 3});
        for (name, response) in [
            ("dijkstra", handle_dijkstra(&request, Arc::clone(&catalog))),
            ("yens", handle_yens(&request, Arc::clone(&catalog))),
            (
                "bellman_ford",
                handle_bellman_ford(&request, Arc::clone(&catalog)),
            ),
            (
                "delta_stepping",
                handle_delta_stepping(&request, Arc::clone(&catalog)),
            ),
        ] {
            assert_eq!(response["ok"], true, "{name}: {response}");
            assert!(response.to_string().contains("3.0"), "{name}: {response}");
        }
    }
}
