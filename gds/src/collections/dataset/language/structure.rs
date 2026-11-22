//! The value Logic evaluates under a Form.

use crate::collections::dataset::feature::featstruct::FeatStruct;

/// A Language determination expressed in the existing Feature representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Structure(FeatStruct);

impl Structure {
    pub fn new(value: FeatStruct) -> Self {
        Self(value)
    }

    pub fn featstruct(&self) -> &FeatStruct {
        &self.0
    }
}
