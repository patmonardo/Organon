//! FlowQuery parsing/functions/string_distance.ts (MIT). JavaScript indexes
//! UTF-16 code units. Reuse one row of edit costs across a Polars batch.
use polars::prelude::{
    arity::broadcast_binary_elementwise, Column, DataType, Field, Float64Chunked, IntoColumn,
    PolarsError, PolarsResult, Schema,
};

fn normalized(a: &str, b: &str, units: &mut Vec<u16>, costs: &mut Vec<usize>) -> f64 {
    if a == b {
        return 0.0;
    }
    if a.is_empty() || b.is_empty() {
        return 1.0;
    }
    let (long, short) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    units.clear();
    units.extend(short.encode_utf16());
    costs.clear();
    costs.extend(0..=units.len());
    for (i, x) in long.encode_utf16().enumerate() {
        let mut diagonal = costs[0];
        costs[0] = i + 1;
        for (j, &y) in units.iter().enumerate() {
            let above = costs[j + 1];
            costs[j + 1] = (diagonal + usize::from(x != y)).min(1 + above.min(costs[j]));
            diagonal = above;
        }
    }
    costs[units.len()] as f64 / costs[0].max(units.len()) as f64
}

pub(super) fn output(_: &Schema, fields: &[Field]) -> PolarsResult<Field> {
    if fields.len() != 2
        || fields
            .iter()
            .any(|f| !matches!(f.dtype(), DataType::String | DataType::Null))
    {
        return Err(PolarsError::InvalidOperation(
            "string_distance expects two strings".into(),
        ));
    }
    Ok(Field::new(fields[0].name().clone(), DataType::Float64))
}

pub(super) fn evaluate(columns: &mut [Column]) -> PolarsResult<Column> {
    let [left, right] = columns else {
        return Err(PolarsError::InvalidOperation(
            "string_distance expects two arguments".into(),
        ));
    };
    let len = match (left.len(), right.len()) {
        (1, n) | (n, 1) => n,
        (m, n) if m == n => n,
        _ => {
            return Err(PolarsError::ShapeMismatch(
                "string_distance input lengths differ".into(),
            ))
        }
    };
    if left.dtype() == &DataType::Null || right.dtype() == &DataType::Null {
        return Ok(Column::full_null(
            left.name().clone(),
            len,
            &DataType::Float64,
        ));
    }
    let mut units = Vec::new();
    let mut costs = Vec::new();
    let distances: Float64Chunked = broadcast_binary_elementwise(
        left.str()?,
        right.str()?,
        |a: Option<&str>, b: Option<&str>| Some(normalized(a?, b?, &mut units, &mut costs)),
    );
    Ok(distances.into_column())
}
