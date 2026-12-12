//! Named elementwise Rust operations for serializable BaseFrame expressions.
//! Only the implementations below can enter a graph row or be restored by name.
use super::string_distance;
use polars::prelude::{
    Column, DataType, Expr, Field, Float64Type, Int64Type, IntoColumn, ListBuilderTrait,
    ListPrimitiveChunkedBuilder, PolarsError, PolarsResult, Schema,
};
use polars_plan::dsl::{
    AnonymousColumnsUdf, BaseColumnUdf, DataTypeExpr, DataTypeFunction, LazySerde, SpecialEq,
};
use polars_plan::prelude::FunctionOptions;
use std::sync::{Arc, LazyLock};

pub(crate) struct Builtin {
    name: &'static str,
    arity: usize,
    implementation: Arc<dyn AnonymousColumnsUdf>,
}

impl Builtin {
    pub(crate) fn call(&self, input: Vec<Expr>) -> Expr {
        Expr::AnonymousFunction {
            input,
            function: LazySerde::Named {
                name: self.name.into(),
                payload: None,
                value: Some(SpecialEq::new(self.implementation.clone())),
            },
            options: FunctionOptions::elementwise(),
            fmt_str: Box::new(self.name.into()),
        }
    }
}

pub(crate) static DISTANCE: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.string_distance.utf16.v1",
    arity: 2,
    implementation: Arc::new(BaseColumnUdf::new(
        string_distance::evaluate,
        string_distance::output,
    )),
});
pub(crate) static RANGE: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.range.v1",
    arity: 2,
    implementation: Arc::new(BaseColumnUdf::new(range, range_field)),
});
pub(crate) static SUM_INPUT: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.sum_input.v1",
    arity: 1,
    implementation: Arc::new(BaseColumnUdf::new(sum_input, sum_input_field)),
});

pub(crate) static LIST_SCOPE: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.list_scope.v1",
    arity: 2,
    implementation: Arc::new(BaseColumnUdf::new(list_scope, list_scope_field)),
});

const BUILTINS: [&LazyLock<Builtin>; 4] = [&DISTANCE, &RANGE, &SUM_INPUT, &LIST_SCOPE];

pub(crate) fn is_builtin(expr: &Expr) -> bool {
    matches!(expr, Expr::AnonymousFunction {
        input, function: LazySerde::Named {name, payload:None, value: Some(fun)}, options, ..
    } if *options == FunctionOptions::elementwise() && BUILTINS.iter().any(|b|
        name == b.name && input.len()==b.arity && Arc::ptr_eq(fun, &b.implementation)))
}

// Polars 0.53's generic opaque function materializer requires Python.
// Reconstruct only our exact versioned, payload-free encodings.
pub(super) fn restore(expr: Expr) -> PolarsResult<Expr> {
    expr.try_map_expr(|node| match node {
        Expr::AnonymousFunction {
            input,
            function: LazySerde::Bytes(bytes),
            options,
            fmt_str,
        } => {
            let Some(b) = BUILTINS
                .iter()
                .find(|b| bytes.as_ref() == format!("PLNAMEDFN{}!", b.name).as_bytes())
            else {
                return Ok(Expr::AnonymousFunction {
                    input,
                    function: LazySerde::Bytes(bytes),
                    options,
                    fmt_str,
                });
            };
            if input.len() != b.arity {
                return Err(PolarsError::InvalidOperation(
                    format!("invalid {} arity", b.name).into(),
                ));
            }
            Ok(b.call(input))
        }
        // Polars treats dtype probes as leaves in the expression visitor.
        Expr::DataTypeFunction(DataTypeFunction::Eq(DataTypeExpr::OfExpr(inner), dtype)) => {
            Ok(DataTypeExpr::OfExpr(Box::new(restore(*inner)?)).equals(dtype))
        }
        other => Ok(other),
    })
}

fn range_field(_: &Schema, fields: &[Field]) -> PolarsResult<Field> {
    let mut inner = DataType::Int64;
    for field in fields {
        let dtype = field.dtype().clone().materialize_unknown(false)?;
        if dtype.is_float() {
            inner = DataType::Float64;
        } else if !dtype.is_integer() && dtype != DataType::Null {
            return Err(PolarsError::InvalidOperation(
                "range expects numeric endpoints".into(),
            ));
        }
    }
    Ok(Field::new(
        fields[0].name().clone(),
        DataType::List(Box::new(inner)),
    ))
}

