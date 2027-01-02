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
pub(crate) static RANGE: LazyLock<Builtin> =
    LazyLock::new(|| range_builtin("organon.range.v1", true));
static RANGE_PROBE: LazyLock<Builtin> =
    LazyLock::new(|| range_builtin("organon.range_probe.v1", false));
pub(crate) static SUM_INPUT: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.sum_input.v1",
    arity: 1,
    implementation: Arc::new(BaseColumnUdf::new(sum_input, sum_input_field)),
});

// Only lowering supplies the mask. Keep the original one-input encoding
// for direct sums and existing plans.
pub(crate) static SUM_SELECTED: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.sum_selected.v1",
    arity: 2,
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

pub(crate) static PROPERTY_KEYS: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.cypher.property_keys.v1",
    arity: 1,
    implementation: Arc::new(BaseColumnUdf::new(
        super::property_map::keys,
        super::property_map::keys_output,
    )),
});

mod logic;
pub(crate) use logic::{CYPHER_BOOL, FLOW_TRUTH};
mod math;
pub(crate) use math::{MATH_INPUT, POWER, REMAINDER, ROUND_TO};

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

pub(crate) static TO_BOOLEAN: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.cypher.to_boolean.v1",
    arity: 1,
    implementation: Arc::new(BaseColumnUdf::new(
        to_boolean,
        |_: &Schema, fields: &[Field]| {
            let input = fields[0].dtype();
            if !matches!(input, DataType::Boolean | DataType::String | DataType::Null) {
                return Err(PolarsError::InvalidOperation(
                    format!("toBoolean expects Boolean or String, got {input}").into(),
                ));
            }
            Ok(Field::new(fields[0].name().clone(), DataType::Boolean))
        },
    )),
});

fn to_boolean(columns: &mut [Column]) -> PolarsResult<Column> {
    let input = &columns[0];
    match input.dtype() {
        DataType::Boolean | DataType::Null => input.cast(&DataType::Boolean),
        _ => {
            let flags: polars::prelude::BooleanChunked =
                polars::prelude::arity::unary_elementwise(input.str()?, |text| {
                    let text = text?.trim();
                    if text.eq_ignore_ascii_case("true") {
                        Some(true)
                    } else if text.eq_ignore_ascii_case("false") {
                        Some(false)
                    } else {
                        None
                    }
                });
            Ok(flags.into_column())
        }
    }
}

// Polars encodes nested values and their nulls. Apply FlowQuery's root
// restriction and whitespace rules to the resulting JSON text.
pub(crate) static FORMAT_JSON: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.format_json.v1",
    arity: 2,
    implementation: Arc::new(BaseColumnUdf::new(
        format_json,
        |_: &Schema, fields: &[Field]| Ok(Field::new(fields[0].name().clone(), DataType::String)),
    )),
});

fn format_json(columns: &mut [Column]) -> PolarsResult<Column> {
    use polars::prelude::{arity::broadcast_try_binary_elementwise, StringChunked};
    let output: StringChunked = broadcast_try_binary_elementwise(
        columns[0].str()?,
        columns[1].i64()?,
        |text, spaces| -> PolarsResult<Option<String>> {
            let Some(text) = text else { return Ok(None) };
            if text == "null" {
                return Ok(None);
            }
            if !text.starts_with(['{', '[']) {
                return Err(PolarsError::InvalidOperation(
                    "stringify expects an object or array".into(),
                ));
            }
            let width = spaces.unwrap_or_default().clamp(0, 10) as usize;
            Ok(Some(strings::render_json(text, width).into_owned()))
        },
    )?;
    Ok(output.into_column())
}

mod number;
pub(crate) use number::{FLOW_NUMBER, FLOW_SLICE_BOUND, FLOW_WHITESPACE};

mod strings;
pub(crate) use strings::{
    string_slice_probe, CYPHER_CONTAINS, CYPHER_ENDS_WITH, CYPHER_SPLIT, CYPHER_STARTS_WITH,
    EDGE_LENGTH, FLOW_CONTAINS, FLOW_ENDS_WITH, FLOW_JOIN, FLOW_SPLIT, FLOW_STARTS_WITH,
    FLOW_SUBSTRING, FLOW_SUFFIX, FLOW_TO_STRING, FORMAT_PART, LITERAL_REPLACE, SUBSTRING_BOUND,
};

