//! openCypher string bounds and literal replacement, plus FlowQuery UTF-16 indexing.
use super::{
    broadcast_len, Arc, BaseColumnUdf, Builtin, Column, DataType, Expr, Field, IntoColumn,
    LazyLock, PolarsError, PolarsResult, Schema,
};
use polars::prelude::{
    arity::broadcast_try_binary_elementwise, ChunkApply, Int64Chunked, StringChunked,
};
use std::borrow::Cow;

pub(crate) static SUBSTRING_BOUND: LazyLock<Builtin> =
    LazyLock::new(|| checked_bound("organon.cypher.substring_bound.v1", 0));
pub(crate) static EDGE_LENGTH: LazyLock<Builtin> =
    LazyLock::new(|| checked_bound("organon.cypher.edge_length.v1", 1));

fn check_types(fields: &[Field]) -> PolarsResult<()> {
    if !matches!(fields[0].dtype(), DataType::String | DataType::Null) {
        return Err(PolarsError::InvalidOperation(
            "expected a string to slice".into(),
        ));
    }
    if fields[1..]
        .iter()
        .any(|f| !f.dtype().is_integer() && f.dtype() != &DataType::Null)
    {
        return Err(PolarsError::InvalidOperation(
            "string bounds must be integers".into(),
        ));
    }
    Ok(())
}

// Keep the actual slice, head and tail operations in the native Polars DSL.
// SQL-style null propagation of the source takes precedence over invalid bounds.
fn checked_bound(name: &'static str, min: i64) -> Builtin {
    Builtin {
        name,
        arity: 2,
        implementation: Arc::new(BaseColumnUdf::new(
            move |columns: &mut [Column]| {
                let text = columns[0].cast(&DataType::String)?;
                let bound = columns[1].cast(&DataType::Int64)?;
                let values: Int64Chunked =
                    broadcast_try_binary_elementwise(text.str()?, bound.i64()?, |s, n| {
                        if s.is_none() {
                            return Ok(None);
                        }
                        match n {
                            Some(n) if n >= min => Ok(Some(n)),
                            _ => Err(PolarsError::InvalidOperation(if min == 0 {
                                "substring start and length must be non-null, non-negative integers"
                                    .into()
                            } else {
                                "left and right require a positive integer length".into()
                            })),
                        }
                    })?;
                Ok(values.into_column())
            },
            |_: &Schema, fields: &[Field]| {
                check_types(fields)?;
                Ok(Field::new(fields[0].name().clone(), DataType::Int64))
            },
        )),
    }
}

pub(crate) static FLOW_SUBSTRING: LazyLock<Builtin> =
    LazyLock::new(|| flow_slice("organon.flow.substring.v1", 3, true));
pub(crate) static FLOW_SUFFIX: LazyLock<Builtin> =
    LazyLock::new(|| flow_slice("organon.flow.substring_from.v1", 2, true));

pub(super) static FLOW_SUBSTRING_PROBE: LazyLock<Builtin> =
    LazyLock::new(|| flow_slice("organon.flow.substring_probe.v1", 3, false));
pub(super) static FLOW_SUFFIX_PROBE: LazyLock<Builtin> =
    LazyLock::new(|| flow_slice("organon.flow.substring_from_probe.v1", 2, false));

// CASE and coalesce inspect the original condition on every row to build
// their masks. Only this copy can tolerate an invalid bound on a skipped row.
pub(crate) fn string_slice_probe(expr: Expr) -> Expr {
    let Expr::AnonymousFunction { ref input, .. } = expr else {
        return expr;
    };
    if SUBSTRING_BOUND.matches(&expr) || EDGE_LENGTH.matches(&expr) {
        // Polars slice rejects negative lengths even during a probe.
        return input[1]
            .clone()
            .cast(DataType::UInt64)
            .cast(DataType::Int64);
    }
    if FLOW_SUBSTRING.matches(&expr) {
        return FLOW_SUBSTRING_PROBE.call(input.clone());
    }
    if FLOW_SUFFIX.matches(&expr) {
        return FLOW_SUFFIX_PROBE.call(input.clone());
    }
    expr
}

