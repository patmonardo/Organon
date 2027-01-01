//! Named elementwise Rust operations for serializable DataFrame expressions.
//! BaseFrame only admits the graph operations listed in GRAPH_BUILTINS.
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
    pub(crate) fn matches(&self, expr: &Expr) -> bool {
        matches!(expr, Expr::AnonymousFunction {
            input, function: LazySerde::Named {name, payload:None, value: Some(fun)}, options, ..
        } if *options == FunctionOptions::elementwise() && name == self.name
            && input.len() == self.arity && Arc::ptr_eq(fun, &self.implementation))
    }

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

// These two operations exist in the reference client after 0.55.2. Register
// their versioned names for Plan replay separately from GQL admission.
pub(super) static TO_CODE_POINT: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.str.to_code_point.v1",
    arity: 1,
    implementation: Arc::new(BaseColumnUdf::new(
        to_code_point,
        |_: &Schema, fields: &[Field]| Ok(Field::new(fields[0].name().clone(), DataType::UInt32)),
    )),
});
pub(super) static FROM_CODE_POINT: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.str.from_code_point.v1",
    arity: 1,
    implementation: Arc::new(BaseColumnUdf::new(
        from_code_point,
        |_: &Schema, fields: &[Field]| Ok(Field::new(fields[0].name().clone(), DataType::String)),
    )),
});

fn to_code_point(columns: &mut [Column]) -> PolarsResult<Column> {
    let source = &columns[0];
    if source.dtype() == &DataType::Null {
        return Ok(Column::full_null(
            source.name().clone(),
            source.len(),
            &DataType::UInt32,
        ));
    }
    let points: polars::prelude::UInt32Chunked =
        polars::prelude::arity::unary_elementwise(source.str()?, |word| {
            word.and_then(|s| s.chars().next()).map(u32::from)
        });
    Ok(points.into_column())
}

fn from_code_point(columns: &mut [Column]) -> PolarsResult<Column> {
    let source = &columns[0];
    if !source.dtype().is_integer() && source.dtype() != &DataType::Null {
        return Err(PolarsError::InvalidOperation(
            format!("expected an integer code point, got {}", source.dtype()).into(),
        ));
    }
    let points = source.cast(&DataType::UInt32)?;
    if points.null_count() != source.null_count() {
        let invalid = source.filter(&(source.is_not_null() & points.is_null()))?;
        return Err(PolarsError::ComputeError(
            format!("invalid Unicode code point: {}", invalid.get(0)?).into(),
        ));
    }
    let strings = points
        .u32()?
        .try_apply_into_string_amortized(|point, buf| {
            buf.push(char::from_u32(point).ok_or_else(|| {
                PolarsError::ComputeError(format!("invalid Unicode code point: {point}").into())
            })?);
            PolarsResult::Ok(())
        })?;
    Ok(strings.into_column())
}

// The pinned engine supports array arithmetic (including scalar multiplication).
// Require equal-width arrays here before using its native per-row sum for dot.
pub(super) static ARRAY_PRODUCTS: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.arr.products.v1",
    arity: 2,
    implementation: Arc::new(BaseColumnUdf::new(
        |columns: &mut [Column]| {
            let dtype = product_dtype(columns[0].dtype(), columns[1].dtype())?;
            &columns[0].cast(&dtype)? * &columns[1].cast(&dtype)?
        },
        |_: &Schema, fields: &[Field]| {
            let dtype = product_dtype(fields[0].dtype(), fields[1].dtype())?;
            Ok(Field::new(fields[0].name().clone(), dtype))
        },
    )),
});

fn product_dtype(left: &DataType, right: &DataType) -> PolarsResult<DataType> {
    let (DataType::Array(a, width), DataType::Array(b, other)) = (left, right) else {
        return Err(PolarsError::InvalidOperation(
            format!("arr.dot expects two arrays, got {left} and {right}").into(),
        ));
    };
    if width != other {
        return Err(PolarsError::ShapeMismatch(
            format!("arr.dot requires equal widths, got {width} and {other}").into(),
        ));
    }
    let inner = polars_core::utils::try_get_supertype(a, b)?;
    if !inner.is_primitive_numeric() || inner == DataType::Float16 {
        return Err(PolarsError::InvalidOperation(
            format!("arr.dot requires numeric elements, got {inner}").into(),
        ));
    }
    Ok(DataType::Array(Box::new(inner), *width))
}