// List operations need an inner type even when a LOAD column, argument
// or literal contains only nulls. Keep typed lists and their offsets intact.
pub(crate) static LIST_INPUT: LazyLock<Builtin> =
    LazyLock::new(|| list_input("organon.list_input.v1", ListPolicy::Nullable));
pub(crate) static LIST_INPUT_PROBE: LazyLock<Builtin> =
    LazyLock::new(|| list_input("organon.list_input_probe.v1", ListPolicy::Probe));
pub(crate) static COMPREHENSION_INPUT: LazyLock<Builtin> =
    LazyLock::new(|| list_input("organon.comprehension_input.v1", ListPolicy::Required));

#[derive(Clone, Copy, PartialEq)]
enum ListPolicy {
    Probe,
    Nullable,
    Required,
}

fn list_input(name: &'static str, policy: ListPolicy) -> Builtin {
    Builtin {
        name,
        arity: if policy == ListPolicy::Required { 2 } else { 1 },
        implementation: Arc::new(BaseColumnUdf::new(
            move |columns: &mut [Column]| {
                let items = &columns[0];
                // A required list has a selection flag. CASE and coalesce
                // mask the flag as well as the list on unused rows.
                if policy == ListPolicy::Required
                    && items.null_count() != 0
                    && (&items.is_null() & columns[1].bool()?).any()
                {
                    return Err(PolarsError::InvalidOperation(
                        "expected a list for comprehension".into(),
                    ));
                }
                if items.dtype().is_list() {
                    return Ok(items.clone());
                }
                if policy != ListPolicy::Probe && items.null_count() != items.len() {
                    return Err(PolarsError::InvalidOperation(
                        format!("expected a list, got {}", items.dtype()).into(),
                    ));
                }
                Ok(Column::full_null(
                    items.name().clone(),
                    items.len(),
                    &DataType::List(Box::new(DataType::Null)),
                ))
            },
            |_: &Schema, fields: &[Field]| {
                let input = &fields[0];
                let dtype = if input.dtype().is_list() {
                    // A list built from literals may still have an inferred
                    // inner type. Polars requires a concrete UDF output.
                    input.dtype().clone().materialize_unknown(false)?
                } else {
                    // Check non-list values at execution, after CASE and
                    // coalesce have masked rows that do not use this arm.
                    DataType::List(Box::new(DataType::Null))
                };
                Ok(Field::new(input.name().clone(), dtype))
            },
        )),
    }
}

// Each list has its own stopping position. A first hit settles any/none
// (or the first failure for all), while single needs a second hit.
pub(crate) static FLOW_MATCH_COUNT: LazyLock<Builtin> =
    LazyLock::new(|| match_scan("organon.flow.match_count.v1", false));
pub(crate) static FLOW_MATCH_PREFIX: LazyLock<Builtin> =
    LazyLock::new(|| match_scan("organon.flow.match_prefix.v1", true));

fn match_scan(name: &'static str, prefix: bool) -> Builtin {
    use polars::prelude::Int64Chunked;
    Builtin {
        name,
        arity: 2,
        implementation: Arc::new(BaseColumnUdf::new(
            move |columns: &mut [Column]| {
                let flags = columns[0].list()?;
                let stop = columns[1].strict_cast(&DataType::Int64)?;
                let limit = stop
                    .i64()?
                    .get(0)
                    .ok_or_else(|| PolarsError::InvalidOperation("missing match limit".into()))?;
                let results: PolarsResult<Int64Chunked> = flags
                    .amortized_iter()
                    .map(|list| {
                        let mut hits = 0;
                        let mut visited = 0;
                        if let Some(list) = list {
                            for flag in list.as_ref().bool()?.iter() {
                                visited += 1;
                                if flag == Some(true) {
                                    hits += 1;
                                    if hits == limit {
                                        break;
                                    }
                                }
                            }
                        }
                        Ok(Some(if prefix { visited } else { hits }))
                    })
                    .collect();
                Ok(results?.into_column().with_name(columns[0].name().clone()))
            },
            |_: &Schema, fields: &[Field]| {
                if !matches!(fields[0].dtype(),DataType::List(inner) if **inner == DataType::Boolean)
                {
                    return Err(PolarsError::InvalidOperation(
                        "list predicate must be Boolean".into(),
                    ));
                }
                Ok(Field::new(fields[0].name().clone(), DataType::Int64))
            },
        )),
    }
}