fn flow_slice(name: &'static str, arity: usize, strict: bool) -> Builtin {
    Builtin {
        name,
        arity,
        implementation: Arc::new(BaseColumnUdf::new(
            move |columns: &mut [Column]| flow_substring(columns, strict),
            |_: &Schema, fields: &[Field]| {
                check_types(fields)?;
                Ok(Field::new(fields[0].name().clone(), DataType::String))
            },
        )),
    }
}

fn flow_substring(columns: &mut [Column], strict: bool) -> PolarsResult<Column> {
    let len = broadcast_len(columns)?;
    let source = columns[0].cast(&DataType::String)?;
    let text = source.str()?;
    let start = columns[1].cast(&DataType::Int64)?;
    let length = columns
        .get(2)
        .map(|c| c.cast(&DataType::Int64))
        .transpose()?;
    let integer = |c: &Column, i| {
        c.i64()?
            .get(if c.len() == 1 { 0 } else { i })
            .ok_or_else(|| {
                PolarsError::InvalidOperation("substring requires non-null integer bounds".into())
            })
    };
    let slice = |i| -> PolarsResult<Option<&str>> {
        let Some(s) = text.get(if text.len() == 1 { 0 } else { i }) else {
            return Ok(None);
        };
        let a = integer(&start, i)?;
        let b = match &length {
            Some(n) => a.saturating_add(integer(n, i)?),
            None => i64::MAX,
        };
        // JavaScript clamps each endpoint before swapping them.
        let lo = a.min(b).max(0) as u64;
        let hi = a.max(b).max(0) as u64;
        utf16_slice(s, lo, hi).map(Some)
    };
    let result: PolarsResult<StringChunked> = (0..len)
        .map(|i| match slice(i) {
            Err(PolarsError::InvalidOperation(_)) if !strict => Ok(None),
            result => result,
        })
        .collect();
    Ok(result?.into_column().with_name(source.name().clone()))
}

// Translate both offsets in one pass without allocating a UTF-16 copy.
// An empty range never produces an unpaired surrogate, even inside a pair.
fn utf16_slice(s: &str, lo: u64, hi: u64) -> PolarsResult<&str> {
    if lo == hi || lo >= s.len() as u64 {
        return Ok("");
    }
    if s.is_ascii() {
        return Ok(&s[lo as usize..hi.min(s.len() as u64) as usize]);
    }
    let mut units = 0;
    let mut start = s.len();
    for (i, ch) in s.char_indices() {
        if units == lo {
            start = i;
        }
        if units == hi {
            return Ok(&s[start..i]);
        }
        if ch.len_utf16() == 2 && (lo == units + 1 || hi == units + 1) {
            return Err(PolarsError::InvalidOperation(
                "substring boundary splits a UTF-16 surrogate pair".into(),
            ));
        }
        units += ch.len_utf16() as u64;
    }
    Ok(&s[start..])
}

pub(crate) static LITERAL_REPLACE: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.cypher.literal_replace.v1",
    arity: 3,
    implementation: Arc::new(BaseColumnUdf::new(
        literal_replace,
        |_: &Schema, fields: &[Field]| {
            if fields
                .iter()
                .any(|f| !matches!(f.dtype(), DataType::String | DataType::Null))
            {
                return Err(PolarsError::InvalidOperation(
                    "replace expects three strings".into(),
                ));
            }
            Ok(Field::new(fields[0].name().clone(), DataType::String))
        },
    )),
});

