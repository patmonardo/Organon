//! Dialect-specific operands for Polars logical operators and branch probes.
use super::{
    Arc, BaseColumnUdf, Builtin, Column, DataType, Field, IntoColumn, LazyLock, PolarsError,
    PolarsResult, Schema,
};
use polars::prelude::{BooleanChunked, Series};

pub(crate) static FLOW_TRUTH: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.flow.truth.v1",
    arity: 1,
    implementation: Arc::new(BaseColumnUdf::new(
        |columns: &mut [Column]| {
            let value = &columns[0];
            let flags: BooleanChunked = match value.dtype() {
                DataType::Boolean => value.bool()?.iter().map(|v| v.unwrap_or(false)).collect(),
                DataType::String => value
                    .str()?
                    .iter()
                    .map(|v| v.is_some_and(|s| !s.is_empty()))
                    .collect(),
                dt if dt.is_primitive_numeric() => value
                    .cast(&DataType::Float64)?
                    .f64()?
                    .iter()
                    .map(|v| v.is_some_and(|x| x != 0.0 && !x.is_nan()))
                    .collect(),
                // Objects and arrays, even empty ones, are truthy.
                _ => value.is_not_null(),
            };
            Ok(flags.into_column().with_name(value.name().clone()))
        },
        |_: &Schema, fields: &[Field]| Ok(Field::new(fields[0].name().clone(), DataType::Boolean)),
    )),
});

pub(crate) static CYPHER_BOOL: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.cypher.boolean_operand.v1",
    arity: 1,
    implementation: Arc::new(BaseColumnUdf::new(
        |columns: &mut [Column]| {
            let value = &columns[0];
            match value.dtype() {
                DataType::Boolean => Ok(value.clone()),
                DataType::Null => Ok(Column::full_null(
                    value.name().clone(),
                    value.len(),
                    &DataType::Boolean,
                )),
                _ => Err(PolarsError::InvalidOperation(
                    "expected a Boolean or null".into(),
                )),
            }
        },
        |_: &Schema, fields: &[Field]| Ok(Field::new(fields[0].name().clone(), DataType::Boolean)),
    )),
});

// A probe only determines which rows or list elements must be evaluated
// strictly. Keep Polars' decoder and its requested type in both passes.
pub(super) static JSON_PROBE: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.json_probe.v1",
    arity: 2,
    implementation: Arc::new(BaseColumnUdf::new(
        |columns: &mut [Column]| {
            let text = &columns[0];
            let dtype = columns[1].dtype();
            Ok(probe_json(text, dtype)?
                .into_column()
                .with_name(text.name().clone()))
        },
        |_: &Schema, fields: &[Field]| {
            Ok(Field::new(
                fields[0].name().clone(),
                fields[1].dtype().clone(),
            ))
        },
    )),
});

fn probe_json(text: &Column, dtype: &DataType) -> PolarsResult<Series> {
    use polars_ops::prelude::Utf8JsonPathImpl;
    // The usual case decodes a whole column. Bisect a failed batch to
    // isolate bad rows without losing the other rows' branch decisions.
    match text.str()?.json_decode(Some(dtype.clone()), None) {
        Ok(values) => Ok(values),
        Err(_) if text.len() <= 1 => Ok(Series::full_null(text.name().clone(), text.len(), dtype)),
        Err(_) => {
            let mid = text.len() / 2;
            let mut first = probe_json(&text.slice(0, mid), dtype)?;
            first.append(&probe_json(
                &text.slice(mid as i64, text.len() - mid),
                dtype,
            )?)?;
            Ok(first)
        }
    }
}
