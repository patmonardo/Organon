//! A Node makes its typed properties available to a pattern.

use super::component::Node;
use super::object::NodeColumn;
use crate::collections::dataframe::pl::{PolarsResult, Series};
use crate::collections::dataset::base_frame::gql_ir::NodePattern;
use crate::collections::dataset::core::frame::Concept;

impl Concept for Node {
    type Driver = Self;
    type Content<'a> = NodeContent<'a>;

    fn conceive(&self) -> Self::Content<'_> {
        NodeContent {
            column: self.column(),
            graph: self.graph(),
            labels: self.labels(),
            all_labels: self.all_labels(),
            pattern: self.constraints(),
        }
    }
}

/// The property column and the constraints in force for this binding.
#[derive(Clone, Copy)]
pub struct NodeContent<'a> {
    pub column: &'a NodeColumn,
    pub graph: Option<&'a str>,
    pub labels: &'a [String],
    pub all_labels: bool,
    pub pattern: &'a NodePattern,
}

impl Node {
    /// A property column, preserving its Polars type and null values.
    pub fn property(&self, name: &str) -> PolarsResult<Series> {
        self.object().property(name)
    }

    pub fn has_property(&self, name: &str) -> bool {
        self.object().has_property(name)
    }

    pub fn column_names(&self) -> Vec<String> {
        self.dataframe().column_names()
    }
}
