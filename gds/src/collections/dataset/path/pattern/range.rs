//! Suspended provider cursors for one variable-length Link.
//! The Link owns claims and match evidence across all levels.
use super::*;
use crate::collections::dataset::link::{data::LinkData, object::LinkRecord};

pub(super) struct Level {
    edges: LinkData,
    pub(super) nodes: NodeData,
}

impl Pattern {
    pub(super) fn range_candidate(
        &mut self,
        depth: usize,
        hop: usize,
        anchor: &NodeRecord,
        reads: &mut Reads<'_>,
    ) -> PolarsResult<Option<LinkRecord>> {
        // Delay the first expansion until after any zero-hop result.
        if self.segments[depth].hops[hop].provider.is_none() {
            let (link, target) = Self::provider_hop(&self.chain, depth);
            let (edges, nodes) = reads.resolver.expand_hop(
                std::slice::from_ref(anchor),
                link,
                target,
                hop,
                reads.args,
            )?;
            self.node_mut((depth + 1) * 2)
                .set_resolved_data(nodes.clone());
            self.segments[depth].hops[hop].provider = Some(Level { edges, nodes });
        }
        let (link, _) = Self::provider_hop(&self.chain, depth);
        let level = self.segments[depth].hops[hop]
            .provider
            .as_mut()
            .expect("expanded level");
        // Each level has a separate index, so its local cursor is always zero.
        while level.edges.find(anchor.id()?, 0, link.direction()) {
            let record = level.edges.current(0).expect("indexed Link");
            if link.accepts_hop(&record, hop, Some(anchor.namespace()))? {
                return Ok(Some(record));
            }
        }
        Ok(None)
    }
}
