use std::any::Any;

use crate::collections::dataframe::pl::{AnyValue, Column};
use crate::types::graph::RelationshipIndex;
use crate::types::properties::relationship::RelationshipPropertyValues;
use crate::types::properties::{PropertyValues, PropertyValuesError, PropertyValuesResult};
use crate::types::ValueType;

use super::node_property::{double, long, read_error, value_type};

/// A native Polars column ordered by relationship index within one type.
#[derive(Debug)]
pub struct PolarsRelationshipPropertyValues {
    column: Column,
}

impl PolarsRelationshipPropertyValues {
    pub fn new(column: Column) -> Self {
        Self { column }
    }

    fn value(&self, index: RelationshipIndex) -> PropertyValuesResult<AnyValue<'_>> {
        let row = index
            .to_usize()
            .filter(|&row| row < self.column.len())
            .ok_or(PropertyValuesError::ValueNotFound(index.get()))?;
        self.column.get(row).map_err(read_error)
    }

    fn non_null(&self, index: RelationshipIndex) -> PropertyValuesResult<AnyValue<'_>> {
        let value = self.value(index)?;
        if value.is_null() {
            return Err(PropertyValuesError::ValueNotFound(index.get()));
        }
        Ok(value)
    }
}

impl PropertyValues for PolarsRelationshipPropertyValues {
    fn value_type(&self) -> ValueType {
        value_type(self.column.dtype())
    }

    fn element_count(&self) -> usize {
        self.column.len()
    }
}

impl RelationshipPropertyValues for PolarsRelationshipPropertyValues {
    fn double_value(&self, index: RelationshipIndex) -> PropertyValuesResult<f64> {
        double(self.non_null(index)?)
    }

    fn long_value(&self, index: RelationshipIndex) -> PropertyValuesResult<i64> {
        long(self.non_null(index)?)
    }

    /// The boxed value is an owned Polars `AnyValue`, including `Null`.
    fn get_object(&self, index: RelationshipIndex) -> PropertyValuesResult<Box<dyn Any>> {
        Ok(Box::new(self.value(index)?.into_static()))
    }

    fn polars_column(&self) -> Option<&Column> {
        Some(&self.column)
    }

    fn default_value(&self) -> f64 {
        f64::NAN
    }

    fn has_value(&self, index: RelationshipIndex) -> bool {
        self.non_null(index).is_ok()
    }
}
