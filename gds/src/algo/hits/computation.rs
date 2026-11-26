use crate::task::pregel::{
    ComputeContext, DefaultValue, InitContext, MasterComputeContext, Messages, PregelResult,
    PregelSchema, PregelSchemaBuilder, SyncQueueMessageIterator, Visibility,
};
use crate::types::graph::{Graph, MappedNodeId};
use crate::ValueType;
use std::sync::{Arc, Mutex};

use super::{HitsPregelRuntimeConfig, HitsRunResult};

type HitsComputeFn = Arc<
    dyn Fn(
            &mut ComputeContext<HitsPregelRuntimeConfig, SyncQueueMessageIterator>,
            &mut Messages<SyncQueueMessageIterator>,
        ) + Send
        + Sync,
>;

const HUB_KEY: &str = "hub";
const AUTH_KEY: &str = "authority";

fn hits_schema(hub_property: &str, auth_property: &str) -> PregelSchema {
    PregelSchemaBuilder::new()
        .add_with_default(hub_property, DefaultValue::Double(1.0), Visibility::Public)
        .add_with_default(auth_property, DefaultValue::Double(1.0), Visibility::Public)
        // Keep a canonical node value as well (some infrastructure expects one)
        .add_public("value", ValueType::Double)
        .build()
}

/// Run HITS on a pre-projected graph.
///
/// Pure state runtime for HITS.
///
/// Provides Pregel schema/init/compute/master functions and finalization without owning graph
/// access or execution orchestration.
#[derive(Clone, Debug)]
pub struct HitsComputationRuntime {
    tolerance: f64,
    hub_property: String,
    auth_property: String,
}

impl HitsComputationRuntime {
    pub fn new(tolerance: f64) -> Self {
        Self::with_properties(tolerance, HUB_KEY.to_string(), AUTH_KEY.to_string())
    }

    pub fn with_properties(tolerance: f64, hub_property: String, auth_property: String) -> Self {
        Self {
            tolerance,
            hub_property,
            auth_property,
        }
    }

    pub fn schema(&self) -> PregelSchema {
        hits_schema(&self.hub_property, &self.auth_property)
    }

    pub fn init_fn(&self) -> Arc<dyn Fn(&mut InitContext<HitsPregelRuntimeConfig>) + Send + Sync> {
        let hub_property = self.hub_property.clone();
        let auth_property = self.auth_property.clone();

        Arc::new(move |context: &mut InitContext<HitsPregelRuntimeConfig>| {
            context.set_node_value(&hub_property, 1.0);
            context.set_node_value(&auth_property, 1.0);
            context.set_node_value("value", 0.0);
        })
    }

    pub fn compute_fn(&self) -> HitsComputeFn {
        self.compute_fn_with_reverse_view(None)
    }

    pub(crate) fn compute_fn_with_reverse_view(
        &self,
        reverse_view: Option<Arc<dyn Graph>>,
    ) -> HitsComputeFn {
        let hub_property = self.hub_property.clone();
        let auth_property = self.auth_property.clone();

        Arc::new(
            move |context: &mut ComputeContext<
                HitsPregelRuntimeConfig,
                SyncQueueMessageIterator,
            >,
                  messages: &mut Messages<SyncQueueMessageIterator>| {
                let superstep = context.superstep();

                if superstep == 0 {
                    let degree = match &reverse_view {
                        Some(view) => view.degree(MappedNodeId::new(context.node_id())),
                        None => context.incoming_degree(),
                    };
                    context.set_node_value(&auth_property, degree as f64);
                    return;
                }

                match superstep % 4 {
                    // CALCULATE_AUTHS: sum incoming hub messages.
                    0 => {
                        let mut sum = 0.0f64;
                        for m in messages.by_ref() {
                            sum += m;
                        }
                        context.set_node_value(&auth_property, sum);
                    }
                    // NORMALIZE_AUTHS: master normalized the authority value; send it backwards.
                    1 => {
                        let auth = context.double_node_value(&auth_property);
                        if let Some(view) = &reverse_view {
                            let node = MappedNodeId::new(context.node_id());
                            for cursor in view.stream_relationships(node, 0.0) {
                                context.send_to(cursor.target_id().get(), auth);
                            }
                        } else {
                            context.send_to_incoming_neighbors(auth);
                        }
                    }
                    // CALCULATE_HUBS: sum authority messages.
                    2 => {
                        let mut sum = 0.0f64;
                        for m in messages.by_ref() {
                            sum += m;
                        }
                        context.set_node_value(&hub_property, sum);
                    }
                    // NORMALIZE_HUBS: master normalized the hub value; send it forwards.
                    _ => {
                        let hub = context.double_node_value(&hub_property);
                        context.send_to_neighbors(hub);
                    }
                }
            },
        )
    }

