//! FlowQuery's numeric text grammar. The final Float64 or Int64 cast is
//! a Polars expression, so an already typed integer keeps its precision.
use super::{
    Arc, BaseColumnUdf, Builtin, Column, DataType, Field, IntoColumn, LazyLock, PolarsError,
    PolarsResult, Schema,
};
use polars::prelude::{arity::try_unary_elementwise, Float64Chunked};

// Shared with trim(). ECMAScript includes U+FEFF and excludes U+0085.
pub(crate) const FLOW_WHITESPACE: &str = "\t\n\u{b}\u{c}\r \u{a0}\u{1680}\u{2000}\u{2001}\u{2002}\u{2003}\u{2004}\u{2005}\u{2006}\u{2007}\u{2008}\u{2009}\u{200a}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}\u{feff}";

pub(crate) static FLOW_NUMBER: LazyLock<Builtin> =
    LazyLock::new(|| number("organon.flow.number.v1", true));
// Used only for the masks that determine which branch reaches a value.
pub(super) static NUMBER_PROBE: LazyLock<Builtin> =
    LazyLock::new(|| number("organon.flow.number_probe.v1", false));

fn number(name: &'static str, strict: bool) -> Builtin {
    Builtin {
        name,
        arity: 1,
        implementation: Arc::new(BaseColumnUdf::new(
            move |columns: &mut [Column]| {
                let input = &columns[0];
                if input.dtype() != &DataType::String {
                    return Ok(input.clone());
                }
                let numbers: Float64Chunked = try_unary_elementwise(input.str()?, |text| {
                    let Some(text) = text else { return Ok(None) };
                    match parse(text) {
                        None if strict => {
                            let mut preview: String = text.chars().take(64).collect();
                            if preview.len() < text.len() {
                                preview.push('…');
                            }
                            Err(PolarsError::InvalidOperation(
                                format!(
                                    "invalid numeric text {preview:?} for toFloat or toInteger"
                                )
                                .into(),
                            ))
                        }
                        value => Ok(value),
                    }
                })?;
                Ok(numbers.into_column())
            },
            |_: &Schema, fields: &[Field]| -> PolarsResult<Field> {
                let input = fields[0].dtype().clone().materialize_unknown(false)?;
                let output = match input {
                    DataType::String => DataType::Float64,
                    DataType::Null | DataType::Boolean => input,
                    _ if input.is_primitive_numeric() => input,
                    _ => return Err(PolarsError::InvalidOperation(
                        format!("toFloat and toInteger expect numeric, Boolean or text input, got {input}").into(),
                    )),
                };
                Ok(Field::new(fields[0].name().clone(), output))
            },
        )),
    }
}

fn parse(text: &str) -> Option<f64> {
    let s = text.trim_matches(|c: char| FLOW_WHITESPACE.contains(c));
    match s {
        "" => return Some(0.0),
        "Infinity" | "+Infinity" => return Some(f64::INFINITY),
        "-Infinity" => return Some(f64::NEG_INFINITY),
        _ => {}
    }
    // A sign is legal only on decimal inputs and Infinity. Rust's parser
    // also accepts NaN and case-insensitive inf, which Number(text) rejects.
    match s.as_bytes() {
        [b'0', b'x' | b'X', digits @ ..] => radix_number(digits, 4),
        [b'0', b'o' | b'O', digits @ ..] => radix_number(digits, 3),
        [b'0', b'b' | b'B', digits @ ..] => radix_number(digits, 1),
        [b'+' | b'-', b'0'..=b'9' | b'.', ..] | [b'0'..=b'9' | b'.', ..] => s.parse().ok(),
        _ => None,
    }
}

// Keep more than the 53 significant bits of a double. When the next digit
// no longer fits, the low bit records whether any discarded bit was set.
// The cast then rounds once, including halfway cases, before exact scaling.
fn radix_number(digits: &[u8], bits: u32) -> Option<f64> {
    if digits.is_empty() {
        return None;
    }
    let mut high = 0u64;
    let mut scale = 0;
    for &byte in digits {
        let digit = (byte as char).to_digit(1 << bits)?;
        if high <= u64::MAX >> bits {
            high = (high << bits) | u64::from(digit);
        } else {
            high |= u64::from(digit != 0);
            // Continue validating bytes even when the result must overflow.
            scale = (scale + bits as i32).min(f64::MAX_EXP);
        }
    }
    Some((high as f64) * 2f64.powi(scale))
}

// RangeLookup chooses the default before Array.slice coerces the bound.
// Null here means use the caller's default (zero for start, length for end).
pub(crate) static FLOW_SLICE_BOUND: LazyLock<Builtin> =
    LazyLock::new(|| slice_bound("organon.flow.slice_bound.v1", true));
pub(super) static SLICE_BOUND_PROBE: LazyLock<Builtin> =
    LazyLock::new(|| slice_bound("organon.flow.slice_bound_probe.v1", false));

fn slice_bound(name: &'static str, strict: bool) -> Builtin {
    Builtin {
        name,
        arity: 2,
        implementation: Arc::new(BaseColumnUdf::new(
            move |columns: &mut [Column]| slice_positions(&columns[0], &columns[1], strict),
            |_: &Schema, fields: &[Field]| {
                Ok(Field::new(fields[0].name().clone(), DataType::Int64))
            },
        )),
    }
}

fn slice_positions(bound: &Column, lengths: &Column, strict: bool) -> PolarsResult<Column> {
    use polars::prelude::{arity::broadcast_binary_elementwise, Int64Chunked};
    let sizes = lengths.u32()?;
    // Truncate before testing the sign, so -0.9 names the beginning.
    // Clamp before the integer cast, including for infinite bounds.
    let position = |n: f64, len: u32| {
        let len = f64::from(len);
        let n = n.trunc();
        (if n < 0.0 { len + n } else { n }).clamp(0.0, len) as i64
    };
    let positions: Int64Chunked = match bound.dtype() {
        DataType::String => broadcast_binary_elementwise(
            bound.str()?,
            sizes,
            |text: Option<&str>, len: Option<u32>| {
                let text = text?;
                if text.is_empty() {
                    return None;
                }
                // A nonempty string is present even when it parses to zero or NaN.
                Some(position(parse(text).unwrap_or(0.0), len?))
            },
        ),
        dtype if dtype.is_primitive_numeric() || *dtype == DataType::Boolean => {
            let numbers = bound.cast(&DataType::Float64)?;
            broadcast_binary_elementwise(
                numbers.f64()?,
                sizes,
                |value: Option<f64>, len: Option<u32>| {
                    let n = value?;
                    if n == 0.0 || n.is_nan() {
                        return None;
                    }
                    Some(position(n, len?))
                },
            )
        }
        _ => {
            if strict && (bound.is_not_null() & lengths.is_not_null()).any() {
                return Err(PolarsError::InvalidOperation(
                    "slice bounds must be numeric, Boolean or text".into(),
                ));
            }
            let len = if bound.len() == 1 {
                lengths.len()
            } else {
                bound.len()
            };
            return Ok(Column::full_null(
                bound.name().clone(),
                len,
                &DataType::Int64,
            ));
        }
    };
    Ok(positions.into_column())
}
