//! Construct a successor GraphFrame and return the operation measurements.
use super::configs::{GraphGenerationConfig, NativeProjectionConfig, SamplingConfig};
use super::results::{
    GenerationResult, GraphFilterResult, MemoryEstimateResult, ProjectionResult, SamplingResult,
};
use super::GraphFrame;
use crate::projection::{NodeLabel, RelationshipType};
use crate::types::graph::{IdMap as _, MappedNodeId, OriginalNodeId};
use crate::types::graph_store::{DatabaseId, DefaultGraphStore, GraphName, GraphStore};
use crate::types::random::{RandomGraphConfig, RandomRelationshipConfig, Randomizable};
use rand::{rngs::StdRng, seq::SliceRandom, SeedableRng};
use serde_json::json;
use std::{collections::HashMap, sync::Arc, time::Instant};

impl GraphFrame {
    pub fn generate(
        database_id: &DatabaseId,
        cfg: &GraphGenerationConfig,
    ) -> Result<(Self, GenerationResult), String> {
        let started = std::time::Instant::now();

        let graph_name = cfg
            .graph_name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("generated_graph")
            .to_string();

        let node_count = cfg.node_count.unwrap_or(16);
        if node_count == 0 {
            return Err("generation_config.nodeCount must be > 0".to_string());
        }

        let node_labels = if cfg.node_labels.is_empty() {
            vec!["Node".to_string()]
        } else {
            cfg.node_labels.clone()
        };

        let relationships: Vec<RandomRelationshipConfig> = if cfg.relationships.is_empty() {
            vec![RandomRelationshipConfig::new("REL", 0.1)]
        } else {
            cfg.relationships
                .iter()
                .map(|r| RandomRelationshipConfig::new(r.relationship_type.clone(), r.probability))
                .collect()
        };

        let config = RandomGraphConfig {
            graph_name: graph_name.clone(),
            database_name: database_id.to_string(),
            node_count: node_count as usize,
            node_labels,
            relationships,
            directed: cfg.directed.unwrap_or(true),
            inverse_indexed: cfg.inverse_indexed.unwrap_or(true),
            seed: cfg.seed,
        };

        let seed = cfg.seed.unwrap_or(0);
        let mut rng = StdRng::seed_from_u64(seed);
        let store: DefaultGraphStore = DefaultGraphStore::random_with_rng(&config, &mut rng)
            .map_err(|e| format!("Failed to generate graph store: {e}"))?;

        let nodes_generated = store.node_count() as u64;
        let relationships_generated = store.relationship_count() as u64;

        let frame = Self::from_store(Arc::new(store)).map_err(|e| e.to_string())?;
        Ok((
            frame,
            GenerationResult::new(
                graph_name,
                nodes_generated,
                relationships_generated,
                started.elapsed().as_millis() as u64,
            ),
        ))
    }

    pub fn sample(
        &self,
        origin_graph_name: &str,
        cfg: &SamplingConfig,
    ) -> Result<(Self, SamplingResult), String> {
        let origin = self.whole_store()?;

        let origin_nodes = origin.node_count() as u64;
        let origin_relationships = origin.relationship_count() as u64;

        if origin_nodes == 0 {
            return Err("Cannot sample from an empty graph".to_string());
        }

        let mut sample_size: usize = if let Some(n) = cfg.sample_node_count {
            if n == 0 {
                return Err("sampling_config.sampleNodeCount must be > 0".to_string());
            }
            n
        } else if let Some(r) = cfg.sample_ratio {
            if !(0.0 < r && r <= 1.0) {
                return Err("sampling_config.sampleRatio must be in (0.0, 1.0]".to_string());
            }
            (((origin_nodes as f64) * r).ceil() as usize).max(1)
        } else {
            // Default: half the nodes, but at least 1.
            ((origin_nodes as usize) / 2).max(1)
        };

        sample_size = sample_size.min(origin_nodes as usize);

        let sampled_graph_name = cfg
            .sampled_graph_name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("{}_sampled", origin_graph_name));

        // Select nodes (original ids) deterministically.
        let graph = origin.graph();
        let mut original_ids = Vec::with_capacity(graph.node_count());
        for mapped_index in 0..graph.node_count() {
            let mapped_id = MappedNodeId::try_from(mapped_index)
                .map_err(|_| "Graph node count exceeds mapped ID space".to_string())?;
            let original_id = graph
                .to_original_node_id(mapped_id)
                .ok_or_else(|| format!("No original node ID for mapped node {mapped_id}"))?;
            original_ids.push(original_id);
        }

        let seed = cfg.seed.unwrap_or(0);
        let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
        original_ids.shuffle(&mut rng);