// FlowQuery range.ts uses Array.from with length end - start + 1.
// Keep integral bounds exact and avoid incrementing the maximum Int64.
fn range(columns: &mut [Column]) -> PolarsResult<Column> {
    let [left, right] = columns else {
        return Err(PolarsError::InvalidOperation(
            "range expects two arguments".into(),
        ));
    };
    let len = match (left.len(), right.len()) {
        (1, n) | (n, 1) => n,
        (m, n) if m == n => n,
        _ => {
            return Err(PolarsError::ShapeMismatch(
                "range input lengths differ".into(),
            ))
        }
    };
    let bounds = |i| {
        (
            if left.len() == 1 { 0 } else { i },
            if right.len() == 1 { 0 } else { i },
        )
    };
    let too_long = || PolarsError::InvalidOperation("range exceeds array length".into());
    if left.dtype().is_float() || right.dtype().is_float() {
        let a = left.strict_cast(&DataType::Float64)?;
        let b = right.strict_cast(&DataType::Float64)?;
        let (a, b) = (a.f64()?, b.f64()?);
        let mut out = ListPrimitiveChunkedBuilder::<Float64Type>::new(
            left.name().clone(),
            len,
            len,
            DataType::Float64,
        );
        for (i, j) in (0..len).map(bounds) {
            if let (Some(start), Some(end)) = (a.get(i), b.get(j)) {
                let count = (end - start + 1.).floor().max(0.);
                if count > u32::MAX as f64 {
                    return Err(too_long());
                }
                out.append_values_iter((0..count as u32).map(|n| start + f64::from(n)));
            } else {
                out.append_null();
            }
        }
        Ok(out.finish().into_column())
    } else {
        let a = left.strict_cast(&DataType::Int64)?;
        let b = right.strict_cast(&DataType::Int64)?;
        let (a, b) = (a.i64()?, b.i64()?);
        let mut out = ListPrimitiveChunkedBuilder::<Int64Type>::new(
            left.name().clone(),
            len,
            len,
            DataType::Int64,
        );
        for (i, j) in (0..len).map(bounds) {
            if let (Some(start), Some(end)) = (a.get(i), b.get(j)) {
                if end >= start && end.abs_diff(start) >= u64::from(u32::MAX) {
                    return Err(too_long());
                }
                out.append_values_iter(start..=end);
            } else {
                out.append_null();
            }
        }
        Ok(out.finish().into_column())
    }
}

// A missing list is an error in predicate_sum.ts. Null elements contribute
// zero. Polars owns the actual numeric reduction via list.sum.
fn sum_input_field(_: &Schema, fields: &[Field]) -> PolarsResult<Field> {
    let field = &fields[0];
    match field.dtype().clone().materialize_unknown(false)? {
        DataType::List(inner) if *inner == DataType::Null => Ok(Field::new(
            field.name().clone(),
            DataType::List(Box::new(DataType::Int64)),
        )),
        DataType::List(inner) if inner.is_primitive_numeric() || *inner == DataType::Boolean => {
            Ok(field.clone())
        }
        _ => Err(PolarsError::InvalidOperation(
            "sum expects a numeric list".into(),
        )),
    }
}

fn sum_input(columns: &mut [Column]) -> PolarsResult<Column> {
    let items = &columns[0];
    if items.null_count() != 0 {
        return Err(PolarsError::InvalidOperation(
            "invalid null list for sum".into(),
        ));
    }
    if items.list()?.inner_dtype() == &DataType::Null {
        return items.strict_cast(&DataType::List(Box::new(DataType::Int64)));
    }
    Ok(items.clone())
}

fn list_scope_field(_: &Schema, fields: &[Field]) -> PolarsResult<Field> {
    let [items, row] = fields else {
        return Err(PolarsError::InvalidOperation(
            "expected list and row".into(),
        ));
    };
    let DataType::List(inner) = items.dtype() else {
        return Err(PolarsError::InvalidOperation(
            "expected a list for element scope".into(),
        ));
    };
    let pair = DataType::Struct(vec![
        Field::new("item".into(), inner.as_ref().clone()),
        Field::new("row".into(), row.dtype().clone()),
    ]);
    Ok(Field::new(
        items.name().clone(),
        DataType::List(Box::new(pair)),
    ))
}

// Gather the owner of each flat element once per batch. Reuse the original
// offsets and validity so empty lists, null lists and null items stay distinct.
fn list_scope(columns: &mut [Column]) -> PolarsResult<Column> {
    use polars::prelude::{ChunkNestingUtils, IdxSize, IntoSeries, StructChunked};
    let [items, row] = columns else {
        return Err(PolarsError::InvalidOperation(
            "expected list and row".into(),
        ));
    };
    let broadcast;
    let items = if items.len() == 1 && row.len() != 1 {
        broadcast = items.new_from_index(0, row.len());
        &broadcast
    } else {
        &*items
    };
    if row.len() != 1 && row.len() != items.len() {
        return Err(PolarsError::ShapeMismatch(
            "list and captured row lengths differ".into(),
        ));
    }
    let lists = items.list()?;
    let trimmed = lists.trim_lists_to_normalized_offsets();
    let lists = trimmed.as_ref().unwrap_or(lists);
    let values = lists.get_inner().into_column().with_name("item".into());
    let rows = if row.len() == 1 {
        row.clone()
    } else {
        let mut owners = Vec::with_capacity(values.len());
        for (i, n) in lists
            .downcast_iter()
            .flat_map(|chunk| chunk.offsets().lengths())
            .enumerate()
        {
            owners.extend(std::iter::repeat_n(i as IdxSize, n));
        }
        row.take_slice(&owners)?
    };
    let pairs = StructChunked::from_columns(
        "".into(),
        values.len(),
        &[values, rows.with_name("row".into())],
    )?;
    Ok(lists.with_inner_values(&pairs.into_series()).into_column())
}
