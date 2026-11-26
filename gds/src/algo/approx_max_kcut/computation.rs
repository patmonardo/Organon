//! ApproxMaxKCut computation runtime.

use super::spec::{ApproxMaxKCutConfig, ApproxMaxKCutResult};
use crate::task::concurrency::TerminationFlag;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct ApproxMaxKCutComputationRuntime {
    config: ApproxMaxKCutConfig,
}

impl ApproxMaxKCutComputationRuntime {
    pub fn new(config: ApproxMaxKCutConfig) -> Self {
        Self { config }
    }

    pub fn compute<F>(&self, node_count: usize, get_neighbors: F) -> ApproxMaxKCutResult
    where
        F: Fn(usize) -> Vec<(usize, f64)>,
    {
        let adjacency = (0..node_count)
            .map(|node| {
                get_neighbors(node)
                    .into_iter()
                    .filter(|&(dst, _)| dst < node_count)
                    .collect()
            })
            .collect();
        self.compute_adjacency(adjacency, &TerminationFlag::running_true(), || {})
            .expect("invalid input to approximate max k-cut")
    }

    pub(crate) fn compute_adjacency(
        &self,
        mut adjacency: Vec<Vec<(usize, f64)>>,
        termination: &TerminationFlag,
        mut on_iteration_complete: impl FnMut(),
    ) -> Result<ApproxMaxKCutResult, String> {
        check_running(termination)?;
        let node_count = adjacency.len();
        if node_count == 0 {
            return Ok(ApproxMaxKCutResult {
                communities: Vec::new(),
                cut_cost: 0.0,
                k: self.config.k,
                node_count,
                execution_time: Duration::default(),
            });
        }

        let k = usize::from(self.config.k.max(2));
        let iterations = self.config.iterations.max(1);
        let mut reverse = vec![Vec::new(); node_count];
        let mut absolute_weight = 0.0;
        for (src, edges) in adjacency.iter_mut().enumerate() {
            check_running(termination)?;
            // Self-loops contribute zero to every possible cut.
            edges.retain(|&(dst, _)| dst != src);
            for &(dst, weight) in edges.iter() {
                check_running(termination)?;
                if !weight.is_finite() {
                    return Err(format!(
                        "relationship {src}->{dst} weight must be finite, found {weight}"
                    ));
                }
                let incoming = reverse.get_mut(dst).ok_or_else(|| {
                    format!("relationship {src}->{dst} is outside node count {node_count}")
                })?;
                absolute_weight += weight.abs();
                incoming.push((src, weight));
            }
        }
        if !absolute_weight.is_finite() {
            return Err("total absolute relationship weight must be finite".into());
        }

        let mut min_sizes = self.config.min_community_sizes.clone();
        min_sizes.resize(k, 0);
        if min_sizes
            .iter()
            .fold(0usize, |total, &size| total.saturating_add(size))
            > node_count
        {
            min_sizes.fill(0);
        }

        let mut best_communities: Vec<u8> = vec![0; node_count];
        let mut best_cost: f64 = if self.config.minimize {
            f64::INFINITY
        } else {
            f64::NEG_INFINITY
        };

        for iter in 0..iterations {
            check_running(termination)?;
            let mut rng = StdRng::seed_from_u64(self.config.random_seed.wrapping_add(iter as u64));
            let mut communities = random_assignment(node_count, k, &mut rng);
            let mut sizes = compute_sizes(k, &communities);
            enforce_min_sizes(
                &mut communities,
                &mut sizes,
                &min_sizes,
                &mut rng,
                termination,
            )?;

            local_search(
                &adjacency,
                &reverse,
                &min_sizes,
                self.config.minimize,
                &mut communities,
                &mut sizes,
                termination,
            )?;

            let mut cost = cut_cost(&adjacency, &communities, termination)?;
            if self.config.vns_max_neighborhood_order > 0 {
                let improved = variable_neighborhood_search(
                    &adjacency,
                    &reverse,
                    &min_sizes,
                    self.config.minimize,
                    self.config.vns_max_neighborhood_order,
                    &mut rng,
                    CandidateSolution {
                        communities,
                        sizes,
                        cost,
                    },
                    termination,
                )?;
                communities = improved.communities;
                cost = improved.cost;
            }

            if is_better(cost, best_cost, self.config.minimize) {
                best_cost = cost;
                best_communities.clone_from(&communities);
            }
            on_iteration_complete();
        }
        check_running(termination)?;

        Ok(ApproxMaxKCutResult {
            communities: best_communities,
            cut_cost: best_cost,
            k: self.config.k,
            node_count,
            execution_time: Duration::default(),
        })
    }
}