// Native 0.55.2 rename_fields silently zips unequal widths. Carry the
// requested names as a typed scalar so planning and execution both see
// the same ordered schema, including when the input has zero rows.
pub(super) static STRUCT_RENAME: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.struct.rename_fields.v1",
    arity: 2,
    implementation: Arc::new(BaseColumnUdf::new(
        |columns: &mut [Column]| {
            let fields = renamed_fields(columns[0].dtype(), columns[1].dtype())?;
            let mut iter = fields.into_iter();
            let out = columns[0].struct_()?.try_apply_fields(|s| {
                let field = iter
                    .next()
                    .ok_or_else(|| PolarsError::ShapeMismatch("missing field name".into()))?;
                Ok(s.clone().with_name(field.name))
            })?;
            Ok(out.into_column())
        },
        |_: &Schema, fields: &[Field]| {
            let out = renamed_fields(fields[0].dtype(), fields[1].dtype())?;
            Ok(Field::new(fields[0].name().clone(), DataType::Struct(out)))
        },
    )),
});

fn renamed_fields(input: &DataType, template: &DataType) -> PolarsResult<Vec<Field>> {
    let (DataType::Struct(fields), DataType::Struct(names)) = (input, template) else {
        return Err(PolarsError::InvalidOperation(
            "rename_fields expects a struct".into(),
        ));
    };
    if fields.len() != names.len() {
        return Err(PolarsError::SchemaMismatch(
            format!("expected {} field names, got {}", fields.len(), names.len()).into(),
        ));
    }
    let mut seen = std::collections::HashSet::with_capacity(names.len());
    fields
        .iter()
        .zip(names)
        .map(|(field, name)| {
            if !seen.insert(name.name()) {
                return Err(PolarsError::Duplicate(
                    format!("duplicate struct field {}", name.name()).into(),
                ));
            }
            Ok(Field::new(name.name().clone(), field.dtype().clone()))
        })
        .collect()
}

pub(crate) static MAP_ENTRIES: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.map.entries.v1",
    arity: 1,
    implementation: Arc::new(BaseColumnUdf::new(
        super::property_map::validate,
        super::property_map::output,
    )),
});

pub(crate) static ROUND_TO: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.round_to.v1",
    arity: 2,
    implementation: Arc::new(BaseColumnUdf::new(round_to, round_to_field)),
});

pub(crate) static INCLUSIVE_RANGE: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.inclusive_int_range.v1",
    arity: 3,
    implementation: Arc::new(BaseColumnUdf::new(
        inclusive_range,
        |schema: &Schema, fields: &[Field]| {
            Ok(list_integer_field(schema, fields)?
                .with_dtype(DataType::List(Box::new(DataType::Int64))))
        },
    )),
});

pub(crate) static LIST_INTEGER: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.list_integer.v1",
    arity: 1,
    implementation: Arc::new(BaseColumnUdf::new(
        |columns: &mut [Column]| columns[0].strict_cast(&DataType::Int64),
        list_integer_field,
    )),
});

// Only the planner may supply a packed transition table. Restore this
// function on replay without admitting it as a user-authored scalar.
pub(crate) static TRAILS: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.trails.v1",
    arity: 10,
    implementation: Arc::new(BaseColumnUdf::new(
        super::trails::evaluate,
        super::trails::output,
    )),
});

// Keep the original ten-input trail encoding readable. Search adds a
// hop ceiling and controls for shortest selection and equal-length ties.
pub(crate) static TRAIL_SEARCH: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.trail_search.v1",
    arity: 13,
    implementation: Arc::new(BaseColumnUdf::new(
        super::trails::evaluate,
        super::trails::search_output,
    )),
});

const GRAPH_BUILTINS: [&LazyLock<Builtin>; 8] = [
    &DISTANCE,
    &RANGE,
    &SUM_INPUT,
    &LIST_SCOPE,
    &MAP_ENTRIES,
    &ROUND_TO,
    &INCLUSIVE_RANGE,
    &LIST_INTEGER,
];

pub(crate) fn is_builtin(expr: &Expr) -> bool {
    GRAPH_BUILTINS.iter().any(|builtin| builtin.matches(expr))
}

