//! Three-valued equality for graph predicates. Leave ordinary Polars equality intact.
use super::{
    Arc, BaseColumnUdf, Builtin, Column, DataType, Field, IntoColumn, LazyLock, PolarsError,
    PolarsResult, Schema,
};
use polars::prelude::{AnyValue, BooleanChunked, ChunkCompareEq, Series};

#[derive(Clone, Copy)]
enum Nulls {
    Unknown,
    Equal,
}

pub(crate) static CYPHER_EQUAL: LazyLock<Builtin> =
    LazyLock::new(|| equality("organon.cypher.equal.v1", Nulls::Unknown));
pub(crate) static FLOW_EQUAL: LazyLock<Builtin> =
    LazyLock::new(|| equality("organon.flow.equal.v1", Nulls::Equal));

fn equality(name: &'static str, nulls: Nulls) -> Builtin {
    Builtin {
        name,
        arity: 2,
        implementation: Arc::new(BaseColumnUdf::new(
            move |columns: &mut [Column]| evaluate(columns, nulls),
            |_: &Schema, fields: &[Field]| {
                Ok(Field::new(fields[0].name().clone(), DataType::Boolean))
            },
        )),
    }
}

fn evaluate(columns: &[Column], nulls: Nulls) -> PolarsResult<Column> {
    let len = super::broadcast_len(columns)?;
    let [left, right] = columns else {
        return Err(PolarsError::InvalidOperation(
            "equality needs two operands".into(),
        ));
    };
    let dtype = left.dtype();
    if dtype == right.dtype()
        && (dtype.is_integer() || matches!(dtype, DataType::String | DataType::Boolean))
    {
        let result = match nulls {
            Nulls::Unknown => left.equal(right)?,
            Nulls::Equal => left.equal_missing(right)?,
        };
        return Ok(result.into_column());
    }

    // Keep each side in its original type. A common supertype would turn
    // true into 1 or round an integer to the nearest representable float.
    let result: PolarsResult<BooleanChunked> = (0..len)
        .map(|i| {
            let a = left.get(if left.len() == 1 { 0 } else { i })?;
            let b = right.get(if right.len() == 1 { 0 } else { i })?;
            equal(a, b, nulls)
        })
        .collect();
    Ok(result?.into_column().with_name(left.name().clone()))
}

fn equal(a: AnyValue<'_>, b: AnyValue<'_>, nulls: Nulls) -> PolarsResult<Option<bool>> {
    if a.is_null() || b.is_null() {
        return Ok(match nulls {
            Nulls::Unknown => None,
            Nulls::Equal => Some(a.is_null() && b.is_null()),
        });
    }
    if let (AnyValue::List(left), AnyValue::List(right)) = (&a, &b) {
        return list_equal(left, right, nulls);
    }
    if matches!(a, AnyValue::Struct(..) | AnyValue::StructOwned(_))
        && matches!(b, AnyValue::Struct(..) | AnyValue::StructOwned(_))
    {
        return record_equal(a, b, nulls);
    }
    let matches = if a.is_float() && b.is_float() {
        // IEEE equality makes NaN unequal to itself and both zeroes equal.
        a.extract::<f64>() == b.extract::<f64>()
    } else if (a.is_integer() || a.is_float()) && (b.is_integer() || b.is_float()) {
        // Convert the integral float to the integer domain, never the reverse.
        if [&a, &b]
            .iter()
            .any(|v| v.is_float() && v.extract::<f64>().is_none_or(|f| f.fract() != 0.0))
        {
            return Ok(Some(false));
        }
        match (a.extract::<i128>(), b.extract::<i128>()) {
            (Some(x), Some(y)) => x == y,
            _ => a
                .extract::<u128>()
                .zip(b.extract::<u128>())
                .is_some_and(|(x, y)| x == y),
        }
    } else {
        a.dtype() == b.dtype() && a == b
    };
    Ok(Some(matches))
}

