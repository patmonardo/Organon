//! Does this record satisfy the bound Node pattern in its graph?
//!
//! The candidate supplies its graph and labels. Identity and property
//! constraints are tested only when present. A mismatch records its cause.

use super::component::Node;
use super::concept::NodeContent;
use super::object::NodeValue;
use crate::collections::dataframe::pl::{PolarsError, PolarsResult};
use crate::collections::dataset::base_frame::{RecordGround, RecordJudgment, RecordScope};
use crate::collections::dataset::core::frame::{Concept, Judgment};

impl<'s, 'p> Judgment<'s, 'p> for Node {
    type Subject = &'s NodeValue;
    type Predicate = &'p Node;
    type Standing = RecordJudgment<'s, &'s NodeValue>;
    type Error = PolarsError;

    fn judge(
        subject: Self::Subject,
        predicate: Self::Predicate,
    ) -> Result<Self::Standing, Self::Error> {
        Ok(RecordJudgment {
            record: subject,
            scope: RecordScope {
                graph: subject.namespace(),
                row: subject.row(),
            },
            ground: predicate.conceive().match_ground(subject)?,
        })
    }
}

impl Node {
    pub fn matches_labels(&self, record: &NodeValue) -> PolarsResult<bool> {
        self.conceive().matches_labels(record)
    }

    pub fn matches_record(&self, record: &NodeValue) -> PolarsResult<bool> {
        Ok(Self::judge(record, self)?.holds())
    }
}

impl NodeContent<'_> {
    fn matches_labels(&self, record: &NodeValue) -> PolarsResult<bool> {
        if self.labels.is_empty() {
            return Ok(true);
        }
        let actual = record.labels()?;
        Ok(if self.all_labels {
            self.labels.iter().all(|label| actual.contains(label))
        } else {
            self.labels.iter().any(|label| actual.contains(label))
        })
    }

    fn match_ground(&self, record: &NodeValue) -> PolarsResult<RecordGround> {
        if self.graph.is_some_and(|graph| graph != record.namespace()) {
            return Ok(RecordGround::GraphMismatch);
        }
        if !self.matches_labels(record)? {
            return Ok(RecordGround::LabelMismatch);
        }
        let constraints = self.pattern;
        if (constraints.identity.is_some() || !constraints.properties.is_empty())
            && !record.matches(constraints)?
        {
            return Ok(RecordGround::NodeConstraintMismatch);
        }
        Ok(RecordGround::Matched)
    }
}
