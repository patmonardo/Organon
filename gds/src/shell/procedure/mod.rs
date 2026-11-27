//! Typed local Procedure bindings for Shell Component calls.

mod algorithms;
mod control;
mod inputs;
mod pipelines;
mod store_api;

pub use control::*;

use crate::algo::algorithms::pathfinding::PathResult;
use crate::algo::algorithms::CentralityScore;
use crate::algo::algorithms::WriteResult;
use crate::algo::all_shortest_paths::AllShortestPathsMutateResult;
use crate::algo::all_shortest_paths::AllShortestPathsStats;
use crate::algo::approx_max_kcut::ApproxMaxKCutMutateResult;
use crate::algo::approx_max_kcut::ApproxMaxKCutStats;
use crate::algo::articulation_points::ArticulationPointRow;
use crate::algo::articulation_points::ArticulationPointsMutateResult;
use crate::algo::articulation_points::ArticulationPointsStats;
use crate::algo::astar::AStarMutateResult;
use crate::algo::astar::AStarStats;
use crate::algo::astar::AStarWriteSummary;
use crate::algo::bellman_ford::BellmanFordMutateResult;
use crate::algo::bellman_ford::BellmanFordStats;
use crate::algo::bellman_ford::BellmanFordWriteSummary;
use crate::algo::betweenness::BetweennessCentralityMutateResult;
use crate::algo::betweenness::BetweennessCentralityStats;
use crate::algo::bfs::BfsMutateResult;
use crate::algo::bfs::BfsStats;
use crate::algo::bfs::BfsWriteSummary;
use crate::algo::bridges::BridgesMutateResult;
use crate::algo::bridges::BridgesRow;
use crate::algo::bridges::BridgesStats;
use crate::algo::celf::CELFMutateResult;
use crate::algo::celf::CELFRow;
use crate::algo::celf::CELFStats;
use crate::algo::closeness::ClosenessCentralityMutateResult;
use crate::algo::closeness::ClosenessCentralityStats;
use crate::algo::conductance::ConductanceMutateResult;
use crate::algo::conductance::ConductanceStats;
use crate::algo::dag_longest_path::DagLongestPathMutateResult;
use crate::algo::dag_longest_path::DagLongestPathRow;
use crate::algo::dag_longest_path::DagLongestPathStats;
use crate::algo::degree_centrality::DegreeCentralityMutateResult;
use crate::algo::degree_centrality::DegreeCentralityStats;
use crate::algo::delta_stepping::DeltaSteppingMutateResult;
use crate::algo::delta_stepping::DeltaSteppingStats;
use crate::algo::delta_stepping::DeltaSteppingWriteSummary;
use crate::algo::dfs::DfsMutateResult;
use crate::algo::dfs::DfsStats;
use crate::algo::dfs::DfsWriteSummary;
use crate::algo::dijkstra::DijkstraMutateResult;
use crate::algo::dijkstra::DijkstraStats;
use crate::algo::dijkstra::DijkstraWriteSummary;
use crate::algo::harmonic::HarmonicCentralityMutateResult;
use crate::algo::harmonic::HarmonicCentralityStats;
use crate::algo::hits::HitsCentralityMutateResult;
use crate::algo::hits::HitsCentralityStats;
use crate::algo::k1coloring::K1ColoringMutateResult;
use crate::algo::k1coloring::K1ColoringStats;
use crate::algo::kcore::KCoreMutateResult;
use crate::algo::kcore::KCoreStats;
use crate::algo::kmeans::KMeansMutateResult;
use crate::algo::kmeans::KMeansStats;
use crate::algo::kspanningtree::KSpanningTreeMutateResult;
use crate::algo::kspanningtree::KSpanningTreeRow;
use crate::algo::kspanningtree::KSpanningTreeStats;
use crate::algo::label_propagation::spec::LabelPropMutateResult;
use crate::algo::label_propagation::spec::LabelPropStats;
use crate::algo::leiden::LeidenMutateResult;
use crate::algo::leiden::LeidenStats;
use crate::algo::louvain::LouvainMutateResult;
use crate::algo::louvain::LouvainStats;
use crate::algo::modularity::ModularityMutateResult;
use crate::algo::modularity::ModularityStats;
use crate::algo::pagerank::PageRankMutateResult;
use crate::algo::pagerank::PageRankStats;
use crate::algo::random_walk::RandomWalkMutateResult;
use crate::algo::random_walk::RandomWalkRow;
use crate::algo::random_walk::RandomWalkStats;
use crate::algo::random_walk::RandomWalkWriteSummary;
use crate::algo::scc::SccMutateResult;
use crate::algo::scc::SccStats;
use crate::algo::similarity::filtered_knn::FilteredKnnMutateResult;
use crate::algo::similarity::filtered_knn::FilteredKnnResultRow;
use crate::algo::similarity::filtered_knn::FilteredKnnStats;
use crate::algo::similarity::filtered_node_similarity::FilteredNodeSimilarityMutateResult;
use crate::algo::similarity::filtered_node_similarity::FilteredNodeSimilarityStats;
use crate::algo::similarity::knn::KnnMutateResult;
use crate::algo::similarity::knn::KnnResultRow;
use crate::algo::similarity::knn::KnnStats;
use crate::algo::similarity::node_similarity::NodeSimilarityMutateResult;
use crate::algo::similarity::node_similarity::NodeSimilarityResult;
use crate::algo::similarity::node_similarity::NodeSimilarityStats;
use crate::algo::spanning_tree::SpanningTreeMutateResult;
use crate::algo::spanning_tree::SpanningTreeRow;
use crate::algo::spanning_tree::SpanningTreeStats;
use crate::algo::spanning_tree::SpanningTreeWriteSummary;
use crate::algo::steiner_tree::SteinerTreeMutateResult;
use crate::algo::steiner_tree::SteinerTreeRow;
use crate::algo::steiner_tree::SteinerTreeStats;
use crate::algo::topological_sort::TopologicalSortMutateResult;
use crate::algo::topological_sort::TopologicalSortRow;
use crate::algo::topological_sort::TopologicalSortStats;
use crate::algo::topological_sort::TopologicalSortWriteSummary;
use crate::algo::triangle::TriangleMutateResult;
use crate::algo::triangle::TriangleStats;
use crate::algo::wcc::WccMutateResult;
use crate::algo::wcc::WccStats;
use crate::algo::yens::YensMutateResult;
use crate::algo::yens::YensStats;
use crate::algo::yens::YensWriteSummary;
use crate::collections::graphframe::GraphExecutionIntent;
use crate::procedures::centrality::ArticulationPointsFacade;
use crate::procedures::centrality::BetweennessCentralityFacade;
use crate::procedures::centrality::BridgesFacade;
use crate::procedures::centrality::CELFFacade;
use crate::procedures::centrality::ClosenessCentralityFacade;
use crate::procedures::centrality::DegreeCentralityFacade;
use crate::procedures::centrality::HarmonicCentralityFacade;
use crate::procedures::centrality::HitsCentralityFacade;
use crate::procedures::centrality::PageRankFacade;
use crate::procedures::community::ApproxMaxKCutFacade;
use crate::procedures::community::ApproxMaxKCutRow;
use crate::procedures::community::ConductanceFacade;
use crate::procedures::community::ConductanceRow;
use crate::procedures::community::K1ColoringFacade;
use crate::procedures::community::K1ColoringRow;
use crate::procedures::community::KCoreFacade;
use crate::procedures::community::KCoreRow;
use crate::procedures::community::KMeansFacade;
use crate::procedures::community::KMeansRow;
use crate::procedures::community::LabelPropagationFacade;
use crate::procedures::community::LabelPropagationRow;
use crate::procedures::community::LeidenFacade;
use crate::procedures::community::LeidenRow;
use crate::procedures::community::LouvainFacade;
use crate::procedures::community::LouvainRow;
use crate::procedures::community::ModularityFacade;
use crate::procedures::community::ModularityRow;
use crate::procedures::community::SccFacade;
use crate::procedures::community::SccRow;
use crate::procedures::community::TriangleFacade;
use crate::procedures::community::TriangleRow;
use crate::procedures::community::WccFacade;
use crate::procedures::community::WccRow;
use crate::procedures::embeddings::FastRPBuilder;
use crate::procedures::embeddings::FastRPRow;
use crate::procedures::embeddings::FastRPStats;
use crate::procedures::embeddings::GraphSageBuilder;
use crate::procedures::embeddings::GraphSageStats;
use crate::procedures::embeddings::HashGNNBuilder;
use crate::procedures::embeddings::HashGNNStats;
use crate::procedures::embeddings::Node2VecBuilder;
use crate::procedures::embeddings::Node2VecRow;
use crate::procedures::embeddings::Node2VecStats;
use crate::procedures::pathfinding::AStarBuilder;
use crate::procedures::pathfinding::AllShortestPathsBuilder;
use crate::procedures::pathfinding::AllShortestPathsRow;
use crate::procedures::pathfinding::BellmanFordBuilder;
use crate::procedures::pathfinding::BfsBuilder;
use crate::procedures::pathfinding::DagLongestPathBuilder;
use crate::procedures::pathfinding::DeltaSteppingBuilder;
use crate::procedures::pathfinding::DfsBuilder;
use crate::procedures::pathfinding::DijkstraBuilder;
use crate::procedures::pathfinding::KSpanningTreeBuilder;
use crate::procedures::pathfinding::RandomWalkBuilder;
use crate::procedures::pathfinding::SpanningTreeBuilder;
use crate::procedures::pathfinding::SteinerTreeBuilder;
use crate::procedures::pathfinding::TopologicalSortBuilder;
use crate::procedures::pathfinding::YensBuilder;
use crate::procedures::pipelines::LocalPipelinesProcedureFacade;
use crate::procedures::pipelines::PipelineCatalogResult;
use crate::procedures::pipelines::PipelineExistsResult;
use crate::procedures::pipelines::PipelineInfoResult;
use crate::procedures::pipelines::{
    AnyMap, NodeClassificationPipelineTrainResult, NodeClassificationStreamResult,
    NodePipelineInfoResult,
};
use crate::procedures::similarity::FilteredKnnFacade;
use crate::procedures::similarity::FilteredNodeSimilarityFacade;
use crate::procedures::similarity::KnnFacade;
use crate::procedures::similarity::NodeSimilarityFacade;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::Orientation;
use crate::shell::ShellAddress;
use crate::shell::ShellComponentCall;
use crate::shell::ShellComponentExecutionKind;
use crate::shell::ShellComponentId;
use crate::shell::ShellComponentMode;
use crate::shell::ShellComponentPlan;
use crate::task::evaluator::TaskEvaluator;
use crate::task::evaluator::TaskExecutionContext;
use crate::task::memory::MemoryRange;
use crate::task::runtime::TaskFrameKind;
use crate::task::spec::TaskMonitoringLevel;
use crate::types::graph_store::GraphStoreRead;
use crate::types::prelude::DefaultGraphStore;
use serde_json::Value;
use std::collections::hash_map::DefaultHasher;
use std::hash::Hash;
use std::hash::Hasher;
use std::sync::Arc;
use std::time::Instant;

use crate::procedures::GraphFacade;

