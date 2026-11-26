//! K-Core decomposition computation runtime
//!
//! Java parity references:
//! - `org.neo4j.gds.kcore.KCoreDecomposition`
//! - `org.neo4j.gds.kcore.KCoreDecompositionTask`
//! - `org.neo4j.gds.kcore.RebuildTask`
//! - `org.neo4j.gds.kcore.NodeProvider`

use crate::collections::HugeAtomicLongArray;
use crate::core::utils::paged::{HugeLongArrayQueue, HugeLongArrayStack};
use crate::core::utils::partition::{Partition, PartitionUtils};
use crate::task::concurrency::{install_with_concurrency, Concurrency, TerminationFlag};
use crate::task::progress::{NoopProgressTracker, ProgressTracker};
use rayon::prelude::*;
use std::cmp;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

pub const CHUNK_SIZE: usize = 64;
pub const UNASSIGNED: i32 = -1;
pub const REBUILD_CONSTANT: f64 = 0.02;
const UNASSIGNED_LONG: i64 = UNASSIGNED as i64;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct KCoreComputationResult {
    pub core_values: Vec<i32>,
    pub degeneracy: i32,
}

#[derive(Debug, Clone)]
pub struct KCoreComputationRuntime {
    chunk_size: usize,
    concurrency: usize,
    #[cfg(test)]
    rebuild_count: usize,
}

impl Default for KCoreComputationRuntime {
    fn default() -> Self {
        Self {
            chunk_size: CHUNK_SIZE,
            concurrency: 1,
            #[cfg(test)]
            rebuild_count: 0,
        }
    }
}