// Strict operations and their nonthrowing versions used for branch selection.
const PROBES: [(&LazyLock<Builtin>, &LazyLock<Builtin>); 14] = [
    (&FLOW_CONTAINS, &CYPHER_CONTAINS),
    (&FLOW_STARTS_WITH, &CYPHER_STARTS_WITH),
    (&FLOW_ENDS_WITH, &CYPHER_ENDS_WITH),
    (&FLOW_IN, &equality::FLOW_IN_PROBE),
    (&FLOW_SLICE_BOUND, &number::SLICE_BOUND_PROBE),
    (&RANGE, &RANGE_PROBE),
    (&LIST_INPUT, &LIST_INPUT_PROBE),
    (&FLOW_SPLIT, &strings::SPLIT_PROBE),
    (&CYPHER_SPLIT, &strings::SPLIT_PROBE),
    (&FLOW_JOIN, &strings::JOIN_PROBE),
    (&FLOW_NUMBER, &number::NUMBER_PROBE),
    (&MATH_INPUT, &math::INPUT_PROBE),
    (&POWER, &math::POWER_PROBE),
    (&ROUND_TO, &math::ROUND_PROBE),
];

pub(crate) fn needs_conversion_guard(expr: &Expr) -> bool {
    SUM_INPUT.matches(expr)
        || COMPREHENSION_INPUT.matches(expr)
        || PROBES.iter().any(|(op, _)| op.matches(expr))
        || is_temporal(expr)
        || is_string_slice(expr)
}

pub(crate) fn conversion_probe(expr: Expr) -> Expr {
    use polars::prelude::{FunctionExpr, StringFunction};
    if let Expr::Function {
        function: FunctionExpr::StringExpr(StringFunction::JsonDecode(DataTypeExpr::Literal(dtype))),
        input,
    } = &expr
    {
        return logic::JSON_PROBE.call(vec![
            input[0].clone(),
            super::lit(polars::prelude::NULL).cast(dtype.clone()),
        ]);
    }
    if let Expr::AnonymousFunction { ref input, .. } = expr {
        // A probe must compute sums for branch selection without raising
        // an error on a missing list in an unreached branch.
        if SUM_INPUT.matches(&expr) {
            return SUM_SELECTED.call(vec![input[0].clone(), super::lit(false)]);
        }
        if COMPREHENSION_INPUT.matches(&expr) {
            return LIST_INPUT_PROBE.call(vec![input[0].clone()]);
        }
        if let Some((_, probe)) = PROBES.iter().find(|(op, _)| op.matches(&expr)) {
            return probe.call(input.clone());
        }
    }
    temporal_probe(string_slice_probe(expr))
}

fn is_string_slice(expr: &Expr) -> bool {
    [
        &SUBSTRING_BOUND,
        &EDGE_LENGTH,
        &FLOW_SUBSTRING,
        &FLOW_SUFFIX,
    ]
    .iter()
    .any(|op| op.matches(expr))
}

mod equality;
pub(crate) use equality::{CYPHER_EQUAL, FLOW_EQUAL, FLOW_IN, SCALAR_ORDER};
mod temporal;
pub(crate) use temporal::{is_temporal, temporal_probe, CLOCK, DURATION, INSTANT};

// The ordinal is generated for the current query scope. The seed is
// captured in the authored expression and survives Plan serialization.
static RANDOM: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.rand.chacha8.v1",
    arity: 2,
    implementation: Arc::new(BaseColumnUdf::new(
        random_values,
        |_: &Schema, fields: &[Field]| Ok(Field::new(fields[0].name().clone(), DataType::Float64)),
    )),
});