pub enum ShellProcedureBinding {
    ApproxMaxKCut {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: ApproxMaxKCutFacade,
        output_property: Option<String>,
    },
    ArticulationPoints {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: ArticulationPointsFacade,
        output_property: Option<String>,
    },
    AllShortestPaths {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: AllShortestPathsBuilder,
        output_property: Option<String>,
    },
    AStar {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: AStarBuilder,
        output_property: Option<String>,
    },
    BellmanFord {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: BellmanFordBuilder,
        output_property: Option<String>,
    },
    Betweenness {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: BetweennessCentralityFacade,
        output_property: Option<String>,
    },
    Bfs {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: BfsBuilder,
        output_property: Option<String>,
    },
    Bridges {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: BridgesFacade,
        output_property: Option<String>,
    },
    Celf {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: CELFFacade,
        output_property: Option<String>,
    },
    Closeness {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: ClosenessCentralityFacade,
        output_property: Option<String>,
    },
    Conductance {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: ConductanceFacade,
        output_property: Option<String>,
    },
    DegreeCentrality {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: DegreeCentralityFacade,
        output_property: Option<String>,
    },
    Dfs {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: DfsBuilder,
        output_property: Option<String>,
    },
    DeltaStepping {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: DeltaSteppingBuilder,
        output_property: Option<String>,
    },
    DagLongestPath {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: DagLongestPathBuilder,
        output_property: Option<String>,
    },
    Dijkstra {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: DijkstraBuilder,
        output_property: Option<String>,
    },
    Harmonic {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: HarmonicCentralityFacade,
        output_property: Option<String>,
    },
    Hits {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: HitsCentralityFacade,
        output_property: Option<String>,
    },
    K1Coloring {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: K1ColoringFacade,
        output_property: Option<String>,
    },
    KCore {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: KCoreFacade,
        output_property: Option<String>,
    },
    KMeans {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: KMeansFacade,
        output_property: Option<String>,
    },
    LabelPropagation {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: LabelPropagationFacade,
        output_property: Option<String>,
    },
    Leiden {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: LeidenFacade,
        output_property: Option<String>,
    },
    Louvain {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: LouvainFacade,
        output_property: Option<String>,
    },
    Modularity {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: ModularityFacade,
        output_property: Option<String>,
    },
    Scc {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: SccFacade,
        output_property: Option<String>,
    },
    Triangle {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: TriangleFacade,
        output_property: Option<String>,
    },
    Wcc {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: WccFacade,
        output_property: Option<String>,
    },
    Knn {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: KnnFacade,
        output_property: Option<String>,
    },
    FilteredKnn {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: FilteredKnnFacade,
        output_property: Option<String>,
    },
    NodeSimilarity {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: NodeSimilarityFacade,
        output_property: Option<String>,
    },
    FilteredNodeSimilarity {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: FilteredNodeSimilarityFacade,
        output_property: Option<String>,
    },
    FastRP {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: FastRPBuilder,
    },
    Node2Vec {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: Node2VecBuilder,
    },
    GraphSage {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: GraphSageBuilder,
    },
    HashGNN {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: HashGNNBuilder,
    },
    KSpanningTree {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: KSpanningTreeBuilder,
        output_property: Option<String>,
    },
    ProjectionEval {
        component: ShellComponentId,
        mode: ShellComponentMode,
        output_property: Option<String>,
        graph: Arc<DefaultGraphStore>,
        input: serde_json::Value,
    },
    PageRank {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: PageRankFacade,
        output_property: Option<String>,
    },
    RandomWalk {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: RandomWalkBuilder,
        output_property: Option<String>,
    },
    SpanningTree {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: SpanningTreeBuilder,
        output_property: Option<String>,
    },
    SteinerTree {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: SteinerTreeBuilder,
        output_property: Option<String>,
    },
    TopologicalSort {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: TopologicalSortBuilder,
        output_property: Option<String>,
    },
    Yens {
        component: ShellComponentId,
        mode: ShellComponentMode,
        procedure: YensBuilder,
        output_property: Option<String>,
    },
    Pipeline {
        component: ShellComponentId,
        mode: ShellComponentMode,
        facade: Arc<LocalPipelinesProcedureFacade>,
        procedure: ShellPipelineProcedure,
    },
    StoreApi {
        component: ShellComponentId,
        mode: ShellComponentMode,
        graph_catalog: Arc<dyn crate::types::catalog::GraphCatalog>,
        store: Arc<DefaultGraphStore>,
        input: serde_json::Value,
    },
}

impl ShellProcedureBinding {
    pub fn component(&self) -> ShellComponentId {
        match self {
            Self::ApproxMaxKCut { component, .. }
            | Self::ArticulationPoints { component, .. }
            | Self::AllShortestPaths { component, .. }
            | Self::AStar { component, .. }
            | Self::BellmanFord { component, .. }
            | Self::Betweenness { component, .. }
            | Self::Bfs { component, .. }
            | Self::Bridges { component, .. }
            | Self::Celf { component, .. }
            | Self::Closeness { component, .. }
            | Self::Conductance { component, .. }
            | Self::DegreeCentrality { component, .. }
            | Self::Dfs { component, .. }
            | Self::DeltaStepping { component, .. }
            | Self::DagLongestPath { component, .. }
            | Self::Dijkstra { component, .. }
            | Self::Harmonic { component, .. }
            | Self::Hits { component, .. }
            | Self::K1Coloring { component, .. }
            | Self::KCore { component, .. }
            | Self::KMeans { component, .. }
            | Self::LabelPropagation { component, .. }
            | Self::Leiden { component, .. }
            | Self::Louvain { component, .. }
            | Self::Modularity { component, .. }
            | Self::Scc { component, .. }
            | Self::Triangle { component, .. }
            | Self::Wcc { component, .. }
            | Self::Knn { component, .. }
            | Self::FilteredKnn { component, .. }
            | Self::NodeSimilarity { component, .. }
            | Self::FilteredNodeSimilarity { component, .. }
            | Self::FastRP { component, .. }
            | Self::Node2Vec { component, .. }
            | Self::GraphSage { component, .. }
            | Self::HashGNN { component, .. }
            | Self::KSpanningTree { component, .. }
            | Self::ProjectionEval { component, .. }
            | Self::PageRank { component, .. }
            | Self::RandomWalk { component, .. }
            | Self::SpanningTree { component, .. }
            | Self::SteinerTree { component, .. }
            | Self::TopologicalSort { component, .. }
            | Self::Yens { component, .. }
            | Self::Pipeline { component, .. }
            | Self::StoreApi { component, .. } => *component,
        }
    }

    pub fn mode(&self) -> ShellComponentMode {
        match self {
            Self::ApproxMaxKCut { mode, .. }
            | Self::ArticulationPoints { mode, .. }
            | Self::AllShortestPaths { mode, .. }
            | Self::AStar { mode, .. }
            | Self::BellmanFord { mode, .. }
            | Self::Betweenness { mode, .. }
            | Self::Bfs { mode, .. }
            | Self::Bridges { mode, .. }
            | Self::Celf { mode, .. }
            | Self::Closeness { mode, .. }
            | Self::Conductance { mode, .. }
            | Self::DegreeCentrality { mode, .. }
            | Self::Dfs { mode, .. }
            | Self::DeltaStepping { mode, .. }
            | Self::DagLongestPath { mode, .. }
            | Self::Dijkstra { mode, .. }
            | Self::Harmonic { mode, .. }
            | Self::Hits { mode, .. }
            | Self::K1Coloring { mode, .. }
            | Self::KCore { mode, .. }
            | Self::KMeans { mode, .. }
            | Self::LabelPropagation { mode, .. }
            | Self::Leiden { mode, .. }
            | Self::Louvain { mode, .. }
            | Self::Modularity { mode, .. }
            | Self::Scc { mode, .. }
            | Self::Triangle { mode, .. }
            | Self::Wcc { mode, .. }
            | Self::Knn { mode, .. }
            | Self::FilteredKnn { mode, .. }
            | Self::NodeSimilarity { mode, .. }
            | Self::FilteredNodeSimilarity { mode, .. }
            | Self::FastRP { mode, .. }
            | Self::Node2Vec { mode, .. }
            | Self::GraphSage { mode, .. }
            | Self::HashGNN { mode, .. }
            | Self::KSpanningTree { mode, .. }
            | Self::ProjectionEval { mode, .. }
            | Self::PageRank { mode, .. }
            | Self::RandomWalk { mode, .. }
            | Self::SpanningTree { mode, .. }
            | Self::SteinerTree { mode, .. }
            | Self::TopologicalSort { mode, .. }
            | Self::Yens { mode, .. }
            | Self::Pipeline { mode, .. }
            | Self::StoreApi { mode, .. } => *mode,
        }
    }

