//! SCC Computation Runtime
//!
//! Implements an iterative, stack-based SCC algorithm (path-based / Tarjan-family)
//! suitable for large graphs without relying on recursion.

use crate::collections::HugeLongArray;
use crate::core::utils::paged::HugeLongArrayStack;
use crate::task::concurrency::TerminationFlag;
use crate::task::progress::ProgressTracker;
use crate::types::graph::Graph;
use crate::types::graph::MappedNodeId;
use crate::types::properties::relationship::RelationshipStream;

#[derive(Clone)]
pub struct SccComputationResult {
    pub components: Vec<u64>,
    pub component_count: usize,
    pub computation_time_ms: u64,
}

pub struct SccComputationRuntime {}

impl Default for SccComputationRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl SccComputationRuntime {
    pub fn new() -> Self {
        Self {}
    }

    pub fn compute(
        &mut self,
        graph: &dyn Graph,
        progress_tracker: &mut dyn ProgressTracker,
        termination_flag: &TerminationFlag,
    ) -> Result<(Vec<u64>, usize), String> {
        ensure_running(termination_flag)?;
        let node_count = graph.node_count();
        if node_count == 0 {
            return Ok((Vec::new(), 0));
        }
        i64::try_from(node_count).map_err(|_| "graph exceeds SCC index capacity")?;

        let mut index = HugeLongArray::new(node_count);
        let mut component = HugeLongArray::new(node_count);
        index.fill(-1);
        component.fill(-1);

        let mut stack: Vec<MappedNodeId> = Vec::new();
        let mut boundaries = HugeLongArrayStack::new(node_count);
        let mut next_index = 0_i64;
        let mut component_count = 0;

        struct Frame<'a> {
            node: MappedNodeId,
            neighbors: RelationshipStream<'a>,
        }

        let mut frames = Vec::<Frame<'_>>::new();
        let enter = |node| Frame {
            node,
            neighbors: graph.stream_relationships(node, 0.0),
        };

        for start in 0..node_count {
            ensure_running(termination_flag)?;
            if index.get(start) != -1 {
                continue;
            }
            let start_node = MappedNodeId::try_from(start)
                .map_err(|_| format!("node index {start} exceeds the mapped ID domain"))?;
            index.set(start, next_index);
            boundaries.push(next_index);
            next_index += 1;
            stack.push(start_node);
            frames.push(enter(start_node));

            while let Some(top) = frames.last_mut() {
                ensure_running(termination_flag)?;

                if let Some(relationship) = top.neighbors.next() {
                    let target = relationship.target_id();
                    let target_index = target
                        .to_usize()
                        .filter(|&index| index < node_count)
                        .ok_or_else(|| format!("mapped target {target} is outside the graph"))?;

                    if index.get(target_index) == -1 {
                        index.set(target_index, next_index);
                        boundaries.push(next_index);
                        next_index += 1;
                        stack.push(target);
                        frames.push(enter(target));
                    } else if component.get(target_index) == -1 {
                        let target_visit = index.get(target_index);
                        while !boundaries.is_empty() && boundaries.peek() > target_visit {
                            boundaries.pop();
                        }
                    }

                    continue;
                }

                let node = top.node;
                let node_index = node.to_usize().expect("validated dense node index");
                if !boundaries.is_empty() && boundaries.peek() == index.get(node_index) {
                    boundaries.pop();

                    loop {
                        ensure_running(termination_flag)?;
                        let member = stack.pop().expect("component boundary on SCC stack");
                        let member_index = member.to_usize().expect("validated dense node index");
                        component.set(member_index, node_index as i64);
                        if member == node {
                            break;
                        }
                    }
                    component_count += 1;
                }

                progress_tracker.log_progress(1);
                frames.pop();
            }
        }

        let mut components = Vec::with_capacity(node_count);
        for i in 0..node_count {
            ensure_running(termination_flag)?;
            let label = u64::try_from(component.get(i))
                .map_err(|_| format!("internal error: node {i} was not assigned to a component"))?;
            components.push(label);
        }

        Ok((components, component_count))
    }
}

fn ensure_running(termination: &TerminationFlag) -> Result<(), String> {
    if termination.running() {
        Ok(())
    } else {
        Err("terminated".to_owned())
    }
}