// A definite mismatch takes precedence over an unknown earlier comparison.
fn all_equal<'a, 'b>(
    nulls: Nulls,
    pairs: impl IntoIterator<Item = PolarsResult<(AnyValue<'a>, AnyValue<'b>)>>,
) -> PolarsResult<Option<bool>> {
    let mut result = Some(true);
    for pair in pairs {
        let (a, b) = pair?;
        match equal(a, b, nulls)? {
            Some(false) => return Ok(Some(false)),
            None => result = None,
            Some(true) => {}
        }
    }
    Ok(result)
}

fn record_equal(a: AnyValue<'_>, b: AnyValue<'_>, nulls: Nulls) -> PolarsResult<Option<bool>> {
    let (AnyValue::StructOwned(left), AnyValue::StructOwned(right)) =
        (a.into_static(), b.into_static())
    else {
        return Err(PolarsError::InvalidOperation("expected two records".into()));
    };
    if left.1.len() != right.1.len() {
        return Ok(Some(false));
    }
    let mut other: std::collections::HashMap<_, _> =
        right.1.iter().map(Field::name).zip(right.0).collect();
    let mut pairs = Vec::with_capacity(left.1.len());
    for (field, value) in left.1.iter().zip(left.0) {
        let Some(peer) = other.remove(field.name()) else {
            return Ok(Some(false));
        };
        pairs.push(Ok((value, peer)));
    }
    all_equal(nulls, pairs)
}

fn list_equal(left: &Series, right: &Series, nulls: Nulls) -> PolarsResult<Option<bool>> {
    if left.len() != right.len() {
        return Ok(Some(false));
    }
    let is_map = |items: &Series| {
        super::super::property_map::value_dtype(&DataType::List(Box::new(items.dtype().clone())))
            .is_some()
    };
    match (is_map(left), is_map(right)) {
        (true, true) => map_equal(left, right, nulls),
        (false, false) => all_equal(
            nulls,
            (0..left.len()).map(|i| Ok((left.get(i)?, right.get(i)?))),
        ),
        _ => Ok(Some(false)),
    }
}

fn map_equal(left: &Series, right: &Series, nulls: Nulls) -> PolarsResult<Option<bool>> {
    // Compare by key, independent of the order in which entries were written.
    let left = left.struct_()?;
    let right = right.struct_()?;
    let keys = right.field_by_name("key")?;
    let invalid = || PolarsError::InvalidOperation("Map keys must be present and unique".into());
    let mut index = std::collections::HashMap::with_capacity(keys.len());
    for (i, key) in keys.str()?.iter().enumerate() {
        if index.insert(key.ok_or_else(invalid)?, i).is_some() {
            return Err(invalid());
        }
    }
    let mut positions = Vec::with_capacity(keys.len());
    for key in left.field_by_name("key")?.str()?.iter() {
        let Some(j) = index.remove(key.ok_or_else(invalid)?) else {
            return Ok(Some(false));
        };
        positions.push(j);
    }
    let a = left.field_by_name("value")?;
    let b = right.field_by_name("value")?;
    all_equal(
        nulls,
        positions
            .into_iter()
            .enumerate()
            .map(|(i, j)| Ok((a.get(i)?, b.get(j)?))),
    )
}

pub(crate) static FLOW_IN: LazyLock<Builtin> =
    LazyLock::new(|| membership("organon.flow.in.v1", false));
pub(super) static FLOW_IN_PROBE: LazyLock<Builtin> =
    LazyLock::new(|| membership("organon.flow.in_probe.v1", true));

fn membership(name: &'static str, probe: bool) -> Builtin {
    Builtin {
        name,
        arity: 3,
        implementation: Arc::new(BaseColumnUdf::new(
            move |columns: &mut [Column]| contains(columns, probe),
            |_: &Schema, fields: &[Field]| {
                Ok(Field::new(fields[0].name().clone(), DataType::Boolean))
            },
        )),
    }
}