// Polars 0.55.2's generic opaque function materializer requires Python.
// Reconstruct only our exact versioned, payload-free encodings.
pub(super) fn restore(expr: Expr) -> PolarsResult<Expr> {
    expr.try_map_expr(|node| match node {
        Expr::AnonymousFunction {
            input,
            function: LazySerde::Bytes(bytes),
            options,
            fmt_str,
        } => {
            let Some(b) = GRAPH_BUILTINS
                .iter()
                .copied()
                .chain([
                    &TO_CODE_POINT,
                    &FROM_CODE_POINT,
                    &ARRAY_PRODUCTS,
                    &STRUCT_RENAME,
                    &TRAILS,
                    &TRAIL_SEARCH,
                ])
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

fn round_to_field(_: &Schema, fields: &[Field]) -> PolarsResult<Field> {
    for field in fields {
        let dtype = field.dtype().clone().materialize_unknown(false)?;
        if !dtype.is_integer() && !dtype.is_float() && dtype != DataType::Null {
            return Err(PolarsError::InvalidOperation(
                "round expects a numeric value and numeric precision".into(),
            ));
        }
    }
    Ok(Field::new(fields[0].name().clone(), DataType::Float64))
}

fn round_to(columns: &mut [Column]) -> PolarsResult<Column> {
    use polars::prelude::{arity::broadcast_try_binary_elementwise, Float64Chunked};
    let [value, precision] = columns else {
        return Err(PolarsError::InvalidOperation(
            "round expects two arguments".into(),
        ));
    };
    let value = value.strict_cast(&DataType::Float64)?;
    let precision = precision.strict_cast(&DataType::Float64)?;
    let rounded: Float64Chunked = broadcast_try_binary_elementwise(
        value.f64()?,
        precision.f64()?,
        |x, p| -> PolarsResult<Option<f64>> {
            let (Some(x), Some(p)) = (x, p) else {
                return Ok(None);
            };
            if !p.is_finite() || p.fract() != 0.0 {
                return Err(PolarsError::InvalidOperation(
                    "round precision must be a finite integer".into(),
                ));
            }
            // Explicit precision breaks ties away from zero, including at p = 0.
            let factor = 10.0f64.powf(p);
            Ok(Some((x * factor).round() / factor))
        },
    )?;
    Ok(rounded.into_column())
}

// Polars list.get casts fractional indices to integers. Reject them before
// evaluation, using the same integer contract for bounds and range steps.
fn list_integer_field(_: &Schema, fields: &[Field]) -> PolarsResult<Field> {
    for field in fields {
        let dtype = field.dtype().clone().materialize_unknown(false)?;
        if !dtype.is_integer() && dtype != DataType::Null {
            return Err(PolarsError::InvalidOperation(
                "list positions and range arguments must be integers".into(),
            ));
        }
    }
    Ok(Field::new(fields[0].name().clone(), DataType::Int64))
}

// An exclusive-end range cannot express i64::MAX as the last element.
// Count in i128 so neither the distance nor a negative step can overflow.
fn inclusive_range(columns: &mut [Column]) -> PolarsResult<Column> {
    let [start, end, step] = columns else {
        return Err(PolarsError::InvalidOperation(
            "range expects start, end and step".into(),
        ));
    };
    let lengths = [start.len(), end.len(), step.len()];
    let len = lengths.into_iter().find(|&n| n != 1).unwrap_or(1);
    if lengths.into_iter().any(|n| n != 1 && n != len) {
        return Err(PolarsError::ShapeMismatch(
            "range input lengths differ".into(),
        ));
    }
    let start = start.strict_cast(&DataType::Int64)?;
    let end = end.strict_cast(&DataType::Int64)?;
    let step = step.strict_cast(&DataType::Int64)?;
    let (start, end, step) = (start.i64()?, end.i64()?, step.i64()?);
    let mut out = ListPrimitiveChunkedBuilder::<Int64Type>::new(
        start.name().clone(),
        len,
        len,
        DataType::Int64,
    );
    for i in 0..len {
        let at = |col: &polars::prelude::Int64Chunked| {
            col.get(if col.len() == 1 { 0 } else { i }).map(i128::from)
        };
        let (Some(a), Some(b), Some(d)) = (at(start), at(end), at(step)) else {
            out.append_null();
            continue;
        };
        if d == 0 {
            return Err(PolarsError::InvalidOperation(
                "range step cannot be zero".into(),
            ));
        }
        let count = if (d > 0 && a > b) || (d < 0 && a < b) {
            0
        } else {
            (b - a) / d + 1
        };
        let count = u32::try_from(count)
            .map_err(|_| PolarsError::InvalidOperation("range exceeds array length".into()))?;
        out.append_values_iter((0..count).map(|n| (a + i128::from(n) * d) as i64));
    }
    Ok(out.finish().into_column())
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
