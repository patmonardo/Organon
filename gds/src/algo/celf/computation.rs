//! CELF influence maximization under the Independent Cascade model.

use super::spec::CELFConfig;
use super::SpreadPriorityQueue;
use crate::collections::BitSet;
use crate::task::concurrency::virtual_threads::{Executor, WorkerContext};
use crate::task::concurrency::{Concurrency, TerminatedException, TerminationFlag};
use crate::types::graph::MappedNodeId;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

pub struct CELFComputationRuntime {
    config: CELFConfig,
    node_count: usize,
}

impl CELFComputationRuntime {
    pub fn new(config: CELFConfig, node_count: usize) -> Self {
        Self { config, node_count }
    }

    pub fn compute<F>(&self, get_neighbors: F, termination: &TerminationFlag) -> HashMap<u64, f64>
    where
        F: Fn(usize) -> Vec<usize> + Send + Sync,
    {
        self.compute_with_progress(get_neighbors, termination, || {}, || {})
    }

    pub fn compute_with_progress<F, G, L>(
        &self,
        get_neighbors: F,
        termination: &TerminationFlag,
        on_greedy_node_done: G,
        on_seed_selected: L,
    ) -> HashMap<u64, f64>
    where
        F: Fn(usize) -> Vec<usize> + Send + Sync,
        G: Fn() + Send + Sync,
        L: Fn() + Send + Sync,
    {
        self.compute_mapped(
            get_neighbors,
            termination,
            on_greedy_node_done,
            on_seed_selected,
        )
        .unwrap_or_default()
        .into_iter()
        .map(|(node, spread)| (node.get(), spread))
        .collect()
    }

    pub fn compute_mapped<F, G, L>(
        &self,
        get_neighbors: F,
        termination: &TerminationFlag,
        on_greedy_node_done: G,
        on_seed_selected: L,
    ) -> Result<HashMap<MappedNodeId, f64>, TerminatedException>
    where
        F: Fn(usize) -> Vec<usize> + Send + Sync,
        G: Fn() + Send + Sync,
        L: Fn() + Send + Sync,
    {
        ensure_running(termination)?;
        let seed_count = self.config.seed_set_size.min(self.node_count);
        if seed_count == 0 {
            return Ok(HashMap::new());
        }

        let concurrency = self.config.concurrency.max(1);
        let executor = Executor::new(Concurrency::of(concurrency));
        let simulations = self.config.monte_carlo_simulations.max(1);
        let cascade = Cascade {
            neighbors: &get_neighbors,
            probability: self.config.propagation_probability,
            random_seed: self.config.random_seed,
            termination,
        };
        let node_count = self.node_count;
        let reachability = WorkerContext::new(move || Reachability::new(node_count));
        let spreads = executor.parallel_map(0, node_count, termination, |node| {
            reachability.with(|state| {
                let mut total = 0.0;
                for simulation in 0..simulations {
                    cascade.reach(simulation, [node], state, None)?;
                    total += state.active.cardinality() as f64;
                }
                on_greedy_node_done();
                Ok::<_, TerminatedException>(total / simulations as f64)
            })
        })?;

        let mut queue = SpreadPriorityQueue::new(node_count);
        for (node, spread) in spreads.into_iter().enumerate() {
            ensure_running(termination)?;
            queue.set(node, spread?);
        }

        let first = queue.pop();
        let mut seeds = vec![first];
        let mut result = HashMap::from([(mapped(first), queue.spread(first))]);
        let mut updated_at = vec![0; node_count];
        let batch_size = self.config.batch_size.max(1);
        let lazy_states = WorkerContext::new(move || {
            (Reachability::new(node_count), Reachability::new(node_count))
        });

        for round in 1..seed_count {
            while updated_at[queue.top()] != round {
                let candidates: Vec<_> = (0..queue.size().min(batch_size.saturating_mul(2)))
                    .map(|position| queue.get_ith(position))
                    .filter(|&node| updated_at[node] != round)
                    .take(batch_size)
                    .collect();

                let chunk = simulations.div_ceil(concurrency);
                let task_count = simulations.div_ceil(chunk);
                let partials = executor.parallel_map(0, task_count, termination, |task| {
                    lazy_states.with(|(seed_state, candidate_state)| {
                        let mut gains = vec![0.0; candidates.len()];
                        let start = task * chunk;
                        let end = start.saturating_add(chunk).min(simulations);
                        for simulation in start..end {
                            cascade.reach(simulation, seeds.iter().copied(), seed_state, None)?;
                            for (&candidate, gain) in candidates.iter().zip(&mut gains) {
                                cascade.reach(
                                    simulation,
                                    [candidate],
                                    candidate_state,
                                    Some(&seed_state.active),
                                )?;
                                *gain += candidate_state.active.cardinality() as f64;
                            }
                        }
                        Ok::<_, TerminatedException>(gains)
                    })
                })?;

                let mut gains = vec![0.0; candidates.len()];
                for partial in partials {
                    for (gain, subtotal) in gains.iter_mut().zip(partial?) {
                        *gain += subtotal;
                    }
                }
                for (node, gain) in candidates.into_iter().zip(gains) {
                    queue.set(node, gain / simulations as f64);
                    updated_at[node] = round;
                }
            }

            ensure_running(termination)?;
            let best = queue.pop();
            seeds.push(best);
            result.insert(mapped(best), queue.spread(best));
            on_seed_selected();
        }

        ensure_running(termination)?;
        Ok(result)
    }
}

