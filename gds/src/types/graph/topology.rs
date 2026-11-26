use std::collections::HashMap;
use std::collections::VecDeque;
use std::error::Error;
use std::fmt;
use std::sync::Arc;

use crate::types::graph::id_map::MappedNodeId;
use crate::types::graph::id_map::RelationshipIndex;
use crate::types::graph::TopologyNeighborCursor;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelationshipTopologyError {
    RelationshipCountOverflow,
    TargetOutOfRange {
        source: MappedNodeId,
        target: MappedNodeId,
        node_count: usize,
    },
    InverseNodeCountMismatch {
        outgoing: usize,
        incoming: usize,
    },
    InverseRelationshipMismatch {
        source: MappedNodeId,
        target: MappedNodeId,
    },
}

impl fmt::Display for RelationshipTopologyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RelationshipCountOverflow => {
                formatter.write_str("relationship count exceeds relationship index space")
            }
            Self::TargetOutOfRange {
                source,
                target,
                node_count,
            } => write!(
                formatter,
                "relationship {source} -> {target} exceeds node count {node_count}"
            ),
            Self::InverseNodeCountMismatch { outgoing, incoming } => write!(
                formatter,
                "inverse node count {incoming} does not match outgoing node count {outgoing}"
            ),
            Self::InverseRelationshipMismatch { source, target } => write!(
                formatter,
                "inverse relationship {source} -> {target} has no matching outgoing relationship"
            ),
        }
    }
}

impl Error for RelationshipTopologyError {}

/// In-memory compressed sparse row adjacency used by the default graph.
#[derive(Debug, Clone)]
pub struct RelationshipTopology {
    outgoing: Vec<MappedNodeId>,
    inverse: Option<InverseTopology>,
    offsets: Vec<usize>,
    relationship_count: usize,
    has_parallel_edges: bool,
}

#[derive(Debug, Clone)]
struct InverseTopology {
    offsets: Vec<usize>,
    neighbors: Vec<MappedNodeId>,
    relationship_indices: Vec<RelationshipIndex>,
}

impl RelationshipTopology {
    /// Creates a new topology from outgoing adjacency lists.
    pub fn try_new(
        outgoing: Vec<Vec<MappedNodeId>>,
        incoming: Option<Vec<Vec<MappedNodeId>>>,
    ) -> Result<Self, RelationshipTopologyError> {
        let node_count = outgoing.len();
        let mut offsets: Vec<usize> = Vec::with_capacity(node_count + 1);
        offsets.push(0);
        let mut relationship_indices =
            HashMap::<(MappedNodeId, MappedNodeId), VecDeque<RelationshipIndex>>::new();

        for (source_index, targets) in outgoing.iter().enumerate() {
            let source = MappedNodeId::try_from(source_index)
                .map_err(|_| RelationshipTopologyError::RelationshipCountOverflow)?;
            let row_start = *offsets.last().expect("offset zero is present");
            let row_end = row_start
                .checked_add(targets.len())
                .ok_or(RelationshipTopologyError::RelationshipCountOverflow)?;
            offsets.push(row_end);

            for (neighbor_offset, &target) in targets.iter().enumerate() {
                if target.to_usize().is_none_or(|index| index >= node_count) {
                    return Err(RelationshipTopologyError::TargetOutOfRange {
                        source,
                        target,
                        node_count,
                    });
                }
                let physical_index = row_start
                    .checked_add(neighbor_offset)
                    .ok_or(RelationshipTopologyError::RelationshipCountOverflow)?;
                let relationship_index = RelationshipIndex::try_from(physical_index)
                    .map_err(|_| RelationshipTopologyError::RelationshipCountOverflow)?;
                if incoming.is_some() {
                    relationship_indices
                        .entry((source, target))
                        .or_default()
                        .push_back(relationship_index);
                }
            }
        }

        let inverse = if let Some(incoming_lists) = incoming {
            if incoming_lists.len() != node_count {
                return Err(RelationshipTopologyError::InverseNodeCountMismatch {
                    outgoing: node_count,
                    incoming: incoming_lists.len(),
                });
            }

            let mut inverse_offsets = Vec::with_capacity(node_count + 1);
            inverse_offsets.push(0);
            let mut neighbors = Vec::new();
            let mut inverse_indices = Vec::new();
            for (target_index, sources) in incoming_lists.into_iter().enumerate() {
                let target = MappedNodeId::try_from(target_index)
                    .map_err(|_| RelationshipTopologyError::RelationshipCountOverflow)?;
                for source in sources {
                    let relationship_index = relationship_indices
                        .get_mut(&(source, target))
                        .and_then(VecDeque::pop_front)
                        .ok_or(RelationshipTopologyError::InverseRelationshipMismatch {
                            source,
                            target,
                        })?;
                    neighbors.push(source);
                    inverse_indices.push(relationship_index);
                }
                inverse_offsets.push(neighbors.len());
            }

            if let Some((&(source, target), _)) = relationship_indices
                .iter()
                .find(|(_, indices)| !indices.is_empty())
            {
                return Err(RelationshipTopologyError::InverseRelationshipMismatch {
                    source,
                    target,
                });
            }
            Some(InverseTopology {
                offsets: inverse_offsets,
                neighbors,
                relationship_indices: inverse_indices,
            })
        } else {
            None
        };

        let relationship_count = *offsets.last().expect("offset zero is present");
        let has_parallel_edges = outgoing.iter().any(|adj| {
            let mut sorted = adj.clone();
            sorted.sort_unstable();
            sorted.windows(2).any(|window| window[0] == window[1])
        });

        Ok(Self {
            outgoing: outgoing.into_iter().flatten().collect(),
            inverse,
            offsets,
            relationship_count,
            has_parallel_edges,
        })
    }