        let selected: Vec<OriginalNodeId> = original_ids.into_iter().take(sample_size).collect();
        let induced = origin
            .commit_induced_subgraph_by_original_node_ids(
                GraphName::new(sampled_graph_name.clone()),
                &selected,
            )
            .map_err(|e| format!("Failed to induce sampled subgraph: {e}"))?;

        let sampled_nodes = induced.store.node_count() as u64;
        let sampled_relationships = induced.store.relationship_count() as u64;

        Ok((
            self.successor(induced.store)?,
            SamplingResult::new(
                sampled_graph_name,
                origin_nodes,
                sampled_nodes,
                origin_relationships,
                sampled_relationships,
            ),
        ))
    }

    #[allow(clippy::too_many_arguments)]
    /// Seeded induced subgraph. Filter strings are recorded but no Cypher is evaluated.
    pub fn project_subgraph(
        &self,
        graph_name: &str,
        origin_graph_name: &str,
        node_filter: &str,
        relationship_filter: &str,
        sample_node_count: Option<usize>,
        sample_ratio: Option<f64>,
        seed: Option<u64>,
    ) -> Result<(Self, GraphFilterResult), String> {
        let start = Instant::now();

        let origin_store = self.whole_store()?;

        let n = origin_store.node_count();
        let target = compute_target_node_count(n, sample_node_count, sample_ratio, node_filter);

        let mut candidates: Vec<usize> = (0..n).collect();
        let mut rng = StdRng::seed_from_u64(seed.unwrap_or(0));
        candidates.shuffle(&mut rng);
        candidates.truncate(target);

        // Convert mapped node IDs -> original node IDs.
        let id_map = origin_store.nodes();
        let mut selected_original: Vec<OriginalNodeId> = Vec::with_capacity(candidates.len());
        for mapped_index in candidates {
            let mapped_id = MappedNodeId::try_from(mapped_index)
                .map_err(|_| "Graph node count exceeds mapped ID space".to_string())?;
            let original_id = id_map
                .to_original_node_id(mapped_id)
                .ok_or_else(|| format!("No original node ID for mapped node {mapped_id}"))?;
            selected_original.push(original_id);
        }

        let induced = origin_store
            .commit_induced_subgraph_by_original_node_ids(
                GraphName::new(graph_name.to_string()),
                &selected_original,
            )
            .map_err(|e| format!("Failed to induce subgraph: {e}"))?;

        let node_count = induced.store.node_count() as u64;
        let relationship_count = induced.store.relationship_count() as u64;

        let elapsed = start.elapsed().as_millis() as u64;
        Ok((
            self.successor(induced.store)?,
            GraphFilterResult::new(
                graph_name.to_string(),
                origin_graph_name.to_string(),
                node_filter.to_string(),
                relationship_filter.to_string(),
                node_count,
                relationship_count,
                elapsed,
            ),
        ))
    }
}
fn compute_target_node_count(
    n: usize,
    sample_node_count: Option<usize>,
    sample_ratio: Option<f64>,
    node_filter: &str,
) -> usize {
    if n == 0 {
        return 0;
    }
    if let Some(k) = sample_node_count {
        return k.clamp(0, n);
    }
    if let Some(r) = sample_ratio {
        let r = r.clamp(0.0, 1.0);
        let k = ((n as f64) * r).round() as usize;
        return k.clamp(0, n);
    }
    // If a filter is specified, default to keeping half; otherwise keep all.
    let t = node_filter.trim();
    if t.is_empty() || t == "*" || t.eq_ignore_ascii_case("true") {
        n
    } else {
        (n / 2).max(1)
    }
}

