use crate::algo::algorithms::statistics::{
    Histogram, StatisticalSummary, StatisticsConfig, StatisticsEngine,
};
use crate::algo::algorithms::{ExecutionMetadata, ResultBuilder, ResultBuilderError};
use crate::collections::backends::vec::VecDouble;
use crate::projection::eval::algorithm::AlgorithmError;
use crate::projection::RelationshipType;
use crate::types::graph::MappedNodeId;
use crate::types::graph_store::GraphStore;
use crate::types::prelude::DefaultGraphStore;
use crate::types::properties::relationship::DefaultDoubleRelationshipPropertyValues;
use crate::types::properties::relationship::RelationshipPropertyValues;
use crate::types::schema::Direction;
use std::sync::Arc;
use std::time::Duration;

/// Path finding algorithm result
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathFindingResult<NodeId = u64> {
    /// Paths found during execution
    pub paths: Vec<PathResult<NodeId>>,
    /// Statistical summary
    pub statistics: Option<StatisticalSummary>,
    /// Histogram of path costs
    pub histogram: Option<Histogram>,
    /// Execution metadata
    pub metadata: ExecutionMetadata,
    /// Post-processing time in milliseconds
    pub post_processing_millis: i64,
}

impl From<PathFindingResult<MappedNodeId>> for PathFindingResult {
    fn from(result: PathFindingResult<MappedNodeId>) -> Self {
        Self {
            paths: result.paths.into_iter().map(PathResult::from).collect(),
            statistics: result.statistics,
            histogram: result.histogram,
            metadata: result.metadata,
            post_processing_millis: result.post_processing_millis,
        }
    }
}

/// Path finding result builder (family-level alias).
///
/// Prefer this name for pathfinding algorithms (e.g., Bellman-Ford, Dijkstra).
pub type PathFindingResultBuilder<NodeId = u64> = PathResultBuilder<NodeId>;

/// Individual path over one node ID domain. The default is the numeric row
/// format used by existing procedure and application callers.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathResult<NodeId = u64> {
    pub source: NodeId,
    pub target: NodeId,
    pub path: Vec<NodeId>,
    pub cost: f64,
}

impl From<PathResult<MappedNodeId>> for PathResult {
    fn from(result: PathResult<MappedNodeId>) -> Self {
        Self {
            source: result.source.get(),
            target: result.target.get(),
            path: result.path.into_iter().map(MappedNodeId::get).collect(),
            cost: result.cost,
        }
    }
}

/// Path finding result builder
///
/// **Translation**: `AbstractPathFindingResultBuilder` (inferred from Java patterns)
///
/// Provides result building for path finding algorithms with histogram computation
/// and path statistics.
pub struct PathResultBuilder<NodeId = u64> {
    paths: Option<Vec<PathResult<NodeId>>>,
    statistics: Option<StatisticalSummary>,
    histogram: Option<Histogram>,
    metadata: Option<ExecutionMetadata>,
    compute_statistics: bool,
    compute_histogram: bool,
    post_processing_millis: i64,
}

impl<NodeId> PathResultBuilder<NodeId> {
    /// Create a new path result builder
    pub fn new() -> Self {
        Self {
            paths: None,
            statistics: None,
            histogram: None,
            metadata: None,
            compute_statistics: true,
            compute_histogram: true,
            post_processing_millis: -1,
        }
    }

    /// Set pre-computed paths
    pub fn with_paths(mut self, paths: Vec<PathResult<NodeId>>) -> Self {
        self.paths = Some(paths);
        self
    }

    /// Enable or disable statistics computation
    pub fn with_statistics(mut self, compute: bool) -> Self {
        self.compute_statistics = compute;
        self
    }

    /// Enable or disable histogram computation
    pub fn with_histogram(mut self, compute: bool) -> Self {
        self.compute_histogram = compute;
        self
    }