    pub fn master_compute_fn(
        &self,
    ) -> impl Fn(&mut MasterComputeContext<HitsPregelRuntimeConfig>) -> bool + Send + Sync + 'static
    {
        let hub_property = self.hub_property.clone();
        let auth_property = self.auth_property.clone();

        let tolerance = self.tolerance;
        let previous_scores = Mutex::new(Vec::<(f64, f64)>::new());

        move |context: &mut MasterComputeContext<HitsPregelRuntimeConfig>| {
            let superstep = context.superstep();

            match superstep % 4 {
                0 => {
                    normalize_property(context, &auth_property);
                    if superstep == 0 {
                        return false;
                    }

                    // A completed iteration has both a normalized hub and authority score.
                    let mut previous = previous_scores.lock().unwrap();
                    if previous.is_empty() {
                        previous.extend((0..context.node_count()).map(|node| {
                            (
                                context.double_node_value(node, &hub_property),
                                context.double_node_value(node, &auth_property),
                            )
                        }));
                        return false;
                    }

                    let mut max_change = 0.0_f64;
                    for (node, old) in previous.iter_mut().enumerate() {
                        let hub = context.double_node_value(node, &hub_property);
                        let auth = context.double_node_value(node, &auth_property);
                        max_change = max_change
                            .max((hub - old.0).abs())
                            .max((auth - old.1).abs());
                        *old = (hub, auth);
                    }
                    max_change <= tolerance
                }
                2 => {
                    normalize_property(context, &hub_property);
                    false
                }
                _ => false,
            }
        }
    }

    pub fn finalize(&self, result: &PregelResult, node_count: usize) -> HitsRunResult {
        let node_values = Arc::clone(&result.node_values);

        let mut hubs = vec![0.0f64; node_count];
        let mut auths = vec![0.0f64; node_count];

        for node_id in 0..node_count {
            hubs[node_id] = node_values.double_value(&self.hub_property, node_id);
            auths[node_id] = node_values.double_value(&self.auth_property, node_id);
        }

        // Translate pregel supersteps back into algorithm iterations.
        // After the initial seed step, each full HITS iteration consumes four supersteps.
        let ran_iterations = result.ran_iterations.saturating_sub(1) / 4;

        HitsRunResult {
            hub_scores: hubs,
            authority_scores: auths,
            iterations_ran: ran_iterations,
            did_converge: result.did_converge,
        }
    }
}

fn normalize_property(context: &mut MasterComputeContext<HitsPregelRuntimeConfig>, property: &str) {
    let mut sum_sq = 0.0f64;
    let node_count = context.node_count();

    for node_id in 0..node_count {
        let value = context.double_node_value(node_id, property);
        sum_sq += value * value;
    }

    let norm = sum_sq.sqrt();
    let denom = if norm > 0.0 && norm.is_finite() {
        norm
    } else {
        1.0
    };

    for node_id in 0..node_count {
        let normalized = context.double_node_value(node_id, property) / denom;
        context.set_double_node_value(node_id, property, normalized);
    }
}
