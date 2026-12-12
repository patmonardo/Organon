//! Bounded lookahead between consecutive fixed provider hops.
//! Each window belongs to one parent anchor in the depth-first walk.
use super::*;
use crate::collections::dataset::link::object::LinkRecord;

#[derive(Default)]
pub(super) struct Siblings {
    // A window may end between two Node occurrences for the same Link.
    scanning: Option<LinkRecord>,
    pending: VecDeque<(LinkRecord, NodeRecord)>,
}

impl Pattern {
    fn fill_siblings(&mut self, depth: usize, reads: &mut Reads<'_>) -> PolarsResult<()> {
        let mut batch = self.segments[depth].batch.take().expect("batch planned");
        let position = (depth + 1) * 2;
        let anchor = self.segments[depth].hops[0].anchor.clone();
        let limit = reads.resolver.source_context().max_batch_size();
        let mut anchors = Vec::new();
        while anchors.len() < limit {
            let link = self.link_mut(depth);
            let direction = link.direction();
            if batch.scanning.is_none() {
                let Some(record) =
                    link.find_candidate(anchor.id()?, 0, Some(anchor.namespace()))?
                else {
                    break;
                };
                // Ancestors remain claimed. Siblings must not claim each
                // other's Links before their individual branches are visited.
                let key = link.uniqueness_key(&record);
                if self.scope.is_claimed(&key) {
                    continue;
                }
                batch.scanning = Some(record);
                self.node_mut(position).reset();
            }
            let record = batch.scanning.as_ref().expect("scanning Link");
            if self.find_target(
                position,
                record.next_id(direction),
                record.endpoint_namespace(direction, false),
            )? {
                let node = self
                    .node(position)
                    .value()
                    .expect("accepted target")
                    .clone();
                anchors.push(node.clone());
                batch.pending.push_back((record.clone(), node));
            } else {
                batch.scanning = None;
            }
        }
        if !anchors.is_empty() {
            let (link, target) = Self::provider_hop(&self.chain, depth + 1);
            let (links, nodes) = reads
                .resolver
                .expand_hop(&anchors, link, target, 0, reads.args)?;
            self.link_mut(depth + 1).set_resolved_data(Some(links));
            self.node_mut(position + 2).set_resolved_data(nodes);
        }
        self.segments[depth].batch = Some(batch);
        Ok(())
    }

    pub(super) fn next_sibling(
        &mut self,
        depth: usize,
        reads: &mut Reads<'_>,
    ) -> PolarsResult<bool> {
        self.release_candidate(depth);
        if self.segments[depth]
            .batch
            .as_ref()
            .unwrap()
            .pending
            .is_empty()
        {
            self.fill_siblings(depth, reads)?;
        }
        let segment = &mut self.segments[depth];
        let Some((record, node)) = segment.batch.as_mut().unwrap().pending.pop_front() else {
            segment.hops.pop();
            return Ok(false);
        };
        let anchor = segment.hops[0].anchor.clone();
        let link = self.link_mut(depth);
        let claim = link
            .claim(&record)
            .ok_or_else(|| error("Link scope changed during sibling replay"))?;
        let endpoint = (node.id()?.to_owned(), node.namespace().to_owned());
        link.set_frame(0, record.clone());
        link.push_hop(record, anchor.id()?, Some(anchor.clone()));
        self.segments[depth].hops[0].candidate = Some(HopCandidate { endpoint, claim });
        self.node_mut((depth + 1) * 2).set_value(Some(node));
        Ok(true)
    }
}