fn literal_replace(columns: &mut [Column]) -> PolarsResult<Column> {
    use polars::prelude::StringNameSpaceImpl;
    let len = broadcast_len(columns)?;
    let [source, search, replacement] = &*columns else {
        return Err(PolarsError::InvalidOperation(
            "replace expects three strings".into(),
        ));
    };
    if [source, search, replacement]
        .iter()
        .any(|c| c.null_count() == c.len())
    {
        return Ok(Column::full_null(
            source.name().clone(),
            len,
            &DataType::String,
        ));
    }
    let text = source.str()?;
    let search = search.str()?;
    let replacement = replacement.str()?;
    // The Polars kernel reuses its buffer when both arguments are fixed.
    if search.len() == 1 && replacement.len() == 1 {
        if let (Some(pattern), Some(value)) = (search.get(0), replacement.get(0)) {
            return Ok(text.replace_literal_all(pattern, value)?.into_column());
        }
    }
    // Polars str.replace_all requires a scalar pattern. Cypher can also
    // supply the pattern and replacement from different fields on each row.
    let at = |c: &StringChunked, i| if c.len() == 1 { 0 } else { i };
    let values: StringChunked = (0..len)
        .map(|i| {
            Some(text.get(at(text, i))?.replace(
                search.get(at(search, i))?,
                replacement.get(at(replacement, i))?,
            ))
        })
        .collect();
    Ok(values.into_column().with_name(source.name().clone()))
}

// Use the same Arrow encoder as Polars struct.json_encode. Retain the
// outer validity so just the nulls inside a collection become JSON text.
pub(crate) static FLOW_TO_STRING: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.flow.to_string.v1",
    arity: 1,
    implementation: Arc::new(BaseColumnUdf::new(
        |columns: &mut [Column]| {
            use polars::prelude::CompatLevel;
            let input = &columns[0];
            if !input.dtype().is_nested() {
                let text = input.strict_cast(&DataType::String)?;
                if !input.dtype().is_float() {
                    return Ok(text);
                }
                return Ok(float_text(text.str()?).into_column());
            }
            let values = input.as_materialized_series();
            let chunks = (0..values.n_chunks()).map(|i| {
                let array = values.to_arrow(i, CompatLevel::newest());
                polars_json::json::write::serialize_to_utf8(&*array)
                    .with_validity(array.validity().cloned())
            });
            let encoded = StringChunked::from_chunk_iter(input.name().clone(), chunks);
            if [DataType::Float64, DataType::Float32, DataType::Float16]
                .iter()
                .any(|t| input.dtype().contains_dtype_recursive(t))
            {
                return Ok(encoded.apply_values(|s| render_json(s, 0)).into_column());
            }
            Ok(encoded.into_column())
        },
        |_: &Schema, fields: &[Field]| {
            let dtype = fields[0].dtype();
            if dtype.is_nested() && !json_supported(dtype) {
                return Err(PolarsError::InvalidOperation(
                    format!("toString cannot encode {dtype} as JSON").into(),
                ));
            }
            Ok(Field::new(fields[0].name().clone(), DataType::String))
        },
    )),
});

// The Polars JSON writer panics on unsupported Arrow types such as binary.
fn json_supported(dtype: &DataType) -> bool {
    match dtype {
        DataType::List(inner) | DataType::Array(inner, _) => json_supported(inner),
        DataType::Struct(fields) => fields.iter().all(|f| json_supported(f.dtype())),
        DataType::String | DataType::Boolean | DataType::Null => true,
        _ => dtype.is_primitive_numeric() || dtype.is_temporal(),
    }
}

fn float_text(text: &StringChunked) -> StringChunked {
    text.apply_values(flow_float)
}

// Polars casts and its JSON writer both use zmij's shortest digits.
// Change the decimal point placement without rounding the value again.
fn flow_float(s: &str) -> Cow<'_, str> {
    match s {
        "-0.0" | "-0" => return "0".into(),
        "inf" => return "Infinity".into(),
        "-inf" => return "-Infinity".into(),
        _ => {}
    }
    let Some((mantissa, exponent)) = s.split_once('e') else {
        return s.strip_suffix(".0").unwrap_or(s).into();
    };
    let Ok(exp @ -6..=20) = exponent.parse::<i32>() else {
        return s.into();
    };
    let mut result = String::with_capacity(25);
    let unsigned = mantissa.strip_prefix('-').unwrap_or(mantissa);
    if unsigned != mantissa {
        result.push('-');
    }
    let digits = unsigned.chars().filter(|&c| c != '.');
    if exp < 0 {
        result.push_str("0.");
        result.extend(std::iter::repeat_n('0', (-exp - 1) as usize));
        result.extend(digits);
    } else {
        let point = result.len() + exp as usize + 1;
        result.extend(digits);
        if point < result.len() {
            result.insert(point, '.');
        } else {
            result.extend(std::iter::repeat_n('0', point - result.len()));
        }
    }
    result.into()
}