pub(crate) fn check_running(termination: &TerminationFlag) -> Result<(), String> {
    if termination.running() {
        Ok(())
    } else {
        Err("approximate max k-cut terminated".into())
    }
}

struct CandidateSolution {
    communities: Vec<u8>,
    sizes: Vec<usize>,
    cost: f64,
}

fn variable_neighborhood_search(
    adjacency: &[Vec<(usize, f64)>],
    reverse: &[Vec<(usize, f64)>],
    min_sizes: &[usize],
    minimize: bool,
    max_neighborhood_order: usize,
    rng: &mut StdRng,
    mut best: CandidateSolution,
    termination: &TerminationFlag,
) -> Result<CandidateSolution, String> {
    let mut current_order = 0;

    while current_order < max_neighborhood_order {
        check_running(termination)?;
        let mut neighbor_communities = best.communities.clone();
        let mut neighbor_sizes = best.sizes.clone();
        let mut perturb_success = true;

        for order in 0..current_order {
            check_running(termination)?;
            perturb_success = perturb_solution(
                &mut neighbor_communities,
                &mut neighbor_sizes,
                min_sizes,
                rng,
            );
            if !perturb_success {
                if order == 0 {
                    return Ok(best);
                }
                break;
            }
        }

        local_search(
            adjacency,
            reverse,
            min_sizes,
            minimize,
            &mut neighbor_communities,
            &mut neighbor_sizes,
            termination,
        )?;
        let neighbor_cost = cut_cost(adjacency, &neighbor_communities, termination)?;

        if is_better(neighbor_cost, best.cost, minimize) {
            best = CandidateSolution {
                communities: neighbor_communities,
                sizes: neighbor_sizes,
                cost: neighbor_cost,
            };
            current_order = 0;
        } else if !perturb_success {
            break;
        } else {
            current_order += 1;
        }
    }

    Ok(best)
}

fn perturb_solution(
    communities: &mut [u8],
    sizes: &mut [usize],
    min_sizes: &[usize],
    rng: &mut StdRng,
) -> bool {
    const MAX_RETRIES: usize = 100;

    if communities.is_empty() || sizes.len() < 2 {
        return false;
    }

    for _ in 0..MAX_RETRIES {
        let node = rng.gen_range(0..communities.len());
        let current = communities[node] as usize;

        if current >= sizes.len() || sizes[current] <= min_sizes[current] {
            continue;
        }

        let next = (current + rng.gen_range(1..sizes.len())) % sizes.len();
        communities[node] = next as u8;
        sizes[current] -= 1;
        sizes[next] += 1;
        return true;
    }

    false
}

fn is_better(lhs: f64, rhs: f64, minimize: bool) -> bool {
    if minimize {
        lhs < rhs
    } else {
        lhs > rhs
    }
}

fn random_assignment(node_count: usize, k: usize, rng: &mut StdRng) -> Vec<u8> {
    (0..node_count).map(|_| rng.gen_range(0..k) as u8).collect()
}

fn compute_sizes(k: usize, communities: &[u8]) -> Vec<usize> {
    let mut sizes = vec![0; k];
    for &c in communities {
        let idx = c as usize;
        if idx < k {
            sizes[idx] += 1;
        }
    }
    sizes
}