impl GraphFrame {
    pub fn project_native(
        source: Option<&Self>,
        database_id: &DatabaseId,
        cfg: &NativeProjectionConfig,
    ) -> Result<(Self, ProjectionResult), String> {
        let started = std::time::Instant::now();

        let mut store: DefaultGraphStore = match source {
            Some(frame) => frame.whole_store()?.clone(),
            None => {
                if !cfg.fictitious_loading {
                    return Err(
                        "project_native requires projectionConfig.sourceGraphName (or set fictitiousLoading=true)"
                            .to_string(),
                    );
                }

                let config = RandomGraphConfig {
                    graph_name: cfg.graph_name.clone(),
                    database_name: database_id.to_string(),
                    node_count: 64,
                    relationships: vec![RandomRelationshipConfig::new("REL", 0.1)],
                    ..Default::default()
                };
                let mut rng = StdRng::seed_from_u64(0);
                DefaultGraphStore::random_with_rng(&config, &mut rng)
                    .map_err(|e| format!("Failed to generate fictitious graph store: {e}"))?
            }
        };

        // Minimal “projection vocabulary” (pass-1):
        // - nodeLabels filter: validate labels exist (no physical node filtering yet)
        // Java parity: "*" means PROJECT_ALL.
        let node_has_wildcard = cfg.node_labels.iter().any(|s| s.trim() == "*");
        if !cfg.node_labels.is_empty() && !node_has_wildcard {
            for l in cfg.node_labels.iter() {
                let t = l.trim();
                if t.is_empty() {
                    continue;
                }
                let label = NodeLabel::of(t);
                if !store.has_node_label(&label) {
                    return Err(format!(
                        "Unknown node label '{t}' in projectionConfig.nodeLabels"
                    ));
                }
            }
        }

        // Minimal “projection vocabulary” (pass-1):
        // - relationshipTypes filter: remove relationship types not included.
        // Java parity: "*" means PROJECT_ALL.
        let has_wildcard = cfg.relationship_types.iter().any(|s| s.trim() == "*");
        if !cfg.relationship_types.is_empty() && !has_wildcard {
            let keep: std::collections::HashSet<RelationshipType> = cfg
                .relationship_types
                .iter()
                .filter_map(|s| {
                    let t = s.trim();
                    if t.is_empty() {
                        None
                    } else {
                        Some(RelationshipType::of(t))
                    }
                })
                .collect();

            let all_types = store.relationship_types();
            for t in all_types.into_iter() {
                if !keep.contains(&t) {
                    store.delete_relationships(&t).map_err(|e| {
                        format!("Failed to filter relationship type '{}': {e}", t.name())
                    })?;
                }
            }
        }

        // Minimal “projection vocabulary” (pass-1): nodeProperties pruning.
        let node_prop_has_wildcard = cfg.node_properties.iter().any(|s| s.trim() == "*");
        if !cfg.node_properties.is_empty() && !node_prop_has_wildcard {
            let keep: std::collections::HashSet<String> = cfg
                .node_properties
                .iter()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            let keys = store.node_property_keys();
            for k in keys {
                if !keep.contains(&k) {
                    store
                        .remove_node_property(&k)
                        .map_err(|e| format!("Failed to prune node property '{k}': {e}"))?;
                }
            }
        }

        // Minimal “projection vocabulary” (pass-1): relationshipProperties pruning.
        let rel_prop_has_wildcard = cfg.relationship_properties.iter().any(|s| s.trim() == "*");
        if !cfg.relationship_properties.is_empty() && !rel_prop_has_wildcard {
            let mut keep: std::collections::HashSet<String> = cfg
                .relationship_properties
                .iter()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            // Always keep selector properties so pruning doesn't invalidate selection.
            for (_, v) in cfg.relationship_property_selectors.iter() {
                let t = v.trim();
                if !t.is_empty() {
                    keep.insert(t.to_string());
                }
            }
            if let Some(w) = cfg.weight_property.as_deref() {
                let t = w.trim();
                if !t.is_empty() {
                    keep.insert(t.to_string());
                }
            }
            let types = store.relationship_types();
            for t in types {
                let keys = store.relationship_property_keys_for_type(&t);
                for k in keys {
                    if !keep.contains(&k) {
                        store.remove_relationship_property(&t, &k).map_err(|e| {
                            format!(
                                "Failed to prune relationship property '{}' for type '{}': {e}",
                                k,
                                t.name()
                            )
                        })?;
                    }
                }
            }
        }

        let node_count = store.node_count() as u64;
        let relationship_count = store.relationship_count() as u64;

        let frame = Self::from_store(Arc::new(store)).map_err(|e| e.to_string())?;
        Ok((
            frame,
            ProjectionResult::new(
                cfg.graph_name.clone(),
                node_count,
                relationship_count,
                started.elapsed().as_millis() as u64,
            ),
        ))
    }

    /// Estimate random walk memory for the selected view.
    pub fn estimate_common_neighbour_aware_random_walk(
        &self,
        configuration: &serde_json::Value,
    ) -> Result<MemoryEstimateResult, String> {
        let graph = self.graph().map_err(|e| e.to_string())?;
        let n = graph.node_count() as u64;
        let r = graph.relationship_count() as u64;
        // Very simple model: base + per-node + per-relationship.
        let base = 1_000_000u64;
        let per_node = 64u64;
        let per_rel = 48u64;
        let estimate = base + (n * per_node) + (r * per_rel);

        let mut details: HashMap<String, serde_json::Value> = HashMap::new();
        details.insert("nodeCount".to_string(), json!(n));
        details.insert("relationshipCount".to_string(), json!(r));
        details.insert("configuration".to_string(), configuration.clone());

        Ok(MemoryEstimateResult::new(estimate, details))
    }
}