// Input is compact Polars JSON. Keep strings (including keys) and empty
// containers whole. Indent in the same pass to preserve field order and
// numeric digits even for values outside serde_json's integer range.
pub(super) fn render_json(s: &str, width: usize) -> Cow<'_, str> {
    static TOKENS: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(
            r#""(?:[^"\\]|\\.)*"|-?[0-9]+(?:\.[0-9]+)?(?:e[+-]?[0-9]+)?|\[\]|\{\}|[\[\]{},:]"#,
        )
        .expect("valid JSON token pattern")
    });
    if width == 0 && !s.contains(['.', 'e']) {
        return s.into();
    }
    let mut out = String::with_capacity(s.len());
    let mut indent = 0usize;
    let mut end = 0;
    let newline = |out: &mut String, spaces| {
        out.push('\n');
        out.extend(std::iter::repeat_n(' ', spaces));
    };
    for token in TOKENS.find_iter(s) {
        // Booleans and nulls pass through unchanged between tokens.
        out.push_str(&s[end..token.start()]);
        end = token.end();
        match token.as_str() {
            open @ ("[" | "{") if width > 0 => {
                out.push_str(open);
                indent += width;
                newline(&mut out, indent);
            }
            close @ ("]" | "}") if width > 0 => {
                indent = indent.saturating_sub(width);
                newline(&mut out, indent);
                out.push_str(close);
            }
            "," if width > 0 => {
                out.push(',');
                newline(&mut out, indent);
            }
            ":" if width > 0 => out.push_str(": "),
            n if matches!(n.as_bytes()[0], b'-' | b'0'..=b'9') => out.push_str(&flow_float(n)),
            other => out.push_str(other),
        }
    }
    out.push_str(&s[end..]);
    out.into()
}

// FlowQuery FString joins its children. A null part contributes no text,
// and an array joins its own elements with commas, preserving empty slots.
pub(crate) static FORMAT_PART: LazyLock<Builtin> = LazyLock::new(|| Builtin {
    name: "organon.flow.format_part.v1",
    arity: 1,
    implementation: Arc::new(BaseColumnUdf::new(
        |columns: &mut [Column]| {
            let input = &columns[0];
            Ok(display_parts(input.as_materialized_series())?
                .into_column()
                .with_name(input.name().clone()))
        },
        |_: &Schema, fields: &[Field]| {
            let mut kind = fields[0].dtype();
            while let DataType::List(inner) = kind {
                kind = inner;
            }
            if !kind.is_primitive_numeric()
                && !matches!(kind, DataType::String | DataType::Boolean | DataType::Null)
            {
                return Err(PolarsError::InvalidOperation(
                    "formatted strings accept scalar values and Lists. Select a field or use gql_stringify for records".into(),
                ));
            }
            Ok(Field::new(fields[0].name().clone(), DataType::String))
        },
    )),
});

fn display_parts(values: &polars::prelude::Series) -> PolarsResult<StringChunked> {
    // Array.join uses the ordinary JavaScript object spelling for records.
    // FORMAT_PART checks its own narrower input types before calling us.
    if matches!(values.dtype(), DataType::Struct(_)) {
        return Ok(values
            .is_not_null()
            .no_null_iter()
            .map(|present| if present { "[object Object]" } else { "" })
            .collect());
    }
    if matches!(values.dtype(), DataType::List(_)) {
        return values
            .list()?
            .amortized_iter()
            .map(|list| {
                let Some(list) = list else {
                    return Ok(String::new());
                };
                let parts = display_parts(list.as_ref())?;
                let mut text = String::new();
                for (i, part) in parts.no_null_iter().enumerate() {
                    if i != 0 {
                        text.push(',');
                    }
                    text.push_str(part);
                }
                Ok(text)
            })
            .collect();
    }
    let strings = values.cast(&DataType::String)?;
    let text = strings.str()?;
    let text = if values.dtype().is_float() {
        float_text(text)
    } else {
        text.clone()
    };
    if text.null_count() == 0 {
        return Ok(text);
    }
    Ok(text.iter().map(Option::unwrap_or_default).collect())
}