fn enforce_min_sizes(
    communities: &mut [u8],
    sizes: &mut [usize],
    min_sizes: &[usize],
    rng: &mut StdRng,
    termination: &TerminationFlag,
) -> Result<(), String> {
    if sizes.iter().zip(min_sizes).all(|(size, min)| size >= min) {
        return Ok(());
    }

    let k = sizes.len();
    let mut members = vec![Vec::new(); k];
    for (node, &community) in communities.iter().enumerate() {
        check_running(termination)?;
        members[usize::from(community)].push(node);
    }
    for target in 0..k {
        while sizes[target] < min_sizes[target] {
            check_running(termination)?;
            let start = rng.gen_range(0..k);
            let source = (0..k)
                .map(|offset| (start + offset) % k)
                .find(|&candidate| sizes[candidate] > min_sizes[candidate])
                .ok_or_else(|| "could not meet the minimum community sizes".to_string())?;

            let node = members[source].pop().expect("a donor has surplus members");
            communities[node] = target as u8;
            sizes[source] -= 1;
            sizes[target] += 1;
        }
    }
    Ok(())
}

fn local_search(
    adjacency: &[Vec<(usize, f64)>],
    reverse: &[Vec<(usize, f64)>],
    min_sizes: &[usize],
    minimize: bool,
    communities: &mut [u8],
    sizes: &mut [usize],
    termination: &TerminationFlag,
) -> Result<(), String> {
    let node_count = communities.len();
    let k = sizes.len();
    let max_passes = (node_count.max(1)).min(10_000);

    for _pass in 0..max_passes {
        let mut did_change = false;

        for node in 0..node_count {
            check_running(termination)?;
            let from = communities[node] as usize;
            if from >= k {
                continue;
            }

            if sizes[from] <= min_sizes[from] {
                continue;
            }

            let mut best_to = from;
            let mut best_delta = 0.0;

            for to in 0..k {
                if to == from {
                    continue;
                }
                let delta = move_delta(adjacency, reverse, communities, node, from, to);
                let improves = if minimize {
                    delta < best_delta
                } else {
                    delta > best_delta
                };
                if improves {
                    best_delta = delta;
                    best_to = to;
                }
            }

            let should_move = if minimize {
                best_delta < -1e-12
            } else {
                best_delta > 1e-12
            };
            if best_to != from && should_move {
                communities[node] = best_to as u8;
                sizes[from] -= 1;
                sizes[best_to] += 1;
                did_change = true;
            }
        }

        if !did_change {
            break;
        }
    }
    Ok(())
}

fn cut_cost(
    adjacency: &[Vec<(usize, f64)>],
    communities: &[u8],
    termination: &TerminationFlag,
) -> Result<f64, String> {
    let mut cost = 0.0;
    for (src, edges) in adjacency.iter().enumerate() {
        check_running(termination)?;
        let c_src = communities[src];
        for &(dst, w) in edges {
            if dst < communities.len() && c_src != communities[dst] {
                cost += w;
            }
        }
    }
    Ok(cost)
}

fn move_delta(
    adjacency: &[Vec<(usize, f64)>],
    reverse: &[Vec<(usize, f64)>],
    communities: &[u8],
    node: usize,
    from: usize,
    to: usize,
) -> f64 {
    let mut delta = 0.0;
    let from_u8 = from as u8;
    let to_u8 = to as u8;

    for &(dst, w) in &adjacency[node] {
        let c_dst = communities[dst];
        let before = from_u8 != c_dst;
        let after = to_u8 != c_dst;
        if before && !after {
            delta -= w;
        } else if !before && after {
            delta += w;
        }
    }

    for &(src, w) in &reverse[node] {
        let c_src = communities[src];
        let before = c_src != from_u8;
        let after = c_src != to_u8;
        if before && !after {
            delta -= w;
        } else if !before && after {
            delta += w;
        }
    }

    delta
}