impl KCoreComputationRuntime {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.concurrency = concurrency.max(1);
        self
    }

    #[cfg(test)]
    pub fn rebuild_count(&self) -> usize {
        self.rebuild_count
    }

    /// Decomposes a stable, undirected adjacency, counting parallel links separately.
    pub fn compute<F>(&mut self, node_count: usize, neighbors: F) -> KCoreComputationResult
    where
        F: Fn(usize) -> Vec<usize> + Sync,
    {
        let mut progress_tracker = NoopProgressTracker;
        let termination_flag = TerminationFlag::default();
        self.compute_with_controls(
            node_count,
            neighbors,
            &mut progress_tracker,
            &termination_flag,
        )
        .expect("default K-Core computation should not terminate")
    }

    pub fn compute_with_controls<F>(
        &mut self,
        node_count: usize,
        neighbors: F,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<KCoreComputationResult, String>
    where
        F: Fn(usize) -> Vec<usize> + Sync,
    {
        #[cfg(test)]
        {
            self.rebuild_count = 0;
        }

        check_running(termination_flag)?;
        if node_count == 0 {
            return Ok(KCoreComputationResult {
                core_values: Vec::new(),
                degeneracy: 0,
            });
        }

        let concurrency = Concurrency::from_usize(self.concurrency);

        let current_degrees = HugeAtomicLongArray::new(node_count);
        let core = HugeAtomicLongArray::new(node_count);

        let degree_zero = AtomicUsize::new(0);

        install_with_concurrency(concurrency, || {
            (0..node_count).into_par_iter().try_for_each(|v| {
                check_running(termination_flag)?;
                let targets = neighbors(v);
                if let Some(&target) = targets.iter().find(|&&target| target >= node_count) {
                    return Err(format!(
                        "relationship {v}->{target} is outside node count {node_count}"
                    ));
                }
                let degree = i64::try_from(targets.len())
                    .map_err(|_| format!("degree of node {v} exceeds the supported range"))?;
                core.set(v, UNASSIGNED_LONG);
                current_degrees.set(v, degree);

                if degree == 0 {
                    core.set(v, 0);
                    degree_zero.fetch_add(1, Ordering::Relaxed);
                }
                Ok(())
            })
        })?;

        let rebuild_limit = ((REBUILD_CONSTANT * node_count as f64).ceil() as usize).max(1);
        let remaining_nodes = AtomicUsize::new(node_count - degree_zero.load(Ordering::Relaxed));
        progress_tracker.log_progress(degree_zero.load(Ordering::Relaxed));

        let node_index = Arc::new(AtomicUsize::new(0));
        let remaining_nodes_arc = Arc::new(remaining_nodes);
        let current_degrees = Arc::new(current_degrees);
        let core = Arc::new(core);

        let mut scanning_degree: i64 = 1;
        let mut degeneracy: i64 = 0;

        let mut node_provider = Arc::new(NodeProvider::full(node_count));

        let mut tasks: Vec<KCoreTask> = (0..self.concurrency.max(1))
            .map(|_| {
                KCoreTask::new(
                    Arc::clone(&current_degrees),
                    Arc::clone(&core),
                    Arc::clone(&node_index),
                    Arc::clone(&remaining_nodes_arc),
                    self.chunk_size,
                    Arc::clone(&node_provider),
                )
            })
            .collect();

        let mut has_rebuild = false;

        while remaining_nodes_arc.load(Ordering::Relaxed) > 0 {
            check_running(termination_flag)?;

            let remaining_now = remaining_nodes_arc.load(Ordering::Relaxed);
            if !has_rebuild && remaining_now < rebuild_limit {
                node_provider = Arc::new(rebuild(
                    node_count,
                    remaining_now,
                    self.concurrency.max(1),
                    Arc::clone(&core),
                    termination_flag,
                )?);
                for t in tasks.iter_mut() {
                    t.update_node_provider(Arc::clone(&node_provider));
                }
                has_rebuild = true;
                #[cfg(test)]
                {
                    self.rebuild_count += 1;
                }
            }

            node_index.store(0, Ordering::Relaxed);

            for t in tasks.iter_mut() {
                t.set_scanning_degree(scanning_degree);
                t.set_phase(KCorePhase::Scan);
            }

            run_tasks(&mut tasks, concurrency, &neighbors, termination_flag)?;

            let next_scanning_degree = tasks
                .iter()
                .map(|t| t.smallest_active_degree())
                .filter(|v| *v > -1)
                .min()
                .unwrap_or(-1);

            if next_scanning_degree == scanning_degree {
                degeneracy = scanning_degree;

                for t in tasks.iter_mut() {
                    t.set_phase(KCorePhase::Act);
                }

                run_tasks(&mut tasks, concurrency, &neighbors, termination_flag)?;
                progress_tracker.log_progress(tasks.iter().map(KCoreTask::last_act_count).sum());
                scanning_degree += 1;
            } else if next_scanning_degree > -1 {
                scanning_degree = next_scanning_degree;
            } else {
                return Err(
                    "k-core scan found no active nodes while peeling was incomplete".into(),
                );
            }
        }

        let degeneracy = i32::try_from(degeneracy)
            .map_err(|_| "core values exceed the supported i32 range".to_string())?;
        let mut out = Vec::with_capacity(node_count);
        for node in 0..node_count {
            check_running(termination_flag)?;
            out.push(
                i32::try_from(core.get(node))
                    .map_err(|_| "core values exceed the supported i32 range".to_string())?,
            );
        }

        Ok(KCoreComputationResult {
            core_values: out,
            degeneracy,
        })
    }
}

pub(crate) fn check_running(termination: &TerminationFlag) -> Result<(), String> {
    if termination.running() {
        Ok(())
    } else {
        Err("k-core decomposition terminated".into())
    }
}

