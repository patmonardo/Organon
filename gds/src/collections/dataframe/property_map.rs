//! Physical representation for Kernel property Maps on Polars 0.55.
//! A shape describes the storage. Only checked entries have Map semantics.

use crate::types::ValueType;
use polars::prelude::{Column, DataType, Field, PolarsError, PolarsResult, Schema};
use std::collections::HashSet;

fn dtype(value: DataType) -> DataType {
    DataType::List(Box::new(DataType::Struct(vec![
        Field::new("key".into(), DataType::String),
        Field::new("value".into(), value),
    ])))
}

pub(crate) fn empty() -> super::GDSExpr {
    use polars::prelude::{lit, AnyValue, Scalar, Series};
    lit(Scalar::new(
        DataType::List(Box::new(DataType::Null)),
        AnyValue::List(Series::new_empty("".into(), &DataType::Null)),
    ))
}

pub(crate) fn storage(kind: ValueType) -> Option<DataType> {
    use ValueType::*;
    let value = match kind {
        StringMap | StringMapArray => DataType::String,
        LongMap | LongMapArray => DataType::Int64,
        DoubleMap | DoubleMapArray => DataType::Float64,
        BooleanMap | BooleanMapArray => DataType::Boolean,
        _ => return None,
    };
    let map = dtype(value);
    Some(match kind {
        StringMapArray | LongMapArray | DoubleMapArray | BooleanMapArray => {
            DataType::List(Box::new(map))
        }
        _ => map,
    })
}

pub(super) fn value_dtype(dtype: &DataType) -> Option<&DataType> {
    let DataType::List(inner) = dtype else {
        return None;
    };
    let DataType::Struct(fields) = inner.as_ref() else {
        return None;
    };
    let [key, value] = fields.as_slice() else {
        return None;
    };
    (key.name() == "key" && key.dtype() == &DataType::String && value.name() == "value")
        .then_some(value.dtype())
}

pub(crate) fn kind(dtype: &DataType) -> Option<ValueType> {
    use ValueType::*;
    let DataType::List(inner) = dtype else {
        return None;
    };
    let (value, array) = match value_dtype(dtype) {
        Some(value) => (value, false),
        None => (value_dtype(inner)?, true),
    };
    Some(match (value, array) {
        (DataType::String, false) => StringMap,
        (DataType::Int64, false) => LongMap,
        (DataType::Float64, false) => DoubleMap,
        (DataType::Boolean, false) => BooleanMap,
        (DataType::String, true) => StringMapArray,
        (DataType::Int64, true) => LongMapArray,
        (DataType::Float64, true) => DoubleMapArray,
        (DataType::Boolean, true) => BooleanMapArray,
        (_, false) => UntypedMap,
        _ => return None,
    })
}

fn checked_dtype(input: &DataType) -> PolarsResult<DataType> {
    match input {
        // An entirely empty or missing JSON batch has no inferred entry type.
        DataType::Null => Ok(dtype(DataType::Null)),
        DataType::List(inner) if **inner == DataType::Null => Ok(dtype(DataType::Null)),
        _ if value_dtype(input).is_some() => {
            // Integer literals are unresolved until planning. Publish a concrete
            // output type for Polars and use the Kernel's Long/Double widths.
            let resolved = input.clone().materialize_unknown(false)?;
            Ok(match value_dtype(&resolved) {
                Some(
                    DataType::Int8
                    | DataType::Int16
                    | DataType::Int32
                    | DataType::UInt8
                    | DataType::UInt16
                    | DataType::UInt32,
                ) => dtype(DataType::Int64),
                Some(DataType::Float32) => dtype(DataType::Float64),
                _ => resolved,
            })
        }
        _ => Err(PolarsError::SchemaMismatch(
            format!("expected a list of {{key: String, value: T}} entries, got {input}").into(),
        )),
    }
}

pub(super) fn output(_: &Schema, fields: &[Field]) -> PolarsResult<Field> {
    Ok(Field::new(
        fields[0].name().clone(),
        checked_dtype(fields[0].dtype())?,
    ))
}

pub(super) fn validate(columns: &mut [Column]) -> PolarsResult<Column> {
    let entries = &columns[0];
    let dtype = checked_dtype(entries.dtype())?;
    let maps = entries.strict_cast(&dtype)?;
    for row in maps.list()?.amortized_iter().flatten() {
        let entries = row.as_ref().struct_()?;
        let keys = entries.field_by_name("key")?;
        let mut seen = HashSet::with_capacity(keys.len());
        for key in keys.str()?.iter() {
            let key =
                key.ok_or_else(|| PolarsError::InvalidOperation("Map keys cannot be null".into()))?;
            if !seen.insert(key) {
                return Err(PolarsError::InvalidOperation(
                    format!("duplicate Map key {key:?}").into(),
                ));
            }
        }
    }
    Ok(maps)
}

pub(super) fn keys_output(_: &Schema, fields: &[Field]) -> PolarsResult<Field> {
    if !matches!(fields[0].dtype(), DataType::Struct(_)) {
        checked_dtype(fields[0].dtype())?;
    }
    Ok(Field::new(
        fields[0].name().clone(),
        DataType::List(Box::new(DataType::String)),
    ))
}

/// Projected graph property records have one field per schema column. A
/// checked Map, in contrast, records key presence separately from its value.
pub(super) fn keys(columns: &mut [Column]) -> PolarsResult<Column> {
    use polars::prelude::{IntoColumn, ListBuilderTrait, ListStringChunkedBuilder};
    let input = &columns[0];
    if !matches!(input.dtype(), DataType::Struct(_)) {
        let maps = validate(columns)?;
        let lists = maps.list()?;
        let names = lists.get_inner().struct_()?.field_by_name("key")?;
        return Ok(lists.with_inner_values(&names).into_column());
    }
    let fields = input.struct_()?.fields_as_series();
    let present: Vec<_> = fields
        .iter()
        .map(|f| (f.name().as_str(), f.is_not_null()))
        .collect();
    let missing = input.is_null();
    let mut keys = ListStringChunkedBuilder::new(input.name().clone(), input.len(), input.len());
    for i in 0..input.len() {
        if missing.get(i) == Some(true) {
            keys.append_null();
        } else {
            keys.append_values_iter(
                present
                    .iter()
                    .filter_map(|(name, mask)| (mask.get(i) == Some(true)).then_some(*name)),
            );
        }
    }
    Ok(keys.finish().into_column())
}
