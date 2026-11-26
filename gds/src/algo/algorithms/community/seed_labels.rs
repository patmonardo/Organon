use crate::projection::eval::algorithm::AlgorithmError;
use crate::task::concurrency::TerminationFlag;
use crate::types::graph::{Graph, MappedNodeId};
use crate::types::properties::node::NodePropertyValues;
use std::collections::HashSet;

/// Preserve valid explicit labels and give every unseeded node a unique label.
pub(crate) fn initial_seed_labels(
    graph: &dyn Graph,
    seed_values: Option<&dyn NodePropertyValues>,
    termination: &TerminationFlag,
) -> Result<Vec<u64>, AlgorithmError> {
    let node_count = graph.node_count();
    let mut seeds = Vec::with_capacity(node_count);
    let mut max_seed = -1_i64;
    for index in 0..node_count {
        check_running(termination)?;
        let seed = if let Some(values) = seed_values.filter(|pv| pv.has_value(index as u64)) {
            let label = values.long_value(index as u64).map_err(|error| {
                AlgorithmError::Execution(format!(
                    "cannot read seed property for node {index}: {error}"
                ))
            })?;
            if label < 0 {
                return Err(AlgorithmError::Execution(format!(
                    "seed property must be non-negative for node {index}, got {label}"
                )));
            }
            max_seed = max_seed.max(label);
            Some(label as u64)
        } else {
            None
        };
        seeds.push(seed);
    }

    let mut preferred = Vec::with_capacity(node_count);
    for (index, &seed) in seeds.iter().enumerate() {
        check_running(termination)?;
        let node =
            MappedNodeId::try_from(index).expect("graph node count must fit mapped ID space");
        let label = seed.or_else(|| {
            let original = graph.to_original_node_id(node)?.get();
            u64::try_from(original).ok()?;
            original
                .checked_add(max_seed.checked_add(1)?)
                .map(|value| value as u64)
        });
        match label {
            Some(label) => preferred.push(label),
            None => break,
        }
    }
    if preferred.len() == node_count {
        return Ok(preferred);
    }

    // Preserve exact explicit seeds, including i64::MAX. When the original-ID
    // offset is unusable, assign all unseeded nodes unused labels in mapped order.
    let used: HashSet<_> = seeds.iter().copied().flatten().collect();
    let mut fresh = 0_u64;
    seeds
        .into_iter()
        .map(|seed| {
            check_running(termination)?;
            if let Some(label) = seed {
                return Ok(label);
            }
            while used.contains(&fresh) {
                fresh += 1;
            }
            let label = fresh;
            fresh += 1;
            Ok(label)
        })
        .collect()
}

fn check_running(termination: &TerminationFlag) -> Result<(), AlgorithmError> {
    if termination.running() {
        Ok(())
    } else {
        Err(AlgorithmError::Execution(
            "community seed initialization terminated".into(),
        ))
    }
}