    /// Set execution metadata
    pub fn with_metadata(mut self, metadata: ExecutionMetadata) -> Self {
        self.metadata = Some(metadata);
        self
    }
}

impl<NodeId> ResultBuilder<PathFindingResult<NodeId>> for PathResultBuilder<NodeId> {
    fn build(mut self) -> Result<PathFindingResult<NodeId>, ResultBuilderError> {
        use std::time::Instant;

        let post_processing_start = Instant::now();

        // Get paths
        let paths = self
            .paths
            .ok_or_else(|| ResultBuilderError::MissingData("No paths provided".to_string()))?;

        // Compute statistics if requested and not already provided
        let mut statistics = self.statistics;
        let mut histogram = self.histogram;

        if self.compute_statistics && statistics.is_none() {
            // Compute path cost statistics
            let costs: Vec<f64> = paths.iter().map(|p| p.cost).collect();
            let config = StatisticsConfig {
                compute_histogram: self.compute_histogram,
                ..Default::default()
            };

            let (stats, hist) = StatisticsEngine::compute_statistics_from_values(costs, config)?;

            statistics = Some(stats);
            if self.compute_histogram {
                histogram = hist;
            }
        }

        self.post_processing_millis = post_processing_start.elapsed().as_millis() as i64;

        let metadata = self
            .metadata
            .unwrap_or_else(|| ExecutionMetadata::new(Duration::from_secs(0)));

        Ok(PathFindingResult {
            paths,
            statistics,
            histogram,
            metadata,
            post_processing_millis: self.post_processing_millis,
        })
    }

    fn with_statistics(mut self, stats: StatisticalSummary) -> Self {
        self.statistics = Some(stats);
        self
    }

    fn with_histogram(mut self, hist: Option<Histogram>) -> Self {
        self.histogram = hist;
        self
    }

    fn with_metadata(mut self, metadata: ExecutionMetadata) -> Self {
        self.metadata = Some(metadata);
        self
    }
}

impl<NodeId> Default for PathResultBuilder<NodeId> {
    fn default() -> Self {
        Self::new()
    }
}

pub fn build_path_relationship_store<NodeId: Copy + Into<MappedNodeId>>(
    graph_store: &DefaultGraphStore,
    relationship_type: &str,
    paths: &[PathResult<NodeId>],
) -> Result<Arc<DefaultGraphStore>, AlgorithmError> {
    let node_count = graph_store.node_count();
    let mut outgoing: Vec<Vec<MappedNodeId>> = vec![Vec::new(); node_count];
    let mut costs_by_source: Vec<Vec<f64>> = vec![Vec::new(); node_count];

    for path in paths {
        let source_id = path.source.into();
        let target_id = path.target.into();
        let Some(source) = source_id.to_usize() else {
            continue;
        };
        let Some(target) = target_id.to_usize() else {
            continue;
        };
        if source >= node_count || target >= node_count {
            continue;
        }
        outgoing[source].push(target_id);
        costs_by_source[source].push(path.cost);
    }

    let rel_type = RelationshipType::of(relationship_type);

    let mut updated = graph_store
        .with_added_relationship_type_preserve_name(rel_type.clone(), outgoing, Direction::Directed)
        .map_err(|e| AlgorithmError::Execution(format!("Failed to add path relationships: {e}")))?;

    let mut flat_costs: Vec<f64> = Vec::new();
    for costs in costs_by_source {
        flat_costs.extend(costs);
    }

    let pv: Arc<dyn RelationshipPropertyValues> = Arc::new(
        DefaultDoubleRelationshipPropertyValues::<VecDouble>::from_collection(
            VecDouble::from(flat_costs),
            updated.relationship_count_for_type(&rel_type),
        ),
    );

    updated
        .add_relationship_property(rel_type, "totalCost".to_string(), pv)
        .map_err(|e| {
            AlgorithmError::Execution(format!(
                "Failed to add totalCost relationship property: {e}"
            ))
        })?;

    Ok(Arc::new(updated))
}