pub(crate) static FLOW_JOIN: LazyLock<Builtin> =
    LazyLock::new(|| join("organon.flow.join.v1", true));
pub(super) static JOIN_PROBE: LazyLock<Builtin> =
    LazyLock::new(|| join("organon.flow.join_probe.v1", false));

fn join(name: &'static str, strict: bool) -> Builtin {
    Builtin {
        name,
        arity: 2,
        implementation: Arc::new(BaseColumnUdf::new(
            move |columns: &mut [Column]| flow_join(columns, strict),
            |_: &Schema, fields: &[Field]| {
                Ok(Field::new(fields[0].name().clone(), DataType::String))
            },
        )),
    }
}

fn flow_join(columns: &[Column], strict: bool) -> PolarsResult<Column> {
    use polars::prelude::{ChunkExpandAtIndex, IntoSeries, ListNameSpaceImpl};

    let len = broadcast_len(columns)?;
    let items = &columns[0];
    let separator = &columns[1];
    let missing = || Column::full_null(items.name().clone(), len, &DataType::String);
    if len == 0 || items.null_count() == items.len() {
        return Ok(missing());
    }
    let (Ok(lists), Ok(separators)) = (items.list(), separator.str()) else {
        return if strict {
            Err(PolarsError::InvalidOperation(
                "join expects a list and a non-null string separator".into(),
            ))
        } else {
            Ok(missing())
        };
    };

    // Convert the flat child column once. The outer validity bitmap keeps
    // missing lists distinct from empty lists and from lists of nulls.
    let parts = lists.apply_to_inner(&|s| Ok(display_parts(&s)?.into_series()))?;
    let parts = if parts.len() == 1 && len != 1 {
        parts.new_from_index(0, len)
    } else {
        parts
    };
    let result = parts.lst_join(separators, false)?;
    // Every element is now text. Only a null separator can add a null row.
    if strict && result.null_count() != parts.null_count() {
        return Err(PolarsError::InvalidOperation(
            "join expects a non-null string separator".into(),
        ));
    }
    Ok(result.into_column().with_name(items.name().clone()))
}

#[derive(Clone, Copy, PartialEq)]
enum SplitMode {
    Flow,
    Cypher,
    Probe,
}

pub(crate) static FLOW_SPLIT: LazyLock<Builtin> =
    LazyLock::new(|| split("organon.flow.split.v1", SplitMode::Flow));
pub(crate) static CYPHER_SPLIT: LazyLock<Builtin> =
    LazyLock::new(|| split("organon.cypher.split.v1", SplitMode::Cypher));
pub(super) static SPLIT_PROBE: LazyLock<Builtin> =
    LazyLock::new(|| split("organon.split_probe.v1", SplitMode::Probe));

fn split(name: &'static str, mode: SplitMode) -> Builtin {
    Builtin {
        name,
        arity: 2,
        implementation: Arc::new(BaseColumnUdf::new(
            move |columns: &mut [Column]| split_text(columns, mode),
            |_: &Schema, fields: &[Field]| {
                Ok(Field::new(
                    fields[0].name().clone(),
                    DataType::List(Box::new(DataType::String)),
                ))
            },
        )),
    }
}

fn split_text(columns: &[Column], mode: SplitMode) -> PolarsResult<Column> {
    use polars::prelude::{ChunkExpandAtIndex, StringNameSpaceImpl};

    let len = broadcast_len(columns)?;
    let source = &columns[0];
    let separator = &columns[1];
    let missing = || {
        Column::full_null(
            source.name().clone(),
            len,
            &DataType::List(Box::new(DataType::String)),
        )
    };
    if len == 0
        || source.null_count() == source.len()
        || (mode == SplitMode::Cypher && separator.null_count() == separator.len())
    {
        return Ok(missing());
    }
    let (Ok(text), Ok(separators)) = (source.str(), separator.str()) else {
        return if mode == SplitMode::Probe {
            Ok(missing())
        } else {
            Err(PolarsError::InvalidOperation(
                "split expects text and a non-null string separator".into(),
            ))
        };
    };

    // In Polars 0.55.2 only the scalar-source branch uses str::split("")
    // with extra empty fields. Expand that input so every row uses the
    // same Unicode scalar splitting rule as a constant empty separator.
    let expanded;
    let text = if text.len() == 1 && len > 1 {
        expanded = text.new_from_index(0, len);
        &expanded
    } else {
        text
    };
    let parts = text.split(separators)?;
    // A null source always yields null. Only Cypher also permits a null
    // separator alongside present text. Probes suppress errors on skipped rows.
    if mode == SplitMode::Flow && parts.null_count() != text.null_count() {
        return Err(PolarsError::InvalidOperation(
            "split expects a non-null string separator".into(),
        ));
    }
    Ok(parts.into_column().with_name(source.name().clone()))
}

