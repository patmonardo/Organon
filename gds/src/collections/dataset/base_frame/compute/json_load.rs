//! In-memory LET values follow FlowQuery load.ts emit cardinality.
//! Infer one schema across the batch before constructing typed Polars columns.
use super::super::source_provider::{CancellationToken, SourceError, SourceResult};
use crate::collections::dataframe::{
    pl::{AnyValue, DataFrame, DataType, Field, Series},
    GDSDataFrame,
};
use serde_json::Value;
use std::collections::BTreeSet;

pub(super) fn records(
    name: &str,
    value: &Value,
    requested: &BTreeSet<String>,
    signal: &CancellationToken,
) -> SourceResult<GDSDataFrame> {
    let rows = match value {
        Value::Array(rows) => rows.as_slice(),
        Value::Null => &[],
        other => std::slice::from_ref(other),
    };
    let mut fields = requested.clone();
    let mut objects = false;
    let mut primitives = false;
    for row in rows {
        signal.check()?;
        match row {
            Value::Object(map) => {
                objects = true;
                fields.extend(map.keys().cloned());
            }
            Value::Null => {}
            _ => primitives = true,
        }
    }
    if objects && primitives {
        return Err(SourceError::Unsupported(format!(
            "LOAD '{name}' mixes object and non-object rows"
        )));
    }
    // Keep a column even for empty objects so literal projections preserve height.
    if !objects || fields.is_empty() {
        fields.insert("value".into());
    }
    let mut columns = Vec::with_capacity(fields.len());
    for field in fields {
        signal.check()?;
        let values: Vec<_> = rows
            .iter()
            .map(|row| {
                if !objects && field == "value" {
                    row
                } else {
                    &row[&field]
                }
            })
            .collect();
        let dtype = infer(&format!("{name}.{field}"), &values, signal, 0)?;
        columns.push(series(&field, &values, &dtype, signal)?.into());
    }
    Ok(GDSDataFrame::new(DataFrame::new(rows.len(), columns)?))
}

fn infer(
    path: &str,
    values: &[&Value],
    signal: &CancellationToken,
    depth: usize,
) -> SourceResult<DataType> {
    use DataType as D;
    if depth > 64 {
        return Err(SourceError::Unsupported(format!(
            "LOAD '{path}' exceeds 64 nested levels"
        )));
    }
    let mut dtype = D::Null;
    let mut negative = false;
    let mut keys = BTreeSet::new();
    let mut elements = Vec::new();
    for value in values {
        signal.check()?;
        let next = match value {
            Value::Null => continue,
            Value::Bool(_) => D::Boolean,
            Value::String(_) => D::String,
            Value::Number(n) if n.is_i64() => {
                negative |= n.as_i64().is_some_and(|n| n < 0);
                D::Int64
            }
            Value::Number(n) if n.is_u64() => D::UInt64,
            Value::Number(_) => D::Float64,
            Value::Array(items) => {
                elements.extend(items);
                D::List(Box::new(D::Null))
            }
            Value::Object(map) => {
                keys.extend(map.keys());
                D::Struct(vec![])
            }
        };
        dtype = match (&dtype, &next) {
            (D::Null, _) => next,
            (a, b) if a == b => next,
            (D::Int64, D::Float64) | (D::Float64, D::Int64) => D::Float64,
            (D::Int64, D::UInt64) | (D::UInt64, D::Int64) if !negative => D::UInt64,
            _ => {
                return Err(SourceError::Unsupported(format!(
                    "LOAD '{path}' has incompatible types {dtype} and {next}"
                )))
            }
        };
    }
    match dtype {
        D::List(_) => Ok(D::List(Box::new(infer(
            &format!("{path}[]"),
            &elements,
            signal,
            depth + 1,
        )?))),
        D::Struct(_) => {
            let mut fields = Vec::new();
            for key in keys {
                let children: Vec<_> = values.iter().map(|v| &v[key]).collect();
                let child = infer(&format!("{path}.{key}"), &children, signal, depth + 1)?;
                fields.push(Field::new(key.as_str().into(), child));
            }
            Ok(D::Struct(fields))
        }
        _ => Ok(dtype),
    }
}

fn series(
    name: &str,
    values: &[&Value],
    dtype: &DataType,
    signal: &CancellationToken,
) -> SourceResult<Series> {
    let items = values
        .iter()
        .map(|v| cell(v, dtype, signal))
        .collect::<SourceResult<Vec<_>>>()?;
    Ok(Series::from_any_values_and_dtype(
        name.into(),
        &items,
        dtype,
        true,
    )?)
}

fn cell<'a>(
    value: &'a Value,
    dtype: &DataType,
    signal: &CancellationToken,
) -> SourceResult<AnyValue<'a>> {
    signal.check()?;
    Ok(match (value, dtype) {
        (Value::Null, _) => AnyValue::Null,
        (Value::Bool(v), _) => AnyValue::Boolean(*v),
        (Value::String(v), _) => AnyValue::String(v),
        (Value::Number(n), DataType::Int64) => AnyValue::Int64(n.as_i64().unwrap()),
        (Value::Number(n), DataType::UInt64) => AnyValue::UInt64(n.as_u64().unwrap()),
        (Value::Number(n), DataType::Float64) => AnyValue::Float64(n.as_f64().unwrap()),
        (Value::Array(items), DataType::List(inner)) => AnyValue::List(series(
            "",
            &items.iter().collect::<Vec<_>>(),
            inner,
            signal,
        )?),
        (Value::Object(_), DataType::Struct(fields)) => {
            let children = fields
                .iter()
                .map(|f| cell(&value[f.name().as_str()], f.dtype(), signal))
                .collect::<SourceResult<Vec<_>>>()?;
            AnyValue::StructOwned(Box::new((children, fields.clone())))
        }
        _ => {
            return Err(SourceError::Response(format!(
                "Invalid JSON value for {dtype}"
            )))
        }
    })
}