    pub fn invoke(self) -> Result<ShellProcedureResult, ShellProcedureError> {
        match self {
            Self::ApproxMaxKCut {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_approx_max_kcut(mode, procedure, output_property),
            Self::ArticulationPoints {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_articulation_points(mode, procedure, output_property),
            Self::AllShortestPaths {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_all_shortest_paths(mode, procedure, output_property),
            Self::AStar {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_astar(mode, procedure, output_property),
            Self::BellmanFord {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_bellman_ford(mode, procedure, output_property),
            Self::Betweenness {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_betweenness(mode, procedure, output_property),
            Self::Bfs {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_bfs(mode, procedure, output_property),
            Self::Bridges {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_bridges(mode, procedure, output_property),
            Self::Celf {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_celf(mode, procedure, output_property),
            Self::Closeness {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_closeness(mode, procedure, output_property),
            Self::Conductance {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_conductance(mode, procedure, output_property),
            Self::DegreeCentrality {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_degree_centrality(mode, procedure, output_property),
            Self::Dfs {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_dfs(mode, procedure, output_property),
            Self::DeltaStepping {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_delta_stepping(mode, procedure, output_property),
            Self::DagLongestPath {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_dag_longest_path(mode, procedure, output_property),
            Self::Dijkstra {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_dijkstra(mode, procedure, output_property),
            Self::Harmonic {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_harmonic(mode, procedure, output_property),
            Self::Hits {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_hits(mode, procedure, output_property),
            Self::K1Coloring {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_k1coloring(mode, procedure, output_property),
            Self::KCore {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_kcore(mode, procedure, output_property),
            Self::KMeans {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_kmeans(mode, procedure, output_property),
            Self::LabelPropagation {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_label_propagation(mode, procedure, output_property),
            Self::Leiden {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_leiden(mode, procedure, output_property),
            Self::Louvain {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_louvain(mode, procedure, output_property),
            Self::Modularity {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_modularity(mode, procedure, output_property),
            Self::Scc {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_scc(mode, procedure, output_property),
            Self::Triangle {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_triangle(mode, procedure, output_property),
            Self::Wcc {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_wcc(mode, procedure, output_property),
            Self::Knn {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_knn(mode, procedure, output_property),
            Self::FilteredKnn {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_filtered_knn(mode, procedure, output_property),
            Self::NodeSimilarity {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_node_similarity(mode, procedure, output_property),
            Self::FilteredNodeSimilarity {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_filtered_node_similarity(mode, procedure, output_property),
            Self::FastRP {
                mode, procedure, ..
            } => algorithms::invoke_fast_rp(mode, procedure),
            Self::Node2Vec {
                mode, procedure, ..
            } => algorithms::invoke_node2vec(mode, procedure),
            Self::GraphSage {
                mode, procedure, ..
            } => algorithms::invoke_graphsage(mode, procedure),
            Self::HashGNN {
                mode, procedure, ..
            } => algorithms::invoke_hash_gnn(mode, procedure),
            Self::KSpanningTree {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_kspanning_tree(mode, procedure, output_property),
            Self::ProjectionEval {
                mode,
                output_property,
                graph,
                input,
                ..
            } => algorithms::invoke_projection_eval(mode, graph, input, output_property),
            Self::PageRank {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_pagerank(mode, procedure, output_property),
            Self::RandomWalk {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_random_walk(mode, procedure, output_property),
            Self::SpanningTree {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_spanning_tree(mode, procedure, output_property),
            Self::SteinerTree {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_steiner_tree(mode, procedure, output_property),
            Self::TopologicalSort {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_topological_sort(mode, procedure, output_property),
            Self::Yens {
                mode,
                procedure,
                output_property,
                ..
            } => algorithms::invoke_yens(mode, procedure, output_property),
            Self::Pipeline {
                facade, procedure, ..
            } => pipelines::invoke_pipeline(facade.as_ref(), procedure),
            Self::StoreApi {
                component,
                mode,
                graph_catalog,
                store,
                input,
            } => store_api::invoke_store_api(
                component,
                mode,
                graph_catalog.as_ref(),
                store.as_ref(),
                input,
            ),
        }
    }
}

pub enum ShellPipelineProcedure {
    CreateLinkPrediction {
        pipeline_name: String,
    },
    CreateNodeClassification {
        pipeline_name: String,
    },
    CreateNodeRegression {
        pipeline_name: String,
    },
    TrainNodeClassification {
        graph_name: String,
        configuration: AnyMap,
    },
    StreamNodeClassification {
        graph_name: String,
        configuration: AnyMap,
    },
    List {
        pipeline_name: Option<String>,
    },
    Exists {
        pipeline_name: String,
    },
    Drop {
        pipeline_name: String,
        fail_if_missing: bool,
    },
}

pub enum ShellProcedureResult {
    ApproxMaxKCutStream(Vec<ApproxMaxKCutRow>),
    ApproxMaxKCutStats(ApproxMaxKCutStats),
    ApproxMaxKCutEstimate(MemoryRange),
    ApproxMaxKCutMutate(ApproxMaxKCutMutateResult),
    ApproxMaxKCutWrite(WriteResult),
    ArticulationPointsStream(Vec<ArticulationPointRow>),
    ArticulationPointsStats(ArticulationPointsStats),
    ArticulationPointsEstimate(MemoryRange),
    ArticulationPointsMutate(ArticulationPointsMutateResult),
    ArticulationPointsWrite(WriteResult),
    AllShortestPathsStream(Vec<AllShortestPathsRow>),
    AllShortestPathsStats(AllShortestPathsStats),
    AllShortestPathsEstimate(MemoryRange),
    AllShortestPathsMutate(AllShortestPathsMutateResult),
    AllShortestPathsWrite(WriteResult),
    AStarStream(Vec<PathResult>),
    AStarStats(AStarStats),
    AStarEstimate(MemoryRange),
    AStarMutate(AStarMutateResult),
    AStarWrite(AStarWriteSummary),
    BellmanFordStream(Vec<PathResult>),
    BellmanFordStats(BellmanFordStats),
    BellmanFordEstimate(MemoryRange),
    BellmanFordMutate(BellmanFordMutateResult),
    BellmanFordWrite(BellmanFordWriteSummary),
    BetweennessStream(Vec<CentralityScore>),
    BetweennessStats(BetweennessCentralityStats),
    BetweennessEstimate(MemoryRange),
    BetweennessMutate(BetweennessCentralityMutateResult),
    BetweennessWrite(WriteResult),
    BfsStream(Vec<PathResult>),
    BfsStats(BfsStats),
    BfsEstimate(MemoryRange),
    BfsMutate(BfsMutateResult),
    BfsWrite(BfsWriteSummary),
    BridgesStream(Vec<BridgesRow>),
    BridgesStats(BridgesStats),
    BridgesEstimate(MemoryRange),
    BridgesMutate(BridgesMutateResult),
    BridgesWrite(WriteResult),
    CelfStream(Vec<CELFRow>),
    CelfStats(CELFStats),
    CelfEstimate(MemoryRange),
    CelfMutate(CELFMutateResult),
    CelfWrite(WriteResult),
    ClosenessStream(Vec<CentralityScore>),
    ClosenessStats(ClosenessCentralityStats),
    ClosenessEstimate(MemoryRange),
    ClosenessMutate(ClosenessCentralityMutateResult),
    ClosenessWrite(WriteResult),
    ConductanceStream(Vec<ConductanceRow>),
    ConductanceStats(ConductanceStats),
    ConductanceEstimate(MemoryRange),
    ConductanceMutate(ConductanceMutateResult),
    ConductanceWrite(WriteResult),
    DegreeCentralityStream(Vec<CentralityScore>),
    DegreeCentralityStats(DegreeCentralityStats),
    DegreeCentralityEstimate(MemoryRange),
    DegreeCentralityMutate(DegreeCentralityMutateResult),
    DegreeCentralityWrite(WriteResult),
    DfsStream(Vec<PathResult>),
    DfsStats(DfsStats),
    DfsEstimate(MemoryRange),
    DfsMutate(DfsMutateResult),
    DfsWrite(DfsWriteSummary),
    DeltaSteppingStream(Vec<PathResult>),
    DeltaSteppingStats(DeltaSteppingStats),
    DeltaSteppingEstimate(MemoryRange),
    DeltaSteppingMutate(DeltaSteppingMutateResult),
    DeltaSteppingWrite(DeltaSteppingWriteSummary),
    DagLongestPathStream(Vec<DagLongestPathRow>),
    DagLongestPathStats(DagLongestPathStats),
    DagLongestPathEstimate(MemoryRange),
    DagLongestPathMutate(DagLongestPathMutateResult),
    DagLongestPathWrite(WriteResult),
    DijkstraStream(Vec<PathResult>),
    DijkstraStats(DijkstraStats),
    DijkstraEstimate(MemoryRange),
    DijkstraMutate(DijkstraMutateResult),
    DijkstraWrite(DijkstraWriteSummary),
    HarmonicStream(Vec<CentralityScore>),
    HarmonicStats(HarmonicCentralityStats),
    HarmonicEstimate(MemoryRange),
    HarmonicMutate(HarmonicCentralityMutateResult),
    HarmonicWrite(WriteResult),
    HitsStream(Vec<CentralityScore>),
    HitsStats(HitsCentralityStats),
    HitsEstimate(MemoryRange),
    HitsMutate(HitsCentralityMutateResult),
    HitsWrite(WriteResult),
    K1ColoringStream(Vec<K1ColoringRow>),
    K1ColoringStats(K1ColoringStats),
    K1ColoringEstimate(MemoryRange),
    K1ColoringMutate(K1ColoringMutateResult),
    K1ColoringWrite(WriteResult),
    KCoreStream(Vec<KCoreRow>),
    KCoreStats(KCoreStats),
    KCoreEstimate(MemoryRange),
    KCoreMutate(KCoreMutateResult),
    KCoreWrite(WriteResult),
    KMeansStream(Vec<KMeansRow>),
    KMeansStats(KMeansStats),
    KMeansEstimate(MemoryRange),
    KMeansMutate(KMeansMutateResult),
    KMeansWrite(WriteResult),
    LabelPropagationStream(Vec<LabelPropagationRow>),
    LabelPropagationStats(LabelPropStats),
    LabelPropagationEstimate(MemoryRange),
    LabelPropagationMutate(LabelPropMutateResult),
    LabelPropagationWrite(WriteResult),
    LeidenStream(Vec<LeidenRow>),
    LeidenStats(LeidenStats),
    LeidenEstimate(MemoryRange),
    LeidenMutate(LeidenMutateResult),
    LeidenWrite(WriteResult),
    LouvainStream(Vec<LouvainRow>),
    LouvainStats(LouvainStats),
    LouvainEstimate(MemoryRange),
    LouvainMutate(LouvainMutateResult),
    LouvainWrite(WriteResult),
    ModularityStream(Vec<ModularityRow>),
    ModularityStats(ModularityStats),
    ModularityEstimate(MemoryRange),
    ModularityMutate(ModularityMutateResult),
    ModularityWrite(WriteResult),
    SccStream(Vec<SccRow>),
    SccStats(SccStats),
    SccEstimate(MemoryRange),
    SccMutate(SccMutateResult),
    SccWrite(WriteResult),
    TriangleStream(Vec<TriangleRow>),
    TriangleStats(TriangleStats),
    TriangleEstimate(MemoryRange),
    TriangleMutate(TriangleMutateResult),
    TriangleWrite(WriteResult),
    WccStream(Vec<WccRow>),
    WccStats(WccStats),
    WccEstimate(MemoryRange),
    WccMutate(WccMutateResult),
    WccWrite(WriteResult),
    KnnStream(Vec<KnnResultRow>),
    KnnStats(KnnStats),
    KnnEstimate(MemoryRange),
    KnnMutate(KnnMutateResult),
    KnnWrite(WriteResult),
    FilteredKnnStream(Vec<FilteredKnnResultRow>),
    FilteredKnnStats(FilteredKnnStats),
    FilteredKnnEstimate(MemoryRange),
    FilteredKnnMutate(FilteredKnnMutateResult),
    FilteredKnnWrite(WriteResult),
    NodeSimilarityStream(Vec<NodeSimilarityResult>),
    NodeSimilarityStats(NodeSimilarityStats),
    NodeSimilarityEstimate(MemoryRange),
    NodeSimilarityMutate(NodeSimilarityMutateResult),
    NodeSimilarityWrite(WriteResult),
    FilteredNodeSimilarityStream(Vec<NodeSimilarityResult>),
    FilteredNodeSimilarityStats(FilteredNodeSimilarityStats),
    FilteredNodeSimilarityEstimate(MemoryRange),
    FilteredNodeSimilarityMutate(FilteredNodeSimilarityMutateResult),
    FilteredNodeSimilarityWrite(WriteResult),
    FastRPStream(Vec<FastRPRow>),
    FastRPStats(FastRPStats),
    Node2VecStream(Vec<Node2VecRow>),
    Node2VecStats(Node2VecStats),
    GraphSageStats(GraphSageStats),
    HashGNNStats(HashGNNStats),
    KSpanningTreeStream(Vec<KSpanningTreeRow>),
    KSpanningTreeStats(KSpanningTreeStats),
    KSpanningTreeEstimate(MemoryRange),
    KSpanningTreeMutate(KSpanningTreeMutateResult),
    KSpanningTreeWrite(WriteResult),
    PageRankStream(Vec<CentralityScore>),
    PageRankStats(PageRankStats),
    PageRankEstimate(MemoryRange),
    PageRankMutate(PageRankMutateResult),
    PageRankWrite(WriteResult),
    RandomWalkStream(Vec<RandomWalkRow>),
    RandomWalkStats(RandomWalkStats),
    RandomWalkEstimate(MemoryRange),
    RandomWalkMutate(RandomWalkMutateResult),
    RandomWalkWrite(RandomWalkWriteSummary),
    SpanningTreeStream(Vec<SpanningTreeRow>),
    SpanningTreeStats(SpanningTreeStats),
    SpanningTreeEstimate(MemoryRange),
    SpanningTreeMutate(SpanningTreeMutateResult),
    SpanningTreeWrite(SpanningTreeWriteSummary),
    SteinerTreeStream(Vec<SteinerTreeRow>),
    SteinerTreeStats(SteinerTreeStats),
    SteinerTreeEstimate(MemoryRange),
    SteinerTreeMutate(SteinerTreeMutateResult),
    SteinerTreeWrite(WriteResult),
    TopologicalSortStream(Vec<TopologicalSortRow>),
    TopologicalSortStats(TopologicalSortStats),
    TopologicalSortEstimate(MemoryRange),
    TopologicalSortMutate(TopologicalSortMutateResult),
    TopologicalSortWrite(TopologicalSortWriteSummary),
    YensStream(Vec<PathResult>),
    YensStats(YensStats),
    YensEstimate(MemoryRange),
    YensMutate(YensMutateResult),
    YensWrite(YensWriteSummary),
    LinkPredictionPipeline(Vec<PipelineInfoResult>),
    NodePipeline(Vec<NodePipelineInfoResult>),
    NodeClassificationTrain(Vec<NodeClassificationPipelineTrainResult>),
    NodeClassificationStream(Vec<NodeClassificationStreamResult>),
    PipelineCatalog(Vec<PipelineCatalogResult>),
    PipelineExists(Vec<PipelineExistsResult>),
    StoreApi(serde_json::Value),
}

impl ShellProcedureResult {
    fn monitoring_detail(&self) -> Option<String> {
        macro_rules! stream_len {
            ($value:expr; $($variant:ident),+ $(,)?) => {
                match $value {
                    $(Self::$variant(rows) => Some(rows.len()),)+
                    _ => None,
                }
            };
        }

        if let Some(result_items) = stream_len!(
            self;
            ApproxMaxKCutStream,
            ArticulationPointsStream,
            AllShortestPathsStream,
            AStarStream,
            BellmanFordStream,
            BetweennessStream,
            BfsStream,
            BridgesStream,
            CelfStream,
            ClosenessStream,
            ConductanceStream,
            DegreeCentralityStream,
            DfsStream,
            DeltaSteppingStream,
            DagLongestPathStream,
            DijkstraStream,
            HarmonicStream,
            HitsStream,
            K1ColoringStream,
            KCoreStream,
            KMeansStream,
            LabelPropagationStream,
            LeidenStream,
            LouvainStream,
            ModularityStream,
            SccStream,
            TriangleStream,
            WccStream,
            KnnStream,
            FilteredKnnStream,
            NodeSimilarityStream,
            FilteredNodeSimilarityStream,
            FastRPStream,
            Node2VecStream,
            KSpanningTreeStream,
            PageRankStream,
            RandomWalkStream,
            SpanningTreeStream,
            SteinerTreeStream,
            TopologicalSortStream,
            YensStream,
            LinkPredictionPipeline,
            NodePipeline,
            NodeClassificationTrain,
            NodeClassificationStream,
            PipelineCatalog,
            PipelineExists
        ) {
            return Some(format!("result_items={}", result_items));
        }

        if let Self::StoreApi(payload) = self {
            if let Some(status) = payload.get("status").and_then(|value| value.as_str()) {
                return Some(format!("status={}", status));
            }
            return Some("status=ok".to_string());
        }

        match self {
            Self::BfsStats(stats) => {
                return Some(format!(
                    "nodes_visited={} max_depth_reached={} execution_time_ms={}",
                    stats.nodes_visited, stats.max_depth_reached, stats.execution_time_ms
                ));
            }
            Self::PageRankStats(stats) => {
                return Some(format!(
                    "node_count={} iterations_ran={} converged={} execution_time_ms={}",
                    stats.node_count,
                    stats.iterations_ran,
                    stats.converged,
                    stats.execution_time_ms
                ));
            }
            _ => {}
        }

        match self {
            Self::ApproxMaxKCutEstimate(memory)
            | Self::ArticulationPointsEstimate(memory)
            | Self::AllShortestPathsEstimate(memory)
            | Self::AStarEstimate(memory)
            | Self::BellmanFordEstimate(memory)
            | Self::BetweennessEstimate(memory)
            | Self::BfsEstimate(memory)
            | Self::BridgesEstimate(memory)
            | Self::CelfEstimate(memory)
            | Self::ClosenessEstimate(memory)
            | Self::ConductanceEstimate(memory)
            | Self::DegreeCentralityEstimate(memory)
            | Self::DfsEstimate(memory)
            | Self::DeltaSteppingEstimate(memory)
            | Self::DagLongestPathEstimate(memory)
            | Self::DijkstraEstimate(memory)
            | Self::HarmonicEstimate(memory)
            | Self::HitsEstimate(memory)
            | Self::K1ColoringEstimate(memory)
            | Self::KCoreEstimate(memory)
            | Self::KMeansEstimate(memory)
            | Self::LabelPropagationEstimate(memory)
            | Self::LeidenEstimate(memory)
            | Self::LouvainEstimate(memory)
            | Self::ModularityEstimate(memory)
            | Self::SccEstimate(memory)
            | Self::TriangleEstimate(memory)
            | Self::WccEstimate(memory)
            | Self::KnnEstimate(memory)
            | Self::FilteredKnnEstimate(memory)
            | Self::NodeSimilarityEstimate(memory)
            | Self::FilteredNodeSimilarityEstimate(memory)
            | Self::KSpanningTreeEstimate(memory)
            | Self::PageRankEstimate(memory)
            | Self::RandomWalkEstimate(memory)
            | Self::SpanningTreeEstimate(memory)
            | Self::SteinerTreeEstimate(memory)
            | Self::TopologicalSortEstimate(memory)
            | Self::YensEstimate(memory) => Some(format!(
                "estimate_bytes_min={} estimate_bytes_max={}",
                memory.min(),
                memory.max()
            )),
            _ => None,
        }
    }
}

pub struct ShellProcedureInvocation {
    component: ShellComponentId,
    mode: ShellComponentMode,
    result: ShellProcedureResult,
}

impl ShellProcedureInvocation {
    pub fn component(&self) -> ShellComponentId {
        self.component
    }

    pub fn mode(&self) -> ShellComponentMode {
        self.mode
    }

    pub fn result(&self) -> &ShellProcedureResult {
        &self.result
    }

    pub fn into_result(self) -> ShellProcedureResult {
        self.result
    }
}

pub struct ShellProcedurePlanResult {
    origin: ShellAddress,
    invocations: Vec<ShellProcedureInvocation>,
}

impl ShellProcedurePlanResult {
    pub fn origin(&self) -> ShellAddress {
        self.origin
    }

    pub fn invocations(&self) -> &[ShellProcedureInvocation] {
        &self.invocations
    }

    pub fn len(&self) -> usize {
        self.invocations.len()
    }

    pub fn is_empty(&self) -> bool {
        self.invocations.is_empty()
    }
}

pub struct ShellProcedurePlanBinding {
    origin: ShellAddress,
    bindings: Vec<ShellProcedureBinding>,
}

impl ShellProcedurePlanBinding {
    pub fn origin(&self) -> ShellAddress {
        self.origin
    }

    pub fn bindings(&self) -> &[ShellProcedureBinding] {
        &self.bindings
    }

    pub fn len(&self) -> usize {
        self.bindings.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bindings.is_empty()
    }

    pub fn invoke(self) -> Result<ShellProcedurePlanResult, ShellProcedureError> {
        let mut invocations = Vec::with_capacity(self.bindings.len());

        for binding in self.bindings {
            let component = binding.component();
            let mode = binding.mode();
            let result = binding.invoke()?;
            invocations.push(ShellProcedureInvocation {
                component,
                mode,
                result,
            });
        }

        Ok(ShellProcedurePlanResult {
            origin: self.origin,
            invocations,
        })
    }
}

#[derive(Clone)]
pub struct ShellProcedureEvaluator {
    graph: GraphFacade,
    pipelines: Arc<LocalPipelinesProcedureFacade>,
}

/// Compatibility name for callers not yet migrated to the evaluator boundary.
pub type ShellProcedureRuntime = ShellProcedureEvaluator;

impl ShellProcedureEvaluator {
    fn call_config_fingerprint(call: &ShellComponentCall) -> String {
        let mut hasher = DefaultHasher::new();
        call.component.as_str().hash(&mut hasher);
        format!("{:?}", call.mode).hash(&mut hasher);

        for (key, value) in &call.inputs {
            key.hash(&mut hasher);
            Self::canonical_value_string(value).hash(&mut hasher);
        }

        format!("fingerprint={:016x}", hasher.finish())
    }

    fn call_execution_shape(call: &ShellComponentCall) -> String {
        if call.inputs.is_empty() {
            return "shape=none".to_string();
        }

        let entries = call
            .inputs
            .iter()
            .map(|(key, value)| format!("{}:{}", key, Self::value_shape(value)))
            .collect::<Vec<_>>()
            .join("|");

        format!("shape={}", entries)
    }

    fn value_shape(value: &Value) -> String {
        match value {
            Value::Null => "null".to_string(),
            Value::Bool(_) => "bool".to_string(),
            Value::String(_) => "string".to_string(),
            Value::Number(number) if number.is_u64() => "u64".to_string(),
            Value::Number(number) if number.is_i64() => "i64".to_string(),
            Value::Number(_) => "f64".to_string(),
            Value::Array(values) => format!("array[len={}]", values.len()),
            Value::Object(entries) => format!("object[len={}]", entries.len()),
        }
    }

    fn canonical_value_string(value: &Value) -> String {
        match value {
            Value::Null => "null".to_string(),
            Value::Bool(boolean) => boolean.to_string(),
            Value::String(text) => format!("\"{}\"", text),
            Value::Number(number) => number.to_string(),
            Value::Array(values) => format!(
                "[{}]",
                values
                    .iter()
                    .map(Self::canonical_value_string)
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            Value::Object(entries) => {
                let mut pairs = entries
                    .iter()
                    .map(|(key, value)| (key.as_str(), Self::canonical_value_string(value)))
                    .collect::<Vec<_>>();
                pairs.sort_by(|left, right| left.0.cmp(right.0));

                format!(
                    "{{{}}}",
                    pairs
                        .into_iter()
                        .map(|(key, value)| format!("\"{}\":{}", key, value))
                        .collect::<Vec<_>>()
                        .join(",")
                )
            }
        }
    }

    fn monitoring_result_kind(mode: ShellComponentMode) -> &'static str {
        match mode {
            ShellComponentMode::Invoke => "invoke",
            ShellComponentMode::Stream => "stream",
            ShellComponentMode::Stats => "stats",
            ShellComponentMode::Estimate => "estimate",
            ShellComponentMode::Mutate => "mutate",
            ShellComponentMode::Write => "write",
        }
    }

    fn shell_error_classification(error: &ShellProcedureError) -> &'static str {
        error.monitoring_classification()
    }

    pub fn new(graph: GraphFacade, pipelines: LocalPipelinesProcedureFacade) -> Self {
        Self {
            graph,
            pipelines: Arc::new(pipelines),
        }
    }

    pub fn graph(&self) -> &GraphFacade {
        &self.graph
    }

    pub fn pipelines(&self) -> &LocalPipelinesProcedureFacade {
        self.pipelines.as_ref()
    }

    pub fn bind(
        &self,
        call: &ShellComponentCall,
    ) -> Result<ShellProcedureBinding, ShellProcedureError> {
        let descriptor = call
            .descriptor()
            .ok_or(ShellProcedureError::UnknownComponent(call.component))?;

        match descriptor.execution_kind {
            ShellComponentExecutionKind::Pipeline => {
                pipelines::bind_pipeline(Arc::clone(&self.pipelines), self.graph.store(), call)
            }
            ShellComponentExecutionKind::Algorithm => self.graph.bind_shell_component(call),
            ShellComponentExecutionKind::StoreApi => {
                store_api::bind_store_api(&self.graph, self.pipelines.graph_catalog(), call)
            }
        }
    }

    pub fn invoke(
        &self,
        call: &ShellComponentCall,
    ) -> Result<ShellProcedureResult, ShellProcedureError> {
        self.bind(call)?.invoke()
    }

    /// Bind every call before any component is invoked.
    pub fn bind_plan(
        &self,
        plan: &ShellComponentPlan,
    ) -> Result<ShellProcedurePlanBinding, ShellProcedureError> {
        let bindings = plan
            .calls()
            .iter()
            .map(|call| self.bind(call))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(ShellProcedurePlanBinding {
            origin: plan.origin(),
            bindings,
        })
    }

    /// Bind the complete plan, then invoke it in order without rollback.
    pub fn invoke_plan(
        &self,
        plan: &ShellComponentPlan,
    ) -> Result<ShellProcedurePlanResult, ShellProcedureError> {
        self.bind_plan(plan)?.invoke()
    }

    fn invoke_plan_with_monitoring(
        &self,
        plan: &ShellComponentPlan,
        context: &TaskExecutionContext<'_>,
        stage: &str,
    ) -> Result<ShellProcedurePlanResult, ShellProcedureError> {
        context.push_stage_trace_at(
            TaskMonitoringLevel::Detailed,
            stage,
            format!("shell.plan.bind.begin calls={}", plan.calls().len()),
        );

        let mut bindings = Vec::with_capacity(plan.calls().len());
        for (index, call) in plan.calls().iter().enumerate() {
            let execution_shape = Self::call_execution_shape(call);
            let config_fingerprint = Self::call_config_fingerprint(call);
            context.push_stage_trace_at(
                TaskMonitoringLevel::Detailed,
                stage,
                format!(
                    "shell.component.bind.begin index={} component={} mode={:?} {} {}",
                    index,
                    call.component.as_str(),
                    call.mode,
                    execution_shape,
                    config_fingerprint
                ),
            );
            let bind_started = Instant::now();
            let binding = self.bind(call)?;
            context.push_stage_trace_at(
                TaskMonitoringLevel::Detailed,
                stage,
                format!(
                    "shell.component.bind.end index={} component={} mode={:?} bind_duration_ms={} {} {}",
                    index,
                    call.component.as_str(),
                    call.mode,
                    bind_started.elapsed().as_millis(),
                    execution_shape,
                    config_fingerprint
                ),
            );
            bindings.push((binding, execution_shape, config_fingerprint));
        }

        context.push_stage_trace_at(
            TaskMonitoringLevel::Detailed,
            stage,
            format!("shell.plan.bind.end calls={}", bindings.len()),
        );

        let mut invocations = Vec::with_capacity(bindings.len());
        for (index, (binding, execution_shape, config_fingerprint)) in
            bindings.into_iter().enumerate()
        {
            let component = binding.component();
            let mode = binding.mode();
            context.push_stage_trace_at(
                TaskMonitoringLevel::Detailed,
                stage,
                format!(
                    "shell.component.invoke.begin index={} component={} mode={:?} {} {}",
                    index,
                    component.as_str(),
                    mode,
                    execution_shape,
                    config_fingerprint
                ),
            );
            let invoke_started = Instant::now();
            let result = binding.invoke()?;
            let result_detail = result.monitoring_detail();
            context.push_stage_trace_at(
                TaskMonitoringLevel::Detailed,
                stage,
                format!(
                    "shell.component.invoke.end index={} component={} mode={:?} invoke_duration_ms={} result_kind={} {} {}{}",
                    index,
                    component.as_str(),
                    mode,
                    invoke_started.elapsed().as_millis(),
                    Self::monitoring_result_kind(mode),
                    execution_shape,
                    config_fingerprint,
                    result_detail
                        .as_deref()
                        .map(|detail| format!(" {}", detail))
                        .unwrap_or_default()
                ),
            );
            invocations.push(ShellProcedureInvocation {
                component,
                mode,
                result,
            });
        }

        Ok(ShellProcedurePlanResult {
            origin: plan.origin(),
            invocations,
        })
    }

    fn shell_plan_stage<'a>(&self, context: &'a TaskExecutionContext<'_>) -> &'a str {
        context
            .spec()
            .workflow()
            .frames()
            .first()
            .map(|frame| frame.pipeline())
            .unwrap_or("shell.procedure")
    }

    fn graph_intent_stage<'a>(&self, context: &'a TaskExecutionContext<'_>) -> &'a str {
        context
            .spec()
            .workflow()
            .frames()
            .iter()
            .find(|frame| frame.image_spec().kind() == TaskFrameKind::GraphAlgorithm)
            .map(|frame| frame.pipeline())
            .or_else(|| {
                context
                    .spec()
                    .workflow()
                    .frames()
                    .first()
                    .map(|frame| frame.pipeline())
            })
            .unwrap_or("graphframe.compute")
    }
}

impl TaskEvaluator<ShellComponentPlan> for ShellProcedureEvaluator {
    type Output = ShellProcedurePlanResult;
    type Error = ShellProcedureError;

    fn error_classification(&self, error: &Self::Error) -> &'static str {
        Self::shell_error_classification(error)
    }

    fn evaluate(
        &self,
        program: &ShellComponentPlan,
        context: &TaskExecutionContext<'_>,
    ) -> Result<Self::Output, Self::Error> {
        if !context.is_running() {
            return Err(ShellProcedureError::Canceled);
        }

        let stage = self.shell_plan_stage(context);
        context.push_stage_trace_at(
            TaskMonitoringLevel::Basic,
            stage,
            "shell.procedure.evaluate.begin",
        );
        let result = if context.spec().monitoring_level() >= TaskMonitoringLevel::Detailed {
            self.invoke_plan_with_monitoring(program, context, stage)?
        } else {
            self.invoke_plan(program)?
        };
        if !context.is_running() {
            context.push_stage_trace_at(
                TaskMonitoringLevel::Basic,
                stage,
                "shell.procedure.evaluate.end",
            );
            return Err(ShellProcedureError::Canceled);
        }

        context.push_stage_trace_at(
            TaskMonitoringLevel::Basic,
            stage,
            "shell.procedure.evaluate.end",
        );
        Ok(result)
    }
}

impl TaskEvaluator<GraphExecutionIntent> for ShellProcedureEvaluator {
    type Output = ShellProcedurePlanResult;
    type Error = ShellProcedureError;

    fn error_classification(&self, error: &Self::Error) -> &'static str {
        Self::shell_error_classification(error)
    }

    fn evaluate(
        &self,
        intent: &GraphExecutionIntent,
        context: &TaskExecutionContext<'_>,
    ) -> Result<Self::Output, Self::Error> {
        if !context.is_running() {
            return Err(ShellProcedureError::Canceled);
        }

        let evaluator_store: Arc<dyn GraphStoreRead> = self.graph.store().clone();
        if !Arc::ptr_eq(&evaluator_store, intent.store()) {
            return Err(ShellProcedureError::ObjectiveStoreMismatch);
        }

        let view_spec = intent.view_spec();
        if !view_spec.relationship_types().is_empty()
            || !view_spec.relationship_property_selectors().is_empty()
            || view_spec.orientation() != Orientation::Natural
        {
            return Err(ShellProcedureError::SelectedGraphViewUnsupported);
        }

        let stage = self.graph_intent_stage(context);
        context.push_stage_trace_at(
            TaskMonitoringLevel::Basic,
            stage,
            "shell.procedure.evaluate.begin",
        );
        let result = if context.spec().monitoring_level() >= TaskMonitoringLevel::Detailed {
            self.invoke_plan_with_monitoring(intent.program(), context, stage)?
        } else {
            self.invoke_plan(intent.program())?
        };
        if !context.is_running() {
            context.push_stage_trace_at(
                TaskMonitoringLevel::Basic,
                stage,
                "shell.procedure.evaluate.end",
            );
            return Err(ShellProcedureError::Canceled);
        }

        context.push_stage_trace_at(
            TaskMonitoringLevel::Basic,
            stage,
            "shell.procedure.evaluate.end",
        );
        Ok(result)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ShellProcedureError {
    #[error("Shell procedure evaluation was canceled")]
    Canceled,

    #[error("GraphExecutionIntent targets a different GraphStore")]
    ObjectiveStoreMismatch,

    #[error("selected GraphFrame views require a GraphStore view adapter")]
    SelectedGraphViewUnsupported,

    #[error("unknown Shell Component `{0}`")]
    UnknownComponent(ShellComponentId),

    #[error("Shell Component `{0}` has no local Procedure binding")]
    UnboundComponent(ShellComponentId),

    #[error("Shell Component `{component}` does not support mode `{mode:?}`")]
    UnsupportedMode {
        component: ShellComponentId,
        mode: ShellComponentMode,
    },

    #[error("Shell Component input `{0}` is required")]
    MissingInput(&'static str),

    #[error("Shell Component input `{input}` must be {expected}")]
    InvalidInput {
        input: &'static str,
        expected: &'static str,
    },

    #[error(transparent)]
    Algorithm(#[from] AlgorithmError),
}

impl ShellProcedureError {
    fn monitoring_classification(&self) -> &'static str {
        match self {
            Self::Canceled => "cancellation",
            Self::ObjectiveStoreMismatch | Self::SelectedGraphViewUnsupported => "objective",
            Self::UnknownComponent(_) | Self::UnboundComponent(_) => "binding",
            Self::UnsupportedMode { .. } | Self::MissingInput(_) | Self::InvalidInput { .. } => {
                "configuration"
            }
            Self::Algorithm(_) => "execution",
        }
    }
}

impl GraphFacade {
    pub fn bind_shell_component(
        &self,
        call: &ShellComponentCall,
    ) -> Result<ShellProcedureBinding, ShellProcedureError> {
        algorithms::bind_algorithm(self, call)
    }

    pub fn invoke_shell_component(
        &self,
        call: &ShellComponentCall,
    ) -> Result<ShellProcedureResult, ShellProcedureError> {
        self.bind_shell_component(call)?.invoke()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::procedures::pipelines::PipelineModelStore;
    use crate::procedures::pipelines::RequestScopedDependencies;
    use crate::projection::eval::pipeline::PipelineCatalog;
    use crate::shell::builtin_component;
    use crate::shell::GdsShell;
    use crate::types::catalog::InMemoryGraphCatalog;
    use crate::types::prelude::DefaultGraphStore;
    use crate::types::random::RandomGraphConfig;
    use crate::types::random::RandomRelationshipConfig;
    use std::sync::Arc;

    fn graph() -> GraphFacade {
        let config = RandomGraphConfig {
            seed: Some(7),
            node_count: 8,
            relationships: vec![RandomRelationshipConfig::new("REL", 1.0)],
            ..RandomGraphConfig::default()
        };
        GraphFacade::new(Arc::new(DefaultGraphStore::random(&config).unwrap()))
    }

    fn runtime() -> ShellProcedureEvaluator {
        let graph_catalog = Arc::new(InMemoryGraphCatalog::new());
        let dependencies = RequestScopedDependencies::with_runtime_dependencies(
            crate::types::user::User::from("shell-test"),
            graph_catalog,
            Arc::new(PipelineModelStore::new()),
        );
        let pipelines =
            LocalPipelinesProcedureFacade::new(dependencies, Arc::new(PipelineCatalog::new()));
        ShellProcedureEvaluator::new(graph(), pipelines)
    }

    #[test]
    fn binds_and_invokes_bfs_estimate_as_a_typed_procedure() {
        let call = builtin_component("bfs")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("source", 0_u64)
            .with_input("trackPaths", true);

        let binding = graph().bind_shell_component(&call).unwrap();
        assert_eq!(binding.component(), call.component);
        assert_eq!(binding.mode(), ShellComponentMode::Estimate);
        assert!(matches!(
            binding.invoke().unwrap(),
            ShellProcedureResult::BfsEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_dijkstra_estimate_as_a_typed_procedure() {
        let call = builtin_component("gds.algorithms.pathfinding.dijkstra")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("sourceNode", 0_u64)
            .with_input("trackRelationships", true);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::DijkstraEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn rejects_modes_not_supported_by_the_component() {
        let call = builtin_component("bfs")
            .unwrap()
            .call(ShellComponentMode::Invoke)
            .with_input("source", 0_u64);

        assert!(matches!(
            graph().bind_shell_component(&call),
            Err(ShellProcedureError::UnsupportedMode { .. })
        ));
    }

    #[test]
    fn binds_and_invokes_kcore_estimate_as_a_typed_procedure() {
        let call = builtin_component("kcore")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("concurrency", 2_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::KCoreEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_kmeans_estimate_as_a_typed_procedure() {
        let call = builtin_component("kmeans")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("nodeProperty", "embedding")
            .with_input("k", 3_u64)
            .with_input("samplerType", "KMEANSPP")
            .with_input("seedCentroids", serde_json::json!([[0.0, 1.0], [1.0, 0.0]]));

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::KMeansEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_label_propagation_estimate_as_a_typed_procedure() {
        let call = builtin_component("label_propagation")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("maxIterations", 20_u64)
            .with_input("nodeWeightProperty", "weight")
            .with_input("seedProperty", "seed")
            .with_input("concurrency", 2_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::LabelPropagationEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_leiden_estimate_as_a_typed_procedure() {
        let call = builtin_component("leiden")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("gamma", 1.5_f64)
            .with_input("theta", 0.02_f64)
            .with_input("maxIterations", 20_u64)
            .with_input("includeIntermediateCommunities", true)
            .with_input("seedCommunities", vec![0_u64; 8]);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::LeidenEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_louvain_estimate_as_a_typed_procedure() {
        let call = builtin_component("louvain")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("maxIterations", 20_u64)
            .with_input("maxLevels", 5_u64)
            .with_input("includeIntermediateCommunities", true)
            .with_input("seedProperty", "seed");

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::LouvainEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_modularity_estimate_as_a_typed_procedure() {
        let call = builtin_component("modularity")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("communityProperty", "community")
            .with_input("concurrency", 2_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::ModularityEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_scc_estimate_as_a_typed_procedure() {
        let call = builtin_component("scc")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("concurrency", 2_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::SccEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_triangle_estimate_as_a_typed_procedure() {
        let call = builtin_component("triangle")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("concurrency", 2_u64)
            .with_input("maxDegree", 100_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::TriangleEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_wcc_estimate_as_a_typed_procedure() {
        let call = builtin_component("wcc")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("concurrency", 2_u64)
            .with_input("minBatchSize", 10_u64)
            .with_input("threshold", 0.5_f64)
            .with_input("seedProperty", "seed");

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::WccEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_knn_estimate_as_a_typed_procedure() {
        let call = builtin_component("knn")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input(
                "nodeProperties",
                serde_json::json!(["embedding", {"name": "score", "metric": "PEARSON"}]),
            )
            .with_input("similarityMetric", "COSINE")
            .with_input("topK", 5_u64)
            .with_input("sampledK", 3_u64)
            .with_input("initialSampler", "RANDOMWALK");

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::KnnEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_filtered_knn_estimate_as_a_typed_procedure() {
        let call = builtin_component("filtered_knn")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("nodeProperties", serde_json::json!(["embedding"]))
            .with_input("sourceNodeLabels", "Source")
            .with_input("targetNodeLabels", vec!["Target"])
            .with_input("topK", 5_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::FilteredKnnEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_node_similarity_estimate_as_a_typed_procedure() {
        let call = builtin_component("node_similarity")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("similarityMetric", "COSINE")
            .with_input("similarityCutoff", 0.2_f64)
            .with_input("topK", 5_u64)
            .with_input("topN", 20_u64)
            .with_input("weightProperty", "weight");

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::NodeSimilarityEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_filtered_node_similarity_estimate_as_a_typed_procedure() {
        let call = builtin_component("filtered_node_similarity")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("sourceNodeLabels", vec!["Source"])
            .with_input("targetNodeLabels", "Target")
            .with_input("topK", 5_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::FilteredNodeSimilarityEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn rejects_empty_knn_node_properties() {
        let call = builtin_component("knn")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("nodeProperties", serde_json::json!([]));

        assert!(matches!(
            graph().bind_shell_component(&call),
            Err(ShellProcedureError::InvalidInput {
                input: "nodeProperties",
                ..
            })
        ));
    }

    #[test]
    fn rejects_malformed_knn_node_properties() {
        let call = builtin_component("filtered_knn")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("nodeProperties", serde_json::json!([{"metric": "COSINE"}]));

        assert!(matches!(
            graph().bind_shell_component(&call),
            Err(ShellProcedureError::InvalidInput {
                input: "nodeProperties",
                ..
            })
        ));
    }

    #[test]
    fn rejects_unknown_knn_metrics() {
        let call = builtin_component("knn")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("nodeProperties", serde_json::json!(["embedding"]))
            .with_input("similarityMetric", "MANHATTAN");

        assert!(matches!(
            graph().bind_shell_component(&call),
            Err(ShellProcedureError::InvalidInput {
                input: "similarityMetric",
                ..
            })
        ));
    }

    #[test]
    fn rejects_unknown_node_similarity_metrics() {
        let call = builtin_component("node_similarity")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("similarityMetric", "PEARSON");

        assert!(matches!(
            graph().bind_shell_component(&call),
            Err(ShellProcedureError::InvalidInput {
                input: "similarityMetric",
                ..
            })
        ));
    }

    #[test]
    fn binds_and_invokes_fast_rp_stats_as_a_typed_procedure() {
        let call = builtin_component("fast_rp")
            .unwrap()
            .call(ShellComponentMode::Stats)
            .with_input("embeddingDimension", 8_u64)
            .with_input("propertyDimension", 0_u64)
            .with_input("iterationWeights", vec![0.0_f64, 1.0_f64])
            .with_input("normalizationStrength", 0.5_f64)
            .with_input("nodeSelfInfluence", 0.1_f64)
            .with_input("randomSeed", 7_u64)
            .with_input("concurrency", 2_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::FastRPStats(stats) if stats.node_count == 8
        ));
    }

    #[test]
    fn binds_and_invokes_node2vec_stats_as_a_typed_procedure() {
        let call = builtin_component("node2vec")
            .unwrap()
            .call(ShellComponentMode::Stats)
            .with_input("walksPerNode", 1_u64)
            .with_input("walkLength", 4_u64)
            .with_input("iterations", 1_u64)
            .with_input("windowSize", 2_u64)
            .with_input("negativeSamplingRate", 1_u64)
            .with_input("embeddingDimension", 4_u64)
            .with_input("embeddingInitializer", "normalized")
            .with_input("randomSeed", 7_u64)
            .with_input("concurrency", 1_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::Node2VecStats(stats) if stats.node_count == 8
        ));
    }

    #[test]
    fn binds_graphsage_stats_as_a_typed_procedure() {
        let call = builtin_component("graphsage")
            .unwrap()
            .call(ShellComponentMode::Stats)
            .with_input("modelName", "shell-model")
            .with_input("modelUser", "shell-user")
            .with_input("batchSize", 16_u64)
            .with_input("concurrency", 1_u64);

        assert!(matches!(
            graph().bind_shell_component(&call).unwrap(),
            ShellProcedureBinding::GraphSage { .. }
        ));
    }

    #[test]
    fn binds_and_invokes_hash_gnn_stats_as_a_typed_procedure() {
        let call = builtin_component("hash_gnn")
            .unwrap()
            .call(ShellComponentMode::Stats)
            .with_input("iterations", 1_u64)
            .with_input("embeddingDensity", 2_u64)
            .with_input("neighborInfluence", 1.0_f64)
            .with_input("heterogeneous", false)
            .with_input("outputDimension", 4_u64)
            .with_input(
                "generateFeatures",
                serde_json::json!({"dimension": 8, "densityLevel": 2}),
            )
            .with_input("randomSeed", 7_u64)
            .with_input("concurrency", 1_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::HashGNNStats(stats) if stats.node_count == 8
        ));
    }

    #[test]
    fn rejects_unadvertised_embedding_modes() {
        for alias in ["fast_rp", "node2vec", "graphsage", "hash_gnn"] {
            let call = builtin_component(alias)
                .unwrap()
                .call(ShellComponentMode::Estimate);
            assert!(matches!(
                graph().bind_shell_component(&call),
                Err(ShellProcedureError::UnsupportedMode { .. })
            ));
        }
    }

    #[test]
    fn binds_and_invokes_k1coloring_estimate_as_a_typed_procedure() {
        let call = builtin_component("k1coloring")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("maxIterations", 20_u64)
            .with_input("concurrency", 2_u64)
            .with_input("batchSize", 64_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::K1ColoringEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_conductance_estimate_as_a_typed_procedure() {
        let call = builtin_component("conductance")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("communityProperty", "community")
            .with_input("relationshipWeightProperty", true)
            .with_input("concurrency", 2_u64)
            .with_input("minBatchSize", 64_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::ConductanceEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_approx_max_kcut_estimate_as_a_typed_procedure() {
        let call = builtin_component("approx_max_kcut")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("k", 2_u64)
            .with_input("iterations", 5_u64)
            .with_input("randomSeed", 17_u64)
            .with_input("minCommunitySizes", vec![0_u64, 0_u64])
            .with_input("vnsMaxNeighborhoodOrder", 1_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::ApproxMaxKCutEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_hits_estimate_as_a_typed_procedure() {
        let call = builtin_component("hits")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("maxIterations", 30_u64)
            .with_input("tolerance", 0.00001_f64)
            .with_input("hubProperty", "hub_score")
            .with_input("authProperty", "authority_score");

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::HitsEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_harmonic_estimate_as_a_typed_procedure() {
        let call = builtin_component("harmonic")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("direction", "both")
            .with_input("concurrency", 2_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::HarmonicEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_degree_centrality_estimate_as_a_typed_procedure() {
        let call = builtin_component("degree_centrality")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("orientation", "undirected")
            .with_input("normalize", true)
            .with_input("weightProperty", "cost");

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::DegreeCentralityEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_closeness_estimate_as_a_typed_procedure() {
        let call = builtin_component("closeness")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("wassermanFaust", true)
            .with_input("direction", "incoming")
            .with_input("concurrency", 2_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::ClosenessEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_celf_estimate_as_a_typed_procedure() {
        let call = builtin_component("celf")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("seedSetSize", 3_u64)
            .with_input("monteCarloSimulations", 100_u64)
            .with_input("propagationProbability", 0.25_f64)
            .with_input("batchSize", 8_u64)
            .with_input("randomSeed", 42_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::CelfEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_bridges_estimate_as_a_typed_procedure() {
        let call = builtin_component("bridges")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("concurrency", 2_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::BridgesEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_betweenness_estimate_as_a_typed_procedure() {
        let call = builtin_component("betweenness")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("direction", "both")
            .with_input("samplingStrategy", "random_degree")
            .with_input("samplingSize", 4_u64)
            .with_input("randomSeed", 42_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::BetweennessEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_articulation_points_estimate_as_a_typed_procedure() {
        let call = builtin_component("articulation_points")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("concurrency", 2_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::ArticulationPointsEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_pagerank_estimate_as_a_typed_procedure() {
        let call = builtin_component("pagerank")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("variant", "article_rank")
            .with_input("sourceNodes", vec![0_u64, 1_u64])
            .with_input("maxIterations", 30_u64)
            .with_input("dampingFactor", 0.9_f64)
            .with_input("tolerance", 0.00001_f64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::PageRankEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_random_walk_estimate_as_a_typed_procedure() {
        let call = builtin_component("random_walk")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("sourceNodes", vec![0_u64, 1_u64])
            .with_input("walksPerNode", 4_u64)
            .with_input("walkLength", 8_u64)
            .with_input("returnFactor", 0.5_f64)
            .with_input("inOutFactor", 2.0_f64)
            .with_input("randomSeed", 42_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::RandomWalkEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_topological_sort_estimate_as_a_typed_procedure() {
        let call = builtin_component("topological_sort")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("computeMaxDistanceFromSource", true)
            .with_input("concurrency", 2_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::TopologicalSortEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_steiner_tree_estimate_as_a_typed_procedure() {
        let call = builtin_component("steiner_tree")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("sourceNode", 0_u64)
            .with_input("targetNodes", vec![1_u64, 2_u64])
            .with_input("delta", 2.0_f64)
            .with_input("applyRerouting", false);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::SteinerTreeEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_spanning_tree_estimate_as_a_typed_procedure() {
        let call = builtin_component("spanning_tree")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("startNode", 0_u64)
            .with_input("computeMinimum", false)
            .with_input("direction", "undirected");

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::SpanningTreeEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_all_shortest_paths_estimate_as_a_typed_procedure() {
        let call = builtin_component("all_shortest_paths")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("weighted", true)
            .with_input("weightProperty", "cost")
            .with_input("maxResults", 10_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::AllShortestPathsEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_yens_estimate_as_a_typed_procedure() {
        let call = builtin_component("yens")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("sourceNode", 0_u64)
            .with_input("targetNode", 1_u64)
            .with_input("k", 2_u64)
            .with_input("trackRelationships", true);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::YensEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_kspanning_tree_estimate_as_a_typed_procedure() {
        let call = builtin_component("kspanningtree")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("sourceNode", 0_u64)
            .with_input("k", 2_u64)
            .with_input("objective", "max");

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::KSpanningTreeEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_dag_longest_path_estimate_as_a_typed_procedure() {
        let call = builtin_component("dag_longest_path")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("concurrency", 2_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::DagLongestPathEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_delta_stepping_estimate_as_a_typed_procedure() {
        let call = builtin_component("delta_stepping")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("source", 0_u64)
            .with_input("delta", 2.5_f64)
            .with_input("storePredecessors", true);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::DeltaSteppingEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_bellman_ford_estimate_as_a_typed_procedure() {
        let call = builtin_component("bellman_ford")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("source", 0_u64)
            .with_input("trackNegativeCycles", true)
            .with_input("trackPaths", true);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::BellmanFordEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn binds_and_invokes_astar_estimate_as_a_typed_procedure() {
        let call = builtin_component("astar")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("source", 0_u64)
            .with_input("target", 4_u64)
            .with_input("heuristic", "euclidean");

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::AStarEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn rejects_unknown_astar_heuristics() {
        let call = builtin_component("astar")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("source", 0_u64)
            .with_input("target", 4_u64)
            .with_input("heuristic", "guess");

        assert!(matches!(
            graph().bind_shell_component(&call),
            Err(ShellProcedureError::InvalidInput {
                input: "heuristic",
                ..
            })
        ));
    }

    #[test]
    fn binds_and_invokes_dfs_estimate_as_a_typed_procedure() {
        let call = builtin_component("dfs")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("source", 0_u64)
            .with_input("maxDepth", 4_u64);

        assert!(matches!(
            graph().invoke_shell_component(&call).unwrap(),
            ShellProcedureResult::DfsEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn runtime_prefers_projection_eval_binding_for_pagerank() {
        let call = builtin_component("pagerank")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("maxIterations", 5_u64)
            .with_input("dampingFactor", 0.85_f64)
            .with_input("tolerance", 0.00001_f64);

        let binding = runtime().bind(&call).unwrap();

        assert!(matches!(
            binding,
            ShellProcedureBinding::ProjectionEval { .. }
        ));
    }

    #[test]
    fn runtime_projection_eval_uses_shell_inputs_for_pagerank() {
        let call = builtin_component("pagerank")
            .unwrap()
            .call(ShellComponentMode::Stats)
            .with_input("maxIterations", 5_u64)
            .with_input("dampingFactor", 0.85_f64)
            .with_input("tolerance", 0.00001_f64);

        let result = runtime().invoke(&call).unwrap();

        assert!(matches!(
            result,
            ShellProcedureResult::PageRankStats(stats) if stats.iterations_ran == 5
        ));
    }

    #[test]
    fn runtime_invokes_algorithm_procedures() {
        let call = builtin_component("bfs")
            .unwrap()
            .call(ShellComponentMode::Estimate)
            .with_input("source", 0_u64);

        assert!(matches!(
            runtime().invoke(&call).unwrap(),
            ShellProcedureResult::BfsEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn runtime_invokes_ordered_shell_plan_with_provenance() {
        let shell = GdsShell::new();
        let origin = shell.address();
        let plan = shell
            .component_plan()
            .bfs(0)
            .track_paths(true)
            .estimate()
            .dijkstra(0)
            .track_relationships(true)
            .estimate();

        let result = runtime().invoke_plan(&plan).unwrap();

        assert_eq!(result.origin(), origin);
        assert_eq!(result.len(), 2);
        assert_eq!(
            result.invocations()[0].component().as_str(),
            "gds.algorithms.pathfinding.bfs"
        );
        assert_eq!(result.invocations()[0].mode(), ShellComponentMode::Estimate);
        assert!(matches!(
            result.invocations()[0].result(),
            ShellProcedureResult::BfsEstimate(memory) if !memory.is_empty()
        ));
        assert_eq!(
            result.invocations()[1].component().as_str(),
            "gds.algorithms.pathfinding.dijkstra"
        );
        assert!(matches!(
            result.invocations()[1].result(),
            ShellProcedureResult::DijkstraEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn task_daemon_invokes_shell_as_a_procedure_evaluator() {
        use crate::task::concurrency::Concurrency;
        use crate::task::concurrency::TerminationFlag;
        use crate::task::daemon::TaskDaemon;
        use crate::task::job::TaskJobState;
        use crate::task::runtime::TaskStage;
        use crate::task::spec::TaskMonitoringLevel;
        use crate::task::spec::TaskSpec;
        use crate::task::spec::TaskWorkflow;

        let plan = GdsShell::new().component_plan().bfs(0).estimate();
        let frame = TaskStage::new(
            "shell".to_string(),
            "pipeline::ProcedureEvaluation".to_string(),
            vec!["shell.procedure.evaluate".to_string()],
            1,
            Concurrency::of(1),
        );
        let spec = TaskSpec::new("shell", TaskWorkflow::new(vec![frame]).unwrap())
            .unwrap()
            .with_monitoring_level(TaskMonitoringLevel::Detailed);
        let daemon = TaskDaemon::new();
        let job = daemon.submit("shell-test", spec, plan);

        let receipt = daemon.run(job, &runtime(), TerminationFlag::running_true());

        assert_eq!(receipt.state(), TaskJobState::Succeeded);
        assert!(receipt
            .trace()
            .iter()
            .any(|entry| entry.contains("task=shell::pipeline::ProcedureEvaluation")));
        assert!(receipt.trace().iter().any(|entry| entry
            .contains("stage=pipeline::ProcedureEvaluation event=shell.procedure.evaluate.begin")));
        assert!(receipt.trace().iter().any(|entry| entry.contains(
            "stage=pipeline::ProcedureEvaluation event=shell.component.invoke.begin index=0 component=gds.algorithms.pathfinding.bfs mode=Estimate shape=source:u64 fingerprint="
        )));
        assert!(receipt.trace().iter().any(|entry| entry.contains(
            "stage=pipeline::ProcedureEvaluation event=shell.component.bind.end index=0 component=gds.algorithms.pathfinding.bfs mode=Estimate bind_duration_ms="
        )));
        assert!(receipt.trace().iter().any(|entry| entry.contains(
            "stage=pipeline::ProcedureEvaluation event=shell.component.invoke.end index=0 component=gds.algorithms.pathfinding.bfs mode=Estimate invoke_duration_ms="
        )));
        assert!(receipt
            .trace()
            .iter()
            .any(|entry| entry.contains("result_kind=estimate shape=source:u64 fingerprint=")));
        let result = receipt.output().expect("Shell result should be present");
        assert_eq!(result.len(), 1);
        assert!(matches!(
            result.invocations()[0].result(),
            ShellProcedureResult::BfsEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn task_daemon_stream_monitoring_reports_result_cardinality() {
        use crate::task::concurrency::Concurrency;
        use crate::task::concurrency::TerminationFlag;
        use crate::task::daemon::TaskDaemon;
        use crate::task::job::TaskJobState;
        use crate::task::runtime::TaskStage;
        use crate::task::spec::TaskMonitoringLevel;
        use crate::task::spec::TaskSpec;
        use crate::task::spec::TaskWorkflow;

        let plan = GdsShell::new().component_plan().bfs(0).stream();
        let frame = TaskStage::new(
            "shell".to_string(),
            "pipeline::ProcedureEvaluation".to_string(),
            vec!["shell.procedure.evaluate".to_string()],
            1,
            Concurrency::of(1),
        );
        let spec = TaskSpec::new("shell", TaskWorkflow::new(vec![frame]).unwrap())
            .unwrap()
            .with_monitoring_level(TaskMonitoringLevel::Detailed);
        let daemon = TaskDaemon::new();
        let job = daemon.submit("shell-test", spec, plan);

        let receipt = daemon.run(job, &runtime(), TerminationFlag::running_true());

        assert_eq!(receipt.state(), TaskJobState::Succeeded);
        assert!(receipt.trace().iter().any(|entry| entry.contains(
            "stage=pipeline::ProcedureEvaluation event=shell.component.invoke.end index=0 component=gds.algorithms.pathfinding.bfs mode=Stream invoke_duration_ms="
        )));
        assert!(receipt
            .trace()
            .iter()
            .any(|entry| entry.contains("result_kind=stream shape=source:u64 fingerprint=")));
        assert!(matches!(
            receipt.output().expect("shell result should exist").invocations()[0].result(),
            ShellProcedureResult::BfsStream(rows) if !rows.is_empty()
        ));
    }

    #[test]
    fn task_daemon_stats_monitoring_reports_headline_summary() {
        use crate::task::concurrency::Concurrency;
        use crate::task::concurrency::TerminationFlag;
        use crate::task::daemon::TaskDaemon;
        use crate::task::job::TaskJobState;
        use crate::task::runtime::TaskStage;
        use crate::task::spec::TaskMonitoringLevel;
        use crate::task::spec::TaskSpec;
        use crate::task::spec::TaskWorkflow;

        let plan = GdsShell::new()
            .component_plan()
            .component("pagerank", ShellComponentMode::Stats)
            .unwrap()
            .with_input("maxIterations", 5_u64)
            .with_input("dampingFactor", 0.85_f64)
            .with_input("tolerance", 0.00001_f64)
            .finish();
        let frame = TaskStage::new(
            "shell".to_string(),
            "pipeline::ProcedureEvaluation".to_string(),
            vec!["shell.procedure.evaluate".to_string()],
            1,
            Concurrency::of(1),
        );
        let spec = TaskSpec::new("shell", TaskWorkflow::new(vec![frame]).unwrap())
            .unwrap()
            .with_monitoring_level(TaskMonitoringLevel::Detailed);
        let daemon = TaskDaemon::new();
        let job = daemon.submit("shell-test", spec, plan);

        let receipt = daemon.run(job, &runtime(), TerminationFlag::running_true());

        assert_eq!(receipt.state(), TaskJobState::Succeeded);
        assert!(receipt.trace().iter().any(|entry| entry.contains(
            "stage=pipeline::ProcedureEvaluation event=shell.component.invoke.end index=0 component=gds.algorithms.centrality.pagerank mode=Stats invoke_duration_ms="
        )));
        assert!(receipt.trace().iter().any(|entry| {
            entry.contains(
            "result_kind=stats shape=dampingFactor:f64|maxIterations:u64|tolerance:f64 fingerprint="
        )
        }));
        assert!(receipt
            .trace()
            .iter()
            .any(|entry| entry.contains("iterations_ran=5 converged=")));
    }

    #[test]
    fn task_daemon_invokes_whole_store_graph_execution_intent() {
        use crate::collections::graphframe::GraphFrame;
        use crate::collections::graphframe::GraphProcedureExpr;
        use crate::task::concurrency::TerminationFlag;
        use crate::task::daemon::TaskDaemon;
        use crate::task::job::TaskJobState;

        let store = Arc::new(
            DefaultGraphStore::random(&RandomGraphConfig {
                seed: Some(11),
                node_count: 8,
                relationships: vec![RandomRelationshipConfig::new("REL", 1.0)],
                ..RandomGraphConfig::default()
            })
            .expect("graph store should build"),
        );
        let graph_catalog = Arc::new(InMemoryGraphCatalog::new());
        let dependencies = RequestScopedDependencies::with_runtime_dependencies(
            crate::types::user::User::from("shell-test"),
            graph_catalog,
            Arc::new(PipelineModelStore::new()),
        );
        let pipelines =
            LocalPipelinesProcedureFacade::new(dependencies, Arc::new(PipelineCatalog::new()));
        let evaluator =
            ShellProcedureEvaluator::new(GraphFacade::new(Arc::clone(&store)), pipelines);
        let job = GraphFrame::from_store(store)
            .expect("graph frame should build")
            .procedure(
                GraphProcedureExpr::new("bfs", ShellComponentMode::Estimate)
                    .with_input("source", 0_u64),
            )
            .compile_job("organon", 1)
            .expect("graph intent job should compile");

        let receipt = TaskDaemon::new().run(job, &evaluator, TerminationFlag::running_true());

        assert_eq!(receipt.state(), TaskJobState::Succeeded);
        assert_eq!(receipt.task_name(), "graphframe::shell::bfs::estimate");
        assert!(receipt
            .trace()
            .iter()
            .any(|entry| entry.contains("task=graphframe::shell::bfs::estimate")));
        assert!(receipt.trace().iter().any(|entry| entry
            .contains("stage=pipeline::GraphFrameCompute event=shell.procedure.evaluate.end")));
        assert!(receipt.trace().iter().any(|entry| entry.contains(
            "stage=pipeline::GraphFrameCompute event=shell.component.invoke.end index=0 component=gds.algorithms.pathfinding.bfs mode=Estimate invoke_duration_ms="
        )));
        assert!(receipt
            .trace()
            .iter()
            .any(|entry| entry.contains("result_kind=estimate shape=source:u64 fingerprint=")));
        assert_eq!(receipt.output().expect("result should exist").len(), 1);
        assert_eq!(
            receipt.spec().objective().identity(),
            "graphframe.view::types=[];properties=[];orientation=NATURAL"
        );
    }

    #[test]
    fn task_daemon_never_falls_back_from_selected_view_to_whole_store() {
        use crate::collections::graphframe::GraphFrame;
        use crate::collections::graphframe::GraphProcedureExpr;
        use crate::projection::RelationshipType;
        use crate::task::concurrency::TerminationFlag;
        use crate::task::daemon::TaskDaemon;
        use crate::task::job::TaskJobState;

        let store = Arc::new(
            DefaultGraphStore::random(&RandomGraphConfig {
                seed: Some(12),
                node_count: 8,
                relationships: vec![RandomRelationshipConfig::new("REL", 1.0)],
                ..RandomGraphConfig::default()
            })
            .expect("graph store should build"),
        );
        let graph_catalog = Arc::new(InMemoryGraphCatalog::new());
        let dependencies = RequestScopedDependencies::with_runtime_dependencies(
            crate::types::user::User::from("shell-test"),
            graph_catalog,
            Arc::new(PipelineModelStore::new()),
        );
        let pipelines =
            LocalPipelinesProcedureFacade::new(dependencies, Arc::new(PipelineCatalog::new()));
        let evaluator =
            ShellProcedureEvaluator::new(GraphFacade::new(Arc::clone(&store)), pipelines);
        let job = GraphFrame::from_store(store)
            .expect("graph frame should build")
            .select_relationship_type(RelationshipType::of("REL"))
            .procedure(
                GraphProcedureExpr::new("bfs", ShellComponentMode::Estimate)
                    .with_input("source", 0_u64),
            )
            .compile_job("organon", 1)
            .expect("selected graph intent job should compile");

        let receipt = TaskDaemon::new().run(job, &evaluator, TerminationFlag::running_true());

        assert_eq!(receipt.state(), TaskJobState::Failed);
        assert!(receipt
            .trace()
            .iter()
            .any(|entry| entry.contains("event=task.eval.error class=objective")));
        assert_eq!(
            receipt.error(),
            Some("selected GraphFrame views require a GraphStore view adapter")
        );
        assert!(receipt
            .spec()
            .objective()
            .identity()
            .contains("types=[REL]"));
    }

    #[test]
    fn runtime_binds_the_complete_shell_plan_before_invocation() {
        let shell = GdsShell::new();
        let plan = shell
            .component_plan()
            .bfs(0)
            .estimate()
            .dijkstra(0)
            .estimate();

        let binding = runtime().bind_plan(&plan).unwrap();

        assert_eq!(binding.origin(), shell.address());
        assert_eq!(binding.len(), 2);
        assert_eq!(
            binding.bindings()[0].component().as_str(),
            "gds.algorithms.pathfinding.bfs"
        );
        assert_eq!(
            binding.bindings()[1].component().as_str(),
            "gds.algorithms.pathfinding.dijkstra"
        );
    }

    #[test]
    fn runtime_rejects_an_invalid_plan_during_complete_binding() {
        let invalid_call = builtin_component("bfs")
            .unwrap()
            .call(ShellComponentMode::Invoke)
            .with_input("source", 0_u64);
        let plan = GdsShell::new()
            .component_plan()
            .bfs(0)
            .estimate()
            .with_call(invalid_call);

        assert!(matches!(
            runtime().bind_plan(&plan),
            Err(ShellProcedureError::UnsupportedMode { .. })
        ));
    }

    #[test]
    fn runtime_invokes_a_generic_registered_component_plan() {
        let plan = GdsShell::new()
            .component_plan()
            .component("pagerank", ShellComponentMode::Estimate)
            .unwrap()
            .with_input("maxIterations", 20_u64)
            .with_input("dampingFactor", 0.85)
            .finish();

        let result = runtime().invoke_plan(&plan).unwrap();

        assert_eq!(result.len(), 1);
        assert_eq!(
            result.invocations()[0].component().as_str(),
            "gds.algorithms.centrality.pagerank"
        );
        assert!(matches!(
            result.invocations()[0].result(),
            ShellProcedureResult::PageRankEstimate(memory) if !memory.is_empty()
        ));
    }

    #[test]
    fn runtime_invokes_pipeline_create_and_exists_procedures() {
        let runtime = runtime();
        let create = builtin_component("create_node_classification_pipeline")
            .unwrap()
            .call(ShellComponentMode::Invoke)
            .with_input("pipelineName", "shell-pipeline");

        assert!(matches!(
            runtime.invoke(&create).unwrap(),
            ShellProcedureResult::NodePipeline(results) if results.len() == 1
        ));

        let exists = builtin_component("pipeline_exists")
            .unwrap()
            .call(ShellComponentMode::Invoke)
            .with_input("pipelineName", "shell-pipeline");
        assert!(matches!(
            runtime.invoke(&exists).unwrap(),
            ShellProcedureResult::PipelineExists(results) if results.len() == 1
        ));
    }

    #[test]
    fn runtime_binds_store_api_components() {
        let call = builtin_component("drop_graph")
            .unwrap()
            .call(ShellComponentMode::Mutate)
            .with_input("graphName", "example");

        let binding = runtime().bind(&call).expect("store api call should bind");
        assert_eq!(binding.component(), call.component);
        assert_eq!(binding.mode(), ShellComponentMode::Mutate);
        assert!(matches!(
            binding.invoke().unwrap(),
            ShellProcedureResult::StoreApi(payload)
                if payload.get("applied").and_then(|value| value.as_bool()) == Some(true)
        ));
    }

    #[test]
    fn runtime_executes_store_catalog_put_list_exists_and_drop_cycle() {
        let runtime = runtime();

        let put = builtin_component("put_graph_store")
            .unwrap()
            .call(ShellComponentMode::Write)
            .with_input("graphName", "example");
        assert!(matches!(
            runtime.invoke(&put).unwrap(),
            ShellProcedureResult::StoreApi(payload)
                if payload.get("applied").and_then(|value| value.as_bool()) == Some(true)
        ));

        let exists = builtin_component("graph_exists")
            .unwrap()
            .call(ShellComponentMode::Invoke)
            .with_input("graphName", "example");
        assert!(matches!(
            runtime.invoke(&exists).unwrap(),
            ShellProcedureResult::StoreApi(payload)
                if payload.get("exists").and_then(|value| value.as_bool()) == Some(true)
        ));

        let list = builtin_component("list_graphs")
            .unwrap()
            .call(ShellComponentMode::Stream)
            .with_input("graphName", "example");
        assert!(matches!(
            runtime.invoke(&list).unwrap(),
            ShellProcedureResult::StoreApi(payload)
                if payload
                    .get("graphs")
                    .and_then(|value| value.as_array())
                    .is_some_and(|graphs| !graphs.is_empty())
        ));

        let drop = builtin_component("drop_graph")
            .unwrap()
            .call(ShellComponentMode::Mutate)
            .with_input("graphName", "example");
        assert!(matches!(
            runtime.invoke(&drop).unwrap(),
            ShellProcedureResult::StoreApi(payload)
                if payload.get("applied").and_then(|value| value.as_bool()) == Some(true)
        ));
    }

    #[test]
    fn runtime_invokes_store_api_stream_components() {
        let plan = GdsShell::new()
            .component_plan()
            .component("stream_relationships", ShellComponentMode::Stream)
            .expect("stream component should build")
            .finish();

        let result = runtime().invoke_plan(&plan).expect("plan should invoke");

        assert_eq!(result.len(), 1);
        assert_eq!(
            result.invocations()[0].component().as_str(),
            "gds.store.relationships.stream"
        );
        assert!(matches!(
            result.invocations()[0].result(),
            ShellProcedureResult::StoreApi(payload)
                if payload.get("relationshipCount").and_then(|value| value.as_u64()).is_some()
        ));
    }
}