struct Reachability {
    active: BitSet,
    stack: Vec<usize>,
}

impl Reachability {
    fn new(node_count: usize) -> Self {
        Self {
            active: BitSet::new(node_count),
            stack: Vec::new(),
        }
    }
}

struct Cascade<'a, F> {
    neighbors: &'a F,
    probability: f64,
    random_seed: u64,
    termination: &'a TerminationFlag,
}

impl<F: Fn(usize) -> Vec<usize>> Cascade<'_, F> {
    fn reach(
        &self,
        simulation: usize,
        seeds: impl IntoIterator<Item = usize>,
        state: &mut Reachability,
        excluded: Option<&BitSet>,
    ) -> Result<(), TerminatedException> {
        ensure_running(self.termination)?;
        state.active.clear_all();
        state.stack.clear();
        let is_excluded = |node| excluded.is_some_and(|nodes| nodes.get(node));
        for seed in seeds {
            if !is_excluded(seed) && !state.active.get(seed) {
                state.active.set(seed);
                state.stack.push(seed);
            }
        }

        while let Some(node) = state.stack.pop() {
            ensure_running(self.termination)?;
            if self.probability == 0.0 {
                continue;
            }

            // The outgoing Link order is stable for a graph view. Draw for every
            // Link so visited nodes and seed order cannot change its outcome.
            let mut rng = (self.probability < 1.0).then(|| {
                let mut hasher = DefaultHasher::new();
                (self.random_seed, simulation, node).hash(&mut hasher);
                StdRng::seed_from_u64(hasher.finish())
            });
            for neighbor in (self.neighbors)(node) {
                ensure_running(self.termination)?;
                let live = rng
                    .as_mut()
                    .is_none_or(|rng| rng.gen::<f64>() < self.probability);
                if live && !state.active.get(neighbor) && !is_excluded(neighbor) {
                    state.active.set(neighbor);
                    state.stack.push(neighbor);
                }
            }
        }
        Ok(())
    }
}

fn mapped(index: usize) -> MappedNodeId {
    MappedNodeId::try_from(index).expect("graph node count must fit mapped ID space")
}

fn ensure_running(termination: &TerminationFlag) -> Result<(), TerminatedException> {
    if termination.running() {
        Ok(())
    } else {
        Err(TerminatedException)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn celf_uses_shared_cascades_across_batches_and_workers() {
        let neighbors = |node| match node {
            0 => vec![1, 1, 2],
            1 => vec![2, 3],
            2 => vec![1, 3],
            _ => Vec::new(),
        };
        let run = |concurrency, batch_size| {
            CELFComputationRuntime::new(
                CELFConfig {
                    seed_set_size: 4,
                    monte_carlo_simulations: 19,
                    propagation_probability: 0.4,
                    concurrency,
                    batch_size,
                    ..CELFConfig::default()
                },
                4,
            )
            .compute_mapped(neighbors, &TerminationFlag::running_true(), || {}, || {})
            .unwrap()
        };
        let scores = run(1, 1);
        assert_eq!(scores, run(4, 3));
        assert!(scores.values().all(|&gain| gain >= 0.0));
        assert!((scores.values().sum::<f64>() - 4.0).abs() < 1e-12);
    }

    #[test]
    fn celf_propagates_cancellation_during_seed_selection() {
        let termination = TerminationFlag::running_true();
        let runtime = CELFComputationRuntime::new(CELFConfig::default(), 3);
        let result = runtime.compute_mapped(
            |_| Vec::new(),
            &termination,
            || {},
            || termination.request_termination(),
        );
        assert!(result.is_err());
    }
}