fn row_ordinals() -> Expr {
    super::int_range(super::lit(0i64), super::len(), 1, DataType::Int64)
}

pub(crate) fn random(seed: u64) -> Expr {
    RANDOM.call(vec![row_ordinals(), super::lit(seed as i64)])
}

/// Admit just this fixed range. A user-supplied range or count can change
/// the number of rows and must still pass ordinary expression validation.
pub(crate) fn is_random(expr: &Expr) -> bool {
    RANDOM.matches(expr)
        && matches!(expr, Expr::AnonymousFunction { input, .. }
        if input[0] == row_ordinals() && matches!(input[1], Expr::Literal(_)))
}

fn random_values(columns: &mut [Column]) -> PolarsResult<Column> {
    use polars::prelude::Float64Chunked;
    use rand::{Rng, SeedableRng};
    use rand_chacha::ChaCha8Rng;
    let seed = columns[1].strict_cast(&DataType::Int64)?;
    let seed = seed
        .i64()?
        .get(0)
        .ok_or_else(|| PolarsError::InvalidOperation("rand needs a seed".into()))?;
    let mut rng = ChaCha8Rng::seed_from_u64(seed as u64);
    let mut next = 0;
    let values: Float64Chunked =
        polars::prelude::arity::unary_elementwise(columns[0].i64()?, |index| {
            let index = index?;
            if index != next {
                // Each f64 consumes two words. A batch may start at any offset.
                rng.set_word_pos(index as u128 * 2);
            }
            next = index + 1;
            Some(rng.gen::<f64>())
        });
    Ok(values.into_column())
}