    pub fn new(outgoing: Vec<Vec<MappedNodeId>>, incoming: Option<Vec<Vec<MappedNodeId>>>) -> Self {
        Self::try_new(outgoing, incoming).expect("relationship topology must be valid")
    }

    /// Returns the number of relationships encoded in this topology.
    pub fn relationship_count(&self) -> usize {
        self.relationship_count
    }

    /// Returns true when this topology may contain parallel edges.
    pub fn has_parallel_edges(&self) -> bool {
        self.has_parallel_edges
    }

    /// Returns the outgoing adjacency for the given node, if available.
    pub fn outgoing(&self, node: MappedNodeId) -> Option<&[MappedNodeId]> {
        self.outgoing.get(row(&self.offsets, node)?)
    }

    pub fn relationship_index(
        &self,
        source: MappedNodeId,
        neighbor_offset: usize,
    ) -> Option<RelationshipIndex> {
        let row = row(&self.offsets, source)?;
        let physical_index = row.start.checked_add(neighbor_offset)?;
        (physical_index < row.end)
            .then(|| RelationshipIndex::try_from(physical_index).ok())
            .flatten()
    }

    /// Returns all outgoing adjacency lists.
    pub fn outgoing_lists(&self) -> impl ExactSizeIterator<Item = &[MappedNodeId]> {
        self.offsets
            .windows(2)
            .map(|bounds| &self.outgoing[bounds[0]..bounds[1]])
    }

    /// Returns the incoming adjacency for the given node when an inverse index exists.
    pub fn incoming(&self, node: MappedNodeId) -> Option<&[MappedNodeId]> {
        let inverse = self.inverse.as_ref()?;
        inverse.neighbors.get(row(&inverse.offsets, node)?)
    }

    pub fn incoming_relationship_indices(
        &self,
        node: MappedNodeId,
    ) -> Option<&[RelationshipIndex]> {
        let inverse = self.inverse.as_ref()?;
        inverse
            .relationship_indices
            .get(row(&inverse.offsets, node)?)
    }

    /// Returns true when an inverse index is available.
    pub fn is_inverse_indexed(&self) -> bool {
        self.inverse.is_some()
    }

    /// Returns the total number of nodes tracked by this topology.
    pub fn node_capacity(&self) -> usize {
        self.offsets.len() - 1
    }

    pub fn neighbor_cursor(self: &Arc<Self>) -> TopologyNeighborCursor {
        TopologyNeighborCursor::new(Arc::clone(self))
    }
}

fn row(offsets: &[usize], node: MappedNodeId) -> Option<std::ops::Range<usize>> {
    let index = node.to_usize()?;
    Some(*offsets.get(index)?..*offsets.get(index.checked_add(1)?)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_parallel_edges() {
        let one = MappedNodeId::new(1);
        let topology = RelationshipTopology::new(vec![vec![one, one], vec![]], None);
        assert!(topology.has_parallel_edges());
    }

    #[test]
    fn counts_relationships() {
        let topology = RelationshipTopology::new(
            vec![
                vec![MappedNodeId::new(1), MappedNodeId::new(2)],
                vec![MappedNodeId::new(0)],
                vec![],
            ],
            None,
        );
        assert_eq!(topology.relationship_count(), 3);
    }

    #[test]
    fn rejects_targets_outside_mapped_space() {
        assert!(matches!(
            RelationshipTopology::try_new(
                vec![vec![MappedNodeId::new(1)], vec![MappedNodeId::new(2)]],
                None,
            ),
            Err(RelationshipTopologyError::TargetOutOfRange { .. })
        ));
    }

    #[test]
    fn inverse_rows_preserve_canonical_parallel_relationship_indices() {
        let zero = MappedNodeId::new(0);
        let one = MappedNodeId::new(1);
        let topology = RelationshipTopology::try_new(
            vec![vec![one, one], vec![]],
            Some(vec![vec![], vec![zero, zero]]),
        )
        .unwrap();

        assert_eq!(
            topology.incoming_relationship_indices(one),
            Some([RelationshipIndex::new(0), RelationshipIndex::new(1)].as_slice())
        );
    }
}