fn run_tasks<F>(
    tasks: &mut [KCoreTask],
    concurrency: Concurrency,
    neighbors: &F,
    termination: &TerminationFlag,
) -> Result<(), String>
where
    F: Fn(usize) -> Vec<usize> + Sync,
{
    install_with_concurrency(concurrency, || {
        tasks
            .par_iter_mut()
            .try_for_each(|task| task.run(neighbors, termination))
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KCorePhase {
    Scan,
    Act,
}

#[derive(Clone)]
enum NodeProvider {
    Full {
        size: usize,
    },
    Reduced {
        size: usize,
        node_order: Arc<HugeAtomicLongArray>,
    },
}

impl NodeProvider {
    fn full(size: usize) -> Self {
        Self::Full { size }
    }

    fn reduced(size: usize, node_order: Arc<HugeAtomicLongArray>) -> Self {
        Self::Reduced { size, node_order }
    }

    fn size(&self) -> usize {
        match self {
            NodeProvider::Full { size } => *size,
            NodeProvider::Reduced { size, .. } => *size,
        }
    }

    fn node(&self, index: usize) -> usize {
        match self {
            NodeProvider::Full { .. } => index,
            NodeProvider::Reduced { node_order, .. } => node_order.get(index) as usize,
        }
    }
}

struct KCoreTask {
    current_degrees: Arc<HugeAtomicLongArray>,
    core: Arc<HugeAtomicLongArray>,
    examination_stack: HugeLongArrayStack,
    node_index: Arc<AtomicUsize>,
    remaining_nodes: Arc<AtomicUsize>,
    smallest_active_degree: i64,
    scanning_degree: i64,
    phase: KCorePhase,
    node_provider: Arc<NodeProvider>,
    chunk_size: usize,
    last_act_count: usize,
}

impl KCoreTask {
    fn new(
        current_degrees: Arc<HugeAtomicLongArray>,
        core: Arc<HugeAtomicLongArray>,
        node_index: Arc<AtomicUsize>,
        remaining_nodes: Arc<AtomicUsize>,
        chunk_size: usize,
        node_provider: Arc<NodeProvider>,
    ) -> Self {
        let capacity = node_provider.size();
        Self {
            current_degrees,
            core,
            examination_stack: HugeLongArrayStack::new(capacity),
            node_index,
            remaining_nodes,
            smallest_active_degree: -1,
            scanning_degree: 1,
            phase: KCorePhase::Scan,
            node_provider,
            chunk_size,
            last_act_count: 0,
        }
    }

    fn update_node_provider(&mut self, node_provider: Arc<NodeProvider>) {
        self.node_provider = node_provider;
        // keep existing stack allocation
    }

    fn set_scanning_degree(&mut self, scanning_degree: i64) {
        self.scanning_degree = scanning_degree;
    }

    fn set_phase(&mut self, phase: KCorePhase) {
        self.phase = phase;
    }

    fn smallest_active_degree(&self) -> i64 {
        self.smallest_active_degree
    }

    fn last_act_count(&self) -> usize {
        self.last_act_count
    }

    fn run<F>(&mut self, neighbors: &F, termination: &TerminationFlag) -> Result<(), String>
    where
        F: Fn(usize) -> Vec<usize> + Sync,
    {
        match self.phase {
            KCorePhase::Scan => self.scan(termination),
            KCorePhase::Act => self.act(neighbors, termination),
        }
    }

    fn scan(&mut self, termination: &TerminationFlag) -> Result<(), String> {
        let upper_bound = self.node_provider.size();
        self.smallest_active_degree = -1;
        self.last_act_count = 0;
        self.examination_stack.clear();

        loop {
            check_running(termination)?;
            let offset = self
                .node_index
                .fetch_add(self.chunk_size, Ordering::Relaxed);
            if offset >= upper_bound {
                break;
            }

            let current_chunk = cmp::min(offset + self.chunk_size, upper_bound);
            for index_id in offset..current_chunk {
                let node_id = self.node_provider.node(index_id);
                if self.core.get(node_id) != UNASSIGNED_LONG {
                    continue;
                }
                let node_degree = self.current_degrees.get(node_id);

                if node_degree >= self.scanning_degree {
                    if node_degree == self.scanning_degree {
                        self.smallest_active_degree = node_degree;
                        self.examination_stack.push(node_id as i64);
                    } else if self.smallest_active_degree == -1
                        || self.smallest_active_degree > node_degree
                    {
                        self.smallest_active_degree = node_degree;
                    }
                }
            }
        }
        Ok(())
    }

    fn act<F>(&mut self, neighbors: &F, termination: &TerminationFlag) -> Result<(), String>
    where
        F: Fn(usize) -> Vec<usize> + Sync,
    {
        let mut nodes_examined: usize = 0;

        while !self.examination_stack.is_empty() {
            check_running(termination)?;
            let node_id = self.examination_stack.pop() as usize;
            self.core.set(node_id, self.scanning_degree);
            nodes_examined += 1;

            self.relax(node_id, neighbors, termination)?;
        }

        if nodes_examined > 0 {
            self.remaining_nodes
                .fetch_sub(nodes_examined, Ordering::Relaxed);
        }
        self.last_act_count = nodes_examined;
        Ok(())
    }

    fn relax<F>(
        &mut self,
        node_id: usize,
        neighbors: &F,
        termination: &TerminationFlag,
    ) -> Result<(), String>
    where
        F: Fn(usize) -> Vec<usize> + Sync,
    {
        for target in neighbors(node_id) {
            check_running(termination)?;
            if self.core.get(target) != UNASSIGNED_LONG {
                continue;
            }

            let old = self.current_degrees.get_and_add(target, -1);
            if old == self.scanning_degree + 1 {
                self.examination_stack.push(target as i64);
            }
        }
        Ok(())
    }
}

fn rebuild(
    node_count: usize,
    number_of_remaining_nodes: usize,
    concurrency: usize,
    core: Arc<HugeAtomicLongArray>,
    termination: &TerminationFlag,
) -> Result<NodeProvider, String> {
    let node_order = Arc::new(HugeAtomicLongArray::new(number_of_remaining_nodes));
    let atomic_index = Arc::new(AtomicUsize::new(0));

    let mut tasks = PartitionUtils::range_partition(
        concurrency,
        node_count,
        |partition| {
            RebuildTask::new(
                partition,
                Arc::clone(&atomic_index),
                Arc::clone(&core),
                Arc::clone(&node_order),
            )
        },
        None,
    );

    install_with_concurrency(Concurrency::from_usize(concurrency), || {
        tasks
            .par_iter_mut()
            .try_for_each(|task| task.run(termination))
    })?;

    Ok(NodeProvider::reduced(number_of_remaining_nodes, node_order))
}

struct RebuildTask {
    partition: Partition,
    atomic_index: Arc<AtomicUsize>,
    core: Arc<HugeAtomicLongArray>,
    node_order: Arc<HugeAtomicLongArray>,
    local_queue: HugeLongArrayQueue,
}

impl RebuildTask {
    fn new(
        partition: Partition,
        atomic_index: Arc<AtomicUsize>,
        core: Arc<HugeAtomicLongArray>,
        node_order: Arc<HugeAtomicLongArray>,
    ) -> Self {
        let capacity = node_order.size();
        Self {
            partition,
            atomic_index,
            core,
            node_order,
            local_queue: HugeLongArrayQueue::new(capacity),
        }
    }

    fn run(&mut self, termination: &TerminationFlag) -> Result<(), String> {
        let start_node = self.partition.start_node();
        let end_node = start_node + self.partition.node_count();

        for node_id in start_node..end_node {
            check_running(termination)?;
            if self.core.get(node_id) == UNASSIGNED_LONG {
                self.local_queue.add(node_id as i64);
            }
        }

        let local_queue_size = self.local_queue.size();
        let mut current_index = self
            .atomic_index
            .fetch_add(local_queue_size, Ordering::Relaxed);

        while !self.local_queue.is_empty() {
            check_running(termination)?;
            let node_id = self.local_queue.remove();
            self.node_order.set(current_index, node_id);
            current_index += 1;
        }
        Ok(())
    }
}