const GRAPH_BUILTINS: [&LazyLock<Builtin>; 49] = [
    &REMAINDER,
    &FLOW_EQUAL,
    &SCALAR_ORDER,
    &FLOW_TRUTH,
    &CYPHER_BOOL,
    &FLOW_CONTAINS,
    &CYPHER_CONTAINS,
    &FLOW_STARTS_WITH,
    &CYPHER_STARTS_WITH,
    &FLOW_ENDS_WITH,
    &CYPHER_ENDS_WITH,
    &FLOW_MATCH_COUNT,
    &FLOW_SLICE_BOUND,
    &FLOW_INDEX,
    &LIST_INPUT,
    &COMPREHENSION_INPUT,
    &FLOW_SPLIT,
    &CYPHER_SPLIT,
    &FLOW_JOIN,
    &MATH_INPUT,
    &POWER,
    &FLOW_NUMBER,
    &FLOW_TO_STRING,
    &VALUE_TYPE,
    &FORMAT_PART,
    &LITERAL_REPLACE,
    &SUBSTRING_BOUND,
    &EDGE_LENGTH,
    &FLOW_SUBSTRING,
    &FLOW_SUFFIX,
    &TO_INTEGER,
    &TO_FLOAT,
    &PROPERTY_KEYS,
    &CYPHER_EQUAL,
    &FLOW_IN,
    &RANDOM,
    &DURATION,
    &INSTANT,
    &CLOCK,
    &FORMAT_JSON,
    &TO_BOOLEAN,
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
                .chain(PROBES.iter().map(|(_, probe)| *probe))
                .chain([
                    &logic::JSON_PROBE,
                    &SUM_SELECTED,
                    &FLOW_MATCH_PREFIX,
                    &temporal::LEGACY_INSTANT,
                    &temporal::INSTANT_PROBE,
                    &temporal::CLOCK_PROBE,
                    &temporal::DURATION_PROBE,
                    &strings::FLOW_SUBSTRING_PROBE,
                    &strings::FLOW_SUFFIX_PROBE,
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

// FlowQuery indexes an array by property name. Keep only element keys,
// leaving the actual lookup, nulls and element dtype to Polars list.get.
pub(crate) static FLOW_INDEX: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.flow.list_index.v1",
    arity: 1,
    implementation: Arc::new(BaseColumnUdf::new(
        flow_index,
        |_: &Schema, fields: &[Field]| Ok(Field::new(fields[0].name().clone(), DataType::Int64)),
    )),
});

fn flow_index(columns: &mut [Column]) -> PolarsResult<Column> {
    use polars::prelude::{arity::unary_elementwise, Int64Chunked};
    let input = &columns[0];
    let indices: Int64Chunked = match input.dtype() {
        DataType::String => unary_elementwise(input.str()?, |key| {
            let key = key?;
            match key.as_bytes() {
                b"0" => Some(0),
                [b'1'..=b'9', ..] => key
                    .parse::<u32>()
                    .ok()
                    .filter(|&n| n < u32::MAX)
                    .map(i64::from),
                _ => None,
            }
        }),
        dtype if dtype.is_primitive_numeric() => {
            // Every array index (0 through 2^32 - 2) is exact in Float64.
            let numbers = input.cast(&DataType::Float64)?;
            unary_elementwise(numbers.f64()?, |value| {
                let n = value?;
                ((0.0..f64::from(u32::MAX)).contains(&n) && n.fract() == 0.0).then_some(n as i64)
            })
        }
        _ => {
            return Ok(Column::full_null(
                input.name().clone(),
                input.len(),
                &DataType::Int64,
            ))
        }
    };
    Ok(indices.into_column())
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

fn range_builtin(name: &'static str, strict: bool) -> Builtin {
    Builtin {
        name,
        arity: 2,
        implementation: Arc::new(BaseColumnUdf::new(
            move |columns: &mut [Column]| range(columns, strict),
            range_field,
        )),
    }
}

// Only the element type is known at planning time. Either endpoint can
// still be null, including when a CASE or coalesce arm is masked.
fn range_field(_: &Schema, fields: &[Field]) -> PolarsResult<Field> {
    let mut inner = DataType::Int64;
    for field in fields {
        let dtype = field.dtype().clone().materialize_unknown(false)?;
        if dtype.is_float() {
            inner = DataType::Float64;
        }
    }
    Ok(Field::new(
        fields[0].name().clone(),
        DataType::List(Box::new(inner)),
    ))
}

// FlowQuery range.ts uses Array.from with length end - start + 1.
// Keep integral bounds exact and avoid incrementing the maximum Int64.
fn range(columns: &[Column], strict: bool) -> PolarsResult<Column> {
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
    let floating = left.dtype().is_float() || right.dtype().is_float();
    if !left.dtype().is_primitive_numeric() || !right.dtype().is_primitive_numeric() {
        // FlowQuery evaluates both arguments, then checks for a missing
        // endpoint before rejecting a non-number. Never parse numeric text.
        if strict && (left.is_not_null() & right.is_not_null()).any() {
            return Err(PolarsError::InvalidOperation(
                "range expects numeric endpoints".into(),
            ));
        }
        let inner = if floating {
            DataType::Float64
        } else {
            DataType::Int64
        };
        return Ok(Column::full_null(
            left.name().clone(),
            len,
            &DataType::List(Box::new(inner)),
        ));
    }
    if floating {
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
                    if strict {
                        return Err(too_long());
                    }
                    out.append_null();
                    continue;
                }
                out.append_values_iter((0..count as u32).map(|n| start + f64::from(n)));
            } else {
                out.append_null();
            }
        }
        Ok(out.finish().into_column())
    } else {
        // UInt64 and Int128 can exceed Int64. Report overflow only for
        // a present pair in the strict evaluation, never in a branch probe.
        let a = left.cast(&DataType::Int64)?;
        let b = right.cast(&DataType::Int64)?;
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
                    if strict {
                        return Err(too_long());
                    }
                    out.append_null();
                    continue;
                }
                out.append_values_iter(start..=end);
            } else if strict && !left.get(i)?.is_null() && !right.get(j)?.is_null() {
                return Err(PolarsError::InvalidOperation(
                    "range endpoint exceeds Int64".into(),
                ));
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
            Ok(Field::new(field.name().clone(), DataType::List(inner)))
        }
        _ => Err(PolarsError::InvalidOperation(
            "sum expects a numeric list".into(),
        )),
    }
}

