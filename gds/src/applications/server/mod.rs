//! One Kernel application session. A host keeps this server for the lifetime of
//! its CLI session or HTTP listener. Both transports can also share a server.
//! Database and role selection belong to a request, never to the Agent directory.

mod daemon;
mod dispatch;
mod graphs;
#[cfg(test)]
mod tests;

pub use daemon::{AppDaemon, GraphDaemon};

use super::collections::loaders::{PerUserDbDatasetCatalogService, TSJSON_DATASET_CATALOG_SERVICE};
use crate::procedures::pipelines::catalog::GmlCatalog;
use crate::task::TaskDaemon;
use graphs::GraphRegistry;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::Arc;

// Only the one-shot native adapter uses process-wide graph and GML stores.
pub(super) static NATIVE_GRAPHS: Lazy<Arc<GraphRegistry>> =
    Lazy::new(|| Arc::new(GraphRegistry::new()));

/// The session owns the job table and the directory of initialized Agents.
/// Each Agent holds its providers across successive requests and Forms.
pub struct ApplicationServer {
    tasks: TaskDaemon,
    agents: Mutex<HashMap<String, Arc<AppDaemon>>>,
    graphs: Arc<GraphRegistry>,
    datasets: Arc<PerUserDbDatasetCatalogService>,
    native_gml: Option<GmlCatalog>,
}

impl Default for ApplicationServer {
    fn default() -> Self {
        Self::new()
    }
}

impl ApplicationServer {
    pub fn new() -> Self {
        Self::with_task_daemon(TaskDaemon::new())
    }

    pub fn with_task_daemon(tasks: TaskDaemon) -> Self {
        Self {
            tasks,
            agents: Mutex::default(),
            graphs: Arc::new(GraphRegistry::new()),
            // Keep open handles to the same disk manifest shared within a process.
            datasets: TSJSON_DATASET_CATALOG_SERVICE.clone(),
            native_gml: None,
        }
    }

    pub(super) fn native(tasks: TaskDaemon) -> Self {
        Self {
            graphs: NATIVE_GRAPHS.clone(),
            native_gml: Some(GmlCatalog::shared()),
            ..Self::with_task_daemon(tasks)
        }
    }

    /// Get or initialize the Agent for a trusted local username. This lookup
    /// establishes resource lifetime only. The host supplies the identity.
    pub fn agent(&self, username: &str) -> Arc<AppDaemon> {
        let mut agents = self.agents.lock();
        agents
            .entry(username.to_owned())
            .or_insert_with_key(|owner| {
                Arc::new(AppDaemon::new(
                    owner.clone(),
                    self.graphs.clone(),
                    self.datasets.clone(),
                    self.native_gml.clone().unwrap_or_default(),
                    self.tasks.clone(),
                ))
            })
            .clone()
    }

    pub fn task_daemon(&self) -> &TaskDaemon {
        &self.tasks
    }
}
