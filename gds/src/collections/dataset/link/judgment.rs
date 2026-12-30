//! Test candidate records against the constraints bound for this traversal.

use super::component::Link;
use super::object::LinkRecord;
use crate::collections::dataframe::pl::PolarsResult;
use crate::collections::dataset::base_frame::gql_ir::NodePattern;

impl Link {
    /// Apply a node's identity, label and property expressions before pattern
    /// aliasing. Missing property columns reject candidates, as in FQ Node;
    /// other invalid expressions remain schema errors. Explicit null equality
    /// follows FQ's Node.matchesConstraints (distinct from Cypher WHERE's null
    /// predicate semantics). This primitive comparison is not an implementation
    /// of FQ's host-object identity semantics for lists and maps.
    pub fn matching_node(self, pattern: &NodePattern) -> PolarsResult<Self> {
        Ok(Self::new(
            crate::collections::dataset::node::object::NodeObject::matching(
                self.into_lazyframe(),
                pattern,
            )?,
        ))
    }
    pub fn matches_record(&self, record: &LinkRecord) -> PolarsResult<bool> {
        self.matches_constraints(record, true)
    }
    pub(super) fn matches_constraints(
        &self,
        record: &LinkRecord,
        properties: bool,
    ) -> PolarsResult<bool> {
        if self
            .graph()
            .is_some_and(|graph| graph != record.namespace())
            || (!self.types().is_empty()
                && !record
                    .kind()
                    .or(self.link_type())
                    .is_some_and(|kind| self.types().iter().any(|t| t == kind)))
        {
            return Ok(false);
        }
        if !properties {
            return Ok(true);
        }
        record.matches_properties(self.constraints())
    }
}