#[derive(Clone, Copy)]
enum StringPredicate {
    Contains,
    StartsWith,
    EndsWith,
}

pub(crate) static FLOW_CONTAINS: LazyLock<Builtin> =
    LazyLock::new(|| string_predicate("organon.flow.contains.v1", StringPredicate::Contains, true));
pub(crate) static CYPHER_CONTAINS: LazyLock<Builtin> = LazyLock::new(|| {
    string_predicate(
        "organon.cypher.contains.v1",
        StringPredicate::Contains,
        false,
    )
});
pub(crate) static FLOW_STARTS_WITH: LazyLock<Builtin> = LazyLock::new(|| {
    string_predicate(
        "organon.flow.starts_with.v1",
        StringPredicate::StartsWith,
        true,
    )
});
pub(crate) static CYPHER_STARTS_WITH: LazyLock<Builtin> = LazyLock::new(|| {
    string_predicate(
        "organon.cypher.starts_with.v1",
        StringPredicate::StartsWith,
        false,
    )
});
pub(crate) static FLOW_ENDS_WITH: LazyLock<Builtin> = LazyLock::new(|| {
    string_predicate("organon.flow.ends_with.v1", StringPredicate::EndsWith, true)
});
pub(crate) static CYPHER_ENDS_WITH: LazyLock<Builtin> = LazyLock::new(|| {
    string_predicate(
        "organon.cypher.ends_with.v1",
        StringPredicate::EndsWith,
        false,
    )
});

fn string_predicate(name: &'static str, predicate: StringPredicate, strict: bool) -> Builtin {
    Builtin {
        name,
        arity: 2,
        implementation: Arc::new(BaseColumnUdf::new(
            move |columns: &mut [Column]| {
                use polars::prelude::BinaryNameSpaceImpl;
                let len = broadcast_len(columns)?;
                let [text, search] = columns else {
                    return Err(PolarsError::InvalidOperation(
                        "expected two string operands".into(),
                    ));
                };
                let (Ok(texts), Ok(terms)) = (text.str(), search.str()) else {
                    // FlowQuery checks for a null pair before checking types.
                    // CASE and coalesce also mask unselected inputs with null.
                    if strict && len != 0 && (text.is_not_null() & search.is_not_null()).any() {
                        let op = match predicate {
                            StringPredicate::Contains => "CONTAINS",
                            StringPredicate::StartsWith => "STARTS WITH",
                            StringPredicate::EndsWith => "ENDS WITH",
                        };
                        return Err(PolarsError::InvalidOperation(
                            format!("{op} requires string operands").into(),
                        ));
                    }
                    return Ok(Column::full_null(
                        text.name().clone(),
                        len,
                        &DataType::Boolean,
                    ));
                };
                // Both operands are valid UTF-8. Polars can search their byte
                // views literally without interpreting punctuation as regex.
                let (texts, terms) = (texts.as_binary(), terms.as_binary());
                let result = match predicate {
                    StringPredicate::Contains => texts.contains_chunked(&terms),
                    StringPredicate::StartsWith => texts.starts_with_chunked(&terms),
                    StringPredicate::EndsWith => texts.ends_with_chunked(&terms),
                }?;
                Ok(result.into_column())
            },
            |_: &Schema, fields: &[Field]| {
                Ok(Field::new(fields[0].name().clone(), DataType::Boolean))
            },
        )),
    }
}
