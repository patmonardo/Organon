//! A Node makes its typed properties available to a pattern.

use super::component::Node;
use crate::collections::dataframe::pl::{PolarsResult, Series};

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
