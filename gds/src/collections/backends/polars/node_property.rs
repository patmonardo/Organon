use std::any::Any;

use crate::collections::dataframe::pl::{AnyValue, Column, DataType, Series};
use crate::types::properties::node::NodePropertyValues;
use crate::types::properties::{
    checked_double_to_long_property, PropertyValues, PropertyValuesError, PropertyValuesResult,
};
use crate::types::ValueType;

/// A native Polars column ordered by mapped GDS node ID.
#[derive(Debug)]
pub struct PolarsNodePropertyValues {
    column: Column,
}

impl PolarsNodePropertyValues {
    pub fn new(column: Column) -> Self {
        Self { column }
    }

    fn value(&self, node: u64) -> PropertyValuesResult<AnyValue<'_>> {
        let index = usize::try_from(node)
            .ok()
            .filter(|index| *index < self.column.len())
            .ok_or(PropertyValuesError::InvalidNodeId(node))?;
        self.column.get(index).map_err(read_error)
    }

    fn non_null(&self, node: u64) -> PropertyValuesResult<AnyValue<'_>> {
        let value = self.value(node)?;
        if value.is_null() {
            return Err(PropertyValuesError::ValueNotFound(node));
        }
        Ok(value)
    }

    fn array<T>(
        &self,
        node: u64,
        expected: ValueType,
        read: impl Fn(AnyValue<'_>) -> PropertyValuesResult<T>,
    ) -> PropertyValuesResult<Vec<T>> {
        let values = match self.non_null(node)? {
            AnyValue::List(values) | AnyValue::Array(values, _) => values,
            _ => {
                return Err(PropertyValuesError::unsupported_type(
                    self.value_type(),
                    expected,
                ))
            }
        };
        (0..values.len())
            .map(|index| {
                let value = values.get(index).map_err(read_error)?;
                if value.is_null() {
                    return Err(PropertyValuesError::unsupported_operation(format!(
                        "node {node} has a null array element at index {index}"
                    )));
                }
                read(value)
            })
            .collect()
    }
}

impl PropertyValues for PolarsNodePropertyValues {
    fn value_type(&self) -> ValueType {
        value_type(self.column.dtype())
    }

    fn element_count(&self) -> usize {
        self.column.len()
    }
}

impl NodePropertyValues for PolarsNodePropertyValues {
    fn double_value(&self, node: u64) -> PropertyValuesResult<f64> {
        double(self.non_null(node)?)
    }

    fn long_value(&self, node: u64) -> PropertyValuesResult<i64> {
        long(self.non_null(node)?)
    }

    fn double_array_value(&self, node: u64) -> PropertyValuesResult<Vec<f64>> {
        self.array(node, ValueType::DoubleArray, double)
    }

    fn float_array_value(&self, node: u64) -> PropertyValuesResult<Vec<f32>> {
        self.array(node, ValueType::FloatArray, |value| {
            let value = double(value)?;
            let narrowed = value as f32;
            if f64::from(narrowed) == value || value.is_nan() {
                Ok(narrowed)
            } else {
                Err(conversion_error(value, "Float"))
            }
        })
    }

    fn long_array_value(&self, node: u64) -> PropertyValuesResult<Vec<i64>> {
        self.array(node, ValueType::LongArray, long)
    }

    /// The boxed value is an owned Polars `AnyValue`, including `Null`.
    fn get_object(&self, node: u64) -> PropertyValuesResult<Box<dyn Any>> {
        Ok(Box::new(self.value(node)?.into_static()))
    }

    fn polars_column(&self) -> Option<&Column> {
        Some(&self.column)
    }

    fn dimension(&self) -> Option<usize> {
        match self.column.dtype() {
            DataType::Array(_, width) => Some(*width),
            DataType::List(_) => {
                let mut lengths = self
                    .column
                    .list()
                    .ok()?
                    .series_iter()
                    .flatten()
                    .map(|s: Series| s.len());
                let first = lengths.next()?;
                lengths.all(|length| length == first).then_some(first)
            }
            _ => Some(1),
        }
    }

    fn get_max_long_property_value(&self) -> Option<i64> {
        let max = self.column.as_materialized_series().max_reduce().ok()?;
        long(max.as_any_value()).ok()
    }

    fn get_max_double_property_value(&self) -> Option<f64> {
        let max = self.column.as_materialized_series().max_reduce().ok()?;
        double(max.as_any_value()).ok()
    }

    fn has_value(&self, node: u64) -> bool {
        self.non_null(node).is_ok()
    }
}

pub(super) fn read_error(error: impl std::fmt::Display) -> PropertyValuesError {
    PropertyValuesError::unsupported_operation(error.to_string())
}