fn contains(columns: &[Column], probe: bool) -> PolarsResult<Column> {
    let len = super::broadcast_len(columns)?;
    let [items, value, policy] = columns else {
        return Err(PolarsError::InvalidOperation(
            "IN needs a list, value and policy".into(),
        ));
    };
    let strict = policy.bool()?;
    if !probe
        && len != 0
        && ((items.null_count() != 0 && (&items.is_null() & strict).any())
            || (!items.dtype().is_list() && (items.is_not_null() & policy.is_not_null()).any()))
    {
        return Err(PolarsError::InvalidOperation(
            "right operand of IN must be a list".into(),
        ));
    }
    let name = items.name().clone();
    let DataType::List(inner) = items.dtype() else {
        return Ok(Column::full_null(name, len, &DataType::Boolean));
    };
    // Preserve Polars' native lookup for matching types, including its
    // total equality for NaNs. Avoid a planner cast to a common supertype.
    if inner.as_ref() == value.dtype() && !value.dtype().is_null() {
        let result = polars_ops::prelude::is_in(
            value.as_materialized_series(),
            items.as_materialized_series(),
            true,
        )?;
        return Ok(result.into_column().with_name(name));
    }
    let result: PolarsResult<BooleanChunked> = (0..len)
        .map(|i| {
            let AnyValue::List(xs) = items.get(if items.len() == 1 { 0 } else { i })? else {
                return Ok(None);
            };
            let x = value.get(if value.len() == 1 { 0 } else { i })?;
            if x.is_null() {
                return Ok(Some(xs.null_count() > 0));
            }
            if inner.is_primitive_numeric() && (x.is_integer() || x.is_float()) {
                let nan = x.is_float() && x.extract::<f64>().is_some_and(f64::is_nan);
                for candidate in xs.iter() {
                    if (nan && candidate.extract::<f64>().is_some_and(f64::is_nan))
                        || equal(x.clone(), candidate, Nulls::Unknown)? == Some(true)
                    {
                        return Ok(Some(true));
                    }
                }
            }
            Ok(Some(false))
        })
        .collect();
    Ok(result?.into_column().with_name(name))
}

// Ordered comparisons are partial. Preserve the input types across Polars
// planning so large integers never become equal through float promotion.
pub(crate) static SCALAR_ORDER: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.scalar_order.v1",
    arity: 2,
    implementation: Arc::new(BaseColumnUdf::new(
        |columns: &mut [Column]| {
            let len = super::broadcast_len(columns)?;
            let (a, b) = (&columns[0], &columns[1]);
            let result: PolarsResult<polars::prelude::Int32Chunked> = (0..len)
                .map(|i| {
                    let x = a.get(if a.len() == 1 { 0 } else { i })?;
                    let y = b.get(if b.len() == 1 { 0 } else { i })?;
                    Ok(scalar_order(x, y).map(|ord| ord as i32))
                })
                .collect();
            Ok(result?.into_column().with_name(a.name().clone()))
        },
        |_: &Schema, fields: &[Field]| Ok(Field::new(fields[0].name().clone(), DataType::Int32)),
    )),
});

fn scalar_order(a: AnyValue<'_>, b: AnyValue<'_>) -> Option<std::cmp::Ordering> {
    use std::cmp::Ordering;
    if (a.is_integer() || a.is_float()) && (b.is_integer() || b.is_float()) {
        let x = a.extract::<f64>()?;
        let y = b.extract::<f64>()?;
        let rounded = x.partial_cmp(&y)?;
        if rounded != Ordering::Equal || (a.is_float() && b.is_float()) {
            return Some(rounded);
        }
        // Equal rounded values may straddle 2^53. Only integral values
        // can tie an integer. Compare in their original integer domain.
        if x < 0.0 {
            return Some(a.extract::<i128>().cmp(&b.extract::<i128>()));
        }
        // A nonnegative float outside u128 sorts after every integer.
        return Some(match (a.extract::<u128>(), b.extract::<u128>()) {
            (Some(x), Some(y)) => x.cmp(&y),
            (None, Some(_)) => Ordering::Greater,
            (Some(_), None) => Ordering::Less,
            _ => return None,
        });
    }
    match (a.dtype(), b.dtype()) {
        (DataType::Boolean, DataType::Boolean) | (DataType::String, DataType::String) => {
            a.partial_cmp(&b)
        }
        _ => None,
    }
}
