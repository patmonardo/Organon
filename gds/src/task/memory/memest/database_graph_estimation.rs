//! Fixed projection estimate used until a database supplies real dimensions.
//! The previous loader always returned 5,000 nodes, 25,000 relationships and 5 MiB.

use super::GraphMemoryEstimation;
use crate::core::{ConcreteGraphDimensions, GraphDimensions};
use crate::task::concurrency::TerminationFlag;
use crate::task::memory::{MemoryEstimation, MemoryRange, MemoryTree};
use crate::types::graph_store::DatabaseId;

pub trait GraphProjectConfig {
    fn graph_name(&self) -> &str;
    fn username(&self) -> &str;
}

#[derive(Clone)]
#[allow(dead_code)]
pub struct GraphLoaderContext {
    database_id: DatabaseId,
    termination_flag: TerminationFlag,
    transaction_context: TransactionContext,
}

impl GraphLoaderContext {
    pub fn new(
        database_id: DatabaseId,
        termination_flag: TerminationFlag,
        transaction_context: TransactionContext,
    ) -> Self {
        Self {
            database_id,
            termination_flag,
            transaction_context,
        }
    }
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct TransactionContext {
    transaction_id: String,
}

impl TransactionContext {
    pub fn new(transaction_id: String) -> Self {
        Self { transaction_id }
    }
}

pub struct DatabaseGraphEstimationService {
    _context: GraphLoaderContext,
    _username: String,
}

impl DatabaseGraphEstimationService {
    pub fn new(context: GraphLoaderContext, username: String) -> Self {
        Self {
            _context: context,
            _username: username,
        }
    }

    pub fn estimate(&self, _config: Box<dyn GraphProjectConfig>) -> GraphMemoryEstimation {
        GraphMemoryEstimation::new(
            ConcreteGraphDimensions::new(5000, 25000),
            Box::new(DatabaseMemoryEstimation),
        )
    }
}

struct DatabaseMemoryEstimation;

impl MemoryEstimation for DatabaseMemoryEstimation {
    fn description(&self) -> String {
        "Database graph store memory estimate".to_string()
    }

    fn estimate(&self, _dimensions: &dyn GraphDimensions, _concurrency: usize) -> MemoryTree {
        MemoryTree::leaf(self.description(), MemoryRange::of(5 * 1024 * 1024))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug)]
    struct TestProjectConfig {
        graph_name: String,
        username: String,
    }

    impl GraphProjectConfig for TestProjectConfig {
        fn graph_name(&self) -> &str {
            &self.graph_name
        }

        fn username(&self) -> &str {
            &self.username
        }
    }

    #[test]
    fn estimate_returns_deferred_estimation_and_dimensions() {
        let ctx = GraphLoaderContext::new(
            DatabaseId::new("test-db"),
            TerminationFlag::default(),
            TransactionContext::new("tx".to_string()),
        );

        let service = DatabaseGraphEstimationService::new(ctx, "alice".to_string());
        let estimation = service.estimate(Box::new(TestProjectConfig {
            graph_name: "g".to_string(),
            username: "alice".to_string(),
        }));

        assert!(estimation.dimensions().node_count() > 0);
        assert!(estimation.dimensions().rel_count_upper_bound() > 0);

        let tree = estimation
            .estimate_memory_usage_after_loading()
            .estimate(estimation.dimensions(), 4);
        assert!(tree.memory_usage().min() > 0);
    }
}
