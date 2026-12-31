//! Does this record satisfy the full Link pattern, including properties?
//!
//! The bound Link supplies graph, type and property constraints. During
//! traversal, hops below the minimum defer the property test.

use super::component::Link;
use super::concept::LinkContent;
use super::object::LinkRecord;
use crate::collections::dataframe::pl::{PolarsError, PolarsResult};
use crate::collections::dataset::base_frame::gql_ir::{Direction, NodePattern};
use crate::collections::dataset::base_frame::{RecordGround, RecordJudgment, RecordScope};
use crate::collections::dataset::core::frame::{Concept, Judgment};

impl<'s, 'p> Judgment<'s, 'p> for Link {
    type Subject = &'s LinkRecord;
    type Predicate = &'p Link;
    type Standing = RecordJudgment<'s, (&'s LinkRecord, Direction)>;
    type Error = PolarsError;

    fn judge(
        subject: Self::Subject,
        predicate: Self::Predicate,
    ) -> Result<Self::Standing, Self::Error> {
        Ok(RecordJudgment {
            record: (subject, predicate.direction()),
            scope: RecordScope {
                graph: subject.namespace(),
                row: subject.row(),
            },
            ground: predicate.conceive().match_ground(subject)?,
        })
    }
}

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
        Ok(Self::judge(record, self)?.holds())
    }
}

impl LinkContent<'_> {
    /// Intermediate hops check graph and type before properties apply.
    pub(super) fn mismatch(&self, record: &LinkRecord) -> Option<RecordGround> {
        if self.graph.is_some_and(|graph| graph != record.namespace()) {
            return Some(RecordGround::GraphMismatch);
        }
        if !self.types.is_empty()
            && !record
                .kind()
                .or(self.types.first().map(String::as_str))
                .is_some_and(|kind| self.types.iter().any(|t| t == kind))
        {
            return Some(RecordGround::LinkTypeMismatch);
        }
        None
    }

    fn match_ground(&self, record: &LinkRecord) -> PolarsResult<RecordGround> {
        if let Some(mismatch) = self.mismatch(record) {
            return Ok(mismatch);
        }
        if !record.matches_properties(self.properties)? {
            return Ok(RecordGround::LinkPropertyMismatch);
        }
        Ok(RecordGround::Matched)
    }
}
