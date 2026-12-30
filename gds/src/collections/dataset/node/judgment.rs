//! A candidate must satisfy this Node’s graph, labels, identity and properties.

use super::component::Node;
use super::object::NodeValue;
use crate::collections::dataframe::pl::PolarsResult;

impl Node {
    pub fn matches_labels(&self, record: &NodeValue) -> PolarsResult<bool> {
        if self.labels().is_empty() {
            return Ok(true);
        }
        let actual = record.labels()?;
        Ok(if self.all_labels() {
            self.labels().iter().all(|label| actual.contains(label))
        } else {
            self.labels().iter().any(|label| actual.contains(label))
        })
    }
    pub fn matches_record(&self, record: &NodeValue) -> PolarsResult<bool> {
        if self
            .graph()
            .is_some_and(|graph| graph != record.namespace())
            || !self.matches_labels(record)?
        {
            return Ok(false);
        }
        // Labels belong to the cursor. Only identity and properties need Polars.
        let constraints = self.constraints();
        if constraints.identity.is_none() && constraints.properties.is_empty() {
            return Ok(true);
        }
        record.matches(constraints)
    }
}