fn sum_input(columns: &mut [Column]) -> PolarsResult<Column> {
    let items = &columns[0];
    if items.null_count() != 0 {
        let missing = match columns.get(1) {
            Some(active) => (&items.is_null() & active.bool()?).any(),
            None => true,
        };
        if missing {
            return Err(PolarsError::InvalidOperation(
                "invalid null list for sum".into(),
            ));
        }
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

pub(crate) static TO_INTEGER: LazyLock<Builtin> =
    LazyLock::new(|| cypher_number("organon.cypher.to_integer.v1", DataType::Int64));
pub(crate) static TO_FLOAT: LazyLock<Builtin> =
    LazyLock::new(|| cypher_number("organon.cypher.to_float.v1", DataType::Float64));

fn cypher_number(name: &'static str, target: DataType) -> Builtin {
    let output = target.clone();
    Builtin {
        name,
        arity: 1,
        implementation: Arc::new(BaseColumnUdf::new(
            move |columns: &mut [Column]| {
                let input = &columns[0];
                if input.dtype() != &DataType::String {
                    return input.cast(&target);
                }
                use polars::prelude::{arity::unary_elementwise, Float64Chunked, Int64Chunked};
                let text = input.str()?;
                if target == DataType::Int64 {
                    let numbers: Int64Chunked =
                        unary_elementwise(text, |s| parse_integer(s?.trim()));
                    Ok(numbers.into_column())
                } else {
                    let numbers: Float64Chunked =
                        unary_elementwise(text, |s| s?.trim().parse().ok());
                    Ok(numbers.into_column())
                }
            },
            move |_: &Schema, fields: &[Field]| {
                let input = fields[0].dtype();
                if !input.is_primitive_numeric()
                    && !matches!(input, DataType::String | DataType::Null)
                {
                    return Err(PolarsError::InvalidOperation(
                        format!("{name} expects a number or String, got {input}").into(),
                    ));
                }
                Ok(Field::new(fields[0].name().clone(), output.clone()))
            },
        )),
    }
}

// Keep the integer part exact even when the full decimal would round in f64.
fn parse_integer(text: &str) -> Option<i64> {
    if !text.contains(['e', 'E']) {
        let Some((integer, fraction)) = text.split_once('.') else {
            return text.parse().ok();
        };
        if !fraction.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        if matches!(integer, "" | "-" | "+") {
            return (!fraction.is_empty()).then_some(0);
        }
        return integer.parse().ok();
    }
    let value = text.parse::<f64>().ok()?.trunc();
    // 2^63 is the first nonrepresentable positive i64.
    ((i64::MIN as f64..-(i64::MIN as f64)).contains(&value)).then_some(value as i64)
}

// A Link's stored type requires a graph binding. A record with fields named
// "type" and "startNode" is still an ordinary value in the DataFrame.
pub(crate) static VALUE_TYPE: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.flow.value_type.v1",
    arity: 1,
    implementation: Arc::new(BaseColumnUdf::new(
        |columns: &mut [Column]| {
            use polars::prelude::StringChunked;
            let input = &columns[0];
            let kind = match input.dtype() {
                DataType::Null => "null",
                DataType::Boolean => "boolean",
                DataType::String => "string",
                t if t.is_primitive_numeric() => "number",
                t if super::property_map::value_dtype(t).is_some() => "object",
                DataType::List(_) => "array",
                DataType::Struct(_)
                | DataType::Date
                | DataType::Datetime(..)
                | DataType::Time
                | DataType::Duration(_) => "object",
                t => {
                    return Err(PolarsError::InvalidOperation(
                        format!("unsupported graph value type {t}").into(),
                    ))
                }
            };
            let values: StringChunked = input
                .is_null()
                .iter()
                .map(|missing| if missing == Some(true) { "null" } else { kind })
                .collect();
            Ok(values.into_column().with_name(input.name().clone()))
        },
        |_: &Schema, fields: &[Field]| Ok(Field::new(fields[0].name().clone(), DataType::String)),
    )),
});

fn broadcast_len(columns: &[Column]) -> PolarsResult<usize> {
    let len = columns
        .iter()
        .map(Column::len)
        .find(|&n| n != 1)
        .unwrap_or(1);
    if columns.iter().any(|c| c.len() != 1 && c.len() != len) {
        return Err(PolarsError::ShapeMismatch("argument lengths differ".into()));
    }
    Ok(len)
}