fn conversion_error(value: impl std::fmt::Display, target: &str) -> PropertyValuesError {
    PropertyValuesError::unsupported_operation(format!(
        "cannot convert {value} to {target} without loss"
    ))
}

pub(super) fn long(value: AnyValue<'_>) -> PropertyValuesResult<i64> {
    if value.is_float() {
        return checked_double_to_long_property(value.extract::<f64>().expect("float"));
    }
    if value.is_integer() {
        return value
            .extract::<i64>()
            .ok_or_else(|| conversion_error(&value, "Long"));
    }
    Err(PropertyValuesError::unsupported_type(
        value_type(&value.dtype()),
        ValueType::Long,
    ))
}

pub(super) fn double(value: AnyValue<'_>) -> PropertyValuesResult<f64> {
    if value.is_float() {
        return Ok(value.extract::<f64>().expect("float"));
    }
    if value.is_integer() {
        let converted = value.extract::<f64>().expect("integer");
        let round_trip = AnyValue::Float64(converted);
        let exact = if let Some(original) = value.extract::<i128>() {
            round_trip.extract::<i128>() == Some(original)
        } else {
            round_trip.extract::<u128>() == value.extract::<u128>()
        };
        return exact
            .then_some(converted)
            .ok_or_else(|| conversion_error(&value, "Double"));
    }
    Err(PropertyValuesError::unsupported_type(
        value_type(&value.dtype()),
        ValueType::Double,
    ))
}

pub(super) fn value_type(dtype: &DataType) -> ValueType {
    use ValueType as V;
    if let Some(kind) = crate::collections::dataframe::property_map::kind(dtype) {
        return kind;
    }
    match dtype {
        DataType::Int8 => V::Byte,
        DataType::Int16 | DataType::UInt8 => V::Short,
        DataType::Int32 | DataType::UInt16 => V::Int,
        DataType::Int64 | DataType::UInt32 => V::Long,
        DataType::Int128 | DataType::UInt64 | DataType::UInt128 => V::BigInt,
        DataType::Float16 | DataType::Float32 => V::Float,
        DataType::Float64 => V::Double,
        DataType::Decimal(..) => V::Decimal,
        DataType::Boolean => V::Boolean,
        DataType::String | DataType::Categorical(..) | DataType::Enum(..) => V::String,
        DataType::Date => V::Date,
        DataType::Datetime(..) => V::DateTime,
        DataType::Binary | DataType::BinaryOffset => V::ByteArray,
        DataType::Null => V::Null,
        DataType::Struct(_) => V::UntypedMap,
        DataType::List(inner) | DataType::Array(inner, _) => match value_type(inner) {
            V::Byte => V::ByteArray,
            V::Short => V::ShortArray,
            V::Int => V::IntArray,
            V::Long => V::LongArray,
            V::BigInt => V::BigIntArray,
            V::Float => V::FloatArray,
            V::Double => V::DoubleArray,
            V::Decimal => V::DecimalArray,
            V::Boolean => V::BooleanArray,
            V::String => V::StringArray,
            V::Date => V::DateArray,
            V::DateTime => V::DateTimeArray,
            _ => V::UntypedArray,
        },
        _ => V::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::pl::NamedFrom;

    #[test]
    fn preserves_large_integers_and_nulls_without_lossy_numeric_reads() {
        let integer = (1_i64 << 53) + 1;
        let values = PolarsNodePropertyValues::new(
            Series::new("number".into(), [Some(integer), None]).into(),
        );
        assert_eq!(values.long_value(0).unwrap(), integer);
        assert!(values.double_value(0).is_err());
        assert!(matches!(
            values.long_value(1),
            Err(PropertyValuesError::ValueNotFound(1))
        ));
        assert!(matches!(
            values.long_value(2),
            Err(PropertyValuesError::InvalidNodeId(2))
        ));
        let null = values
            .get_object(1)
            .unwrap()
            .downcast::<AnyValue<'static>>()
            .unwrap();
        assert!(null.is_null());
    }

    #[test]
    fn retains_null_elements_in_the_native_list() {
        let row = Series::new("".into(), [Some(1_i64), None]);
        let values = PolarsNodePropertyValues::new(Series::new("list".into(), [row]).into());
        assert_eq!(values.value_type(), ValueType::LongArray);
        assert!(values.long_array_value(0).is_err());
        let column = values.polars_column().unwrap();
        let inner = column.list().unwrap().get_as_series(0).unwrap();
        assert_eq!(
            inner.i64().unwrap().iter().collect::<Vec<_>>(),
            [Some(1), None]
        );
    }
}
