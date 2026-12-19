//! Parser-free graph authoring over BaseFrame's existing typed query IR.
//! Helpers construct values; Statement and Runner own execution.
use crate::collections::dataframe::{
    col, lit,
    pl::{DataType, DataTypeExpr, RoundMode, NULL},
    row_functions, when, GDSExpr,
};
use crate::collections::dataset::base_frame::gql_ir::{
    list_scope, AstNode, Direction, FileFormat, FileUri, LinkPattern, NodePattern,
};

/// LOAD JSON FROM a named LET binding AS a record variable.
/// Primitive rows expose their content through the `value` property.
pub fn gql_load(name: &str, variable: &str) -> AstNode {
    AstNode::LoadBinding {
        name: name.into(),
        variable: variable.into(),
    }
}

/// LOAD from an explicit local file:// URI. Use the value property for text or CSV.
pub fn gql_load_file(uri: impl Into<String>, format: FileFormat, variable: &str) -> AstNode {
    AstNode::LoadFile {
        uri: FileUri::Literal(uri.into()),
        format,
        variable: variable.into(),
    }
}

/// LOAD from the complete file:// URI supplied by a string argument on each run.
/// Pass the argument name without a leading dollar sign.
pub fn gql_load_file_arg(name: &str, format: FileFormat, variable: &str) -> AstNode {
    AstNode::LoadFile {
        uri: FileUri::Argument(name.into()),
        format,
        variable: variable.into(),
    }
}

/// Assemble a file:// URI once per execution from trusted string expressions.
/// Parts concatenate verbatim. Use explicit separators and gql_to_string for numbers.
pub fn gql_load_file_template(
    parts: impl IntoIterator<Item = GDSExpr>,
    format: FileFormat,
    variable: &str,
) -> AstNode {
    AstNode::LoadFile {
        uri: FileUri::Template(parts.into_iter().collect()),
        format,
        variable: variable.into(),
    }
}

/// A property in a graph/LOAD binding. Compose with normal Polars scalar
/// operators and supported functions. Binding variables must not contain dots.
pub fn gql_col(variable: &str, property: &str) -> GDSExpr {
    col(&format!("{variable}.{property}"))
}

/// Read a WITH binding, or a projected alias in a trailing ORDER BY.
pub fn gql_var(name: &str) -> GDSExpr {
    col(&format!("$with.{name}"))
}

/// A statement argument inside a graph expression; supplied at each execution.
/// The variable name `$args` is reserved for this purpose.
pub fn gql_arg(name: &str) -> GDSExpr {
    col(&format!("$args.{name}"))
}

/// Read a scalar LET from the current Runner registry. The prefix `$let` is reserved.
pub fn gql_binding(name: &str) -> GDSExpr {
    col(&format!("$let.{name}"))
}

fn is_text(value: &GDSExpr) -> GDSExpr {
    DataTypeExpr::OfExpr(Box::new(value.clone())).equals(DataTypeExpr::Literal(DataType::String))
}

/// FlowQuery toFloat. Parse decimal text strictly, including blank strings as zero.
/// Keep Boolean conversion numeric and distinguish it from the string "true".
pub fn gql_to_float(value: GDSExpr) -> GDSExpr {
    let text = when(is_text(&value))
        .then(value.clone().strict_cast(DataType::String))
        .otherwise(lit(NULL))
        .str()
        .strip_chars(lit(NULL))
        .str()
        .replace(lit(r"^$"), lit("0"), false)
        // Polars accepts NaN and inf spellings that Number(text) rejects.
        .str()
        .replace(lit(r"(?i)^[+-]?(?:nan|inf)$"), lit("invalid"), false);
    text.strict_cast(DataType::Float64)
        .fill_null(value.cast(DataType::Float64))
}

/// FlowQuery toInteger truncates the parsed number toward zero.
pub fn gql_to_integer(value: GDSExpr) -> GDSExpr {
    gql_to_float(value).strict_cast(DataType::Int64)
}

/// FlowQuery toString for scalar values. Preserve existing text verbatim.
pub fn gql_to_string(value: GDSExpr) -> GDSExpr {
    let text = value.clone().strict_cast(DataType::String);
    let formatted = text
        .clone()
        .str()
        .replace(lit(r"\.0$"), lit(""), false)
        .str()
        .replace(lit(r"^-0$"), lit("0"), false);
    when(is_text(&value))
        .then(text)
        .otherwise(formatted)
        .strict_cast(DataType::String)
}

/// Natural logarithm of a numeric expression.
pub fn gql_log(value: GDSExpr) -> GDSExpr {
    value
        .strict_cast(DataType::Float64)
        .log(lit(std::f64::consts::E))
}

/// Base-10 logarithm of a numeric expression.
pub fn gql_log10(value: GDSExpr) -> GDSExpr {
    value.strict_cast(DataType::Float64).log(lit(10.0f64))
}

/// FlowQuery numbers support fractional and negative exponents on integer inputs.
pub fn gql_pow(base: GDSExpr, exponent: GDSExpr) -> GDSExpr {
    base.strict_cast(DataType::Float64)
        .pow(exponent.strict_cast(DataType::Float64))
}

/// FlowQuery round(x) uses Math.round, which breaks ties toward positive infinity.
pub fn gql_round(value: GDSExpr) -> GDSExpr {
    let value = value.strict_cast(DataType::Float64);
    let rounded = value.clone().round(0, RoundMode::HalfAwayFromZero);
    // Only negative ties have this residual. Correct the negated result
    // so that the exact cancellation at -0.5 produces negative zero.
    let correction = (value - rounded.clone())
        .eq(lit(0.5f64))
        .cast(DataType::Float64);
    -(-rounded - correction)
}

/// FlowQuery round(x, precision) breaks ties away from zero, even at precision 0.
pub fn gql_round_to(value: GDSExpr, precision: i32) -> GDSExpr {
    let factor = lit(10.0f64.powf(f64::from(precision)));
    (value.strict_cast(DataType::Float64) * factor.clone()).round(0, RoundMode::HalfAwayFromZero)
        / factor
}

/// Searched CASE. The first WHEN is mandatory, as in FlowQuery.
#[must_use = "finish the CASE with otherwise(value) or end()"]
pub struct GqlCase {
    branches: Vec<(GDSExpr, GDSExpr)>,
}

pub fn gql_case(condition: GDSExpr, result: GDSExpr) -> GqlCase {
    GqlCase {
        branches: vec![(condition, result)],
    }
}

impl GqlCase {
    /// Append a lower-priority WHEN ... THEN pair.
    pub fn when(mut self, condition: GDSExpr, result: GDSExpr) -> Self {
        self.branches.push((condition, result));
        self
    }

    /// A null condition falls through to the next WHEN or ELSE.
    pub fn otherwise(self, fallback: GDSExpr) -> GDSExpr {
        self.branches
            .into_iter()
            .rev()
            .fold(fallback, |rest, (condition, result)| {
                // A bare WHEN null has no Boolean type for Polars to infer.
                let condition = if condition == lit(NULL) {
                    condition.cast(DataType::Boolean)
                } else {
                    condition
                };
                when(condition).then(result).otherwise(rest)
            })
    }

    /// Omitted ELSE returns null when no condition matches.
    pub fn end(self) -> GDSExpr {
        self.otherwise(lit(NULL))
    }
}

/// Normalized Levenshtein distance in UTF-16 code units, as in FlowQuery.
pub fn gql_string_distance(left: GDSExpr, right: GDSExpr) -> GDSExpr {
    row_functions::DISTANCE.call(vec![left, right])
}

fn text_operand(text: GDSExpr) -> GDSExpr {
    if text == lit(NULL) {
        text.cast(DataType::String)
    } else {
        text
    }
}

pub fn gql_to_lower(text: GDSExpr) -> GDSExpr {
    text_operand(text).str().to_lowercase()
}

/// ECMAScript WhiteSpace and LineTerminator, including the byte order mark.
pub fn gql_trim(text: GDSExpr) -> GDSExpr {
    const TRIM: &str = "\t\n\u{b}\u{c}\r \u{a0}\u{1680}\u{2000}\u{2001}\u{2002}\u{2003}\u{2004}\u{2005}\u{2006}\u{2007}\u{2008}\u{2009}\u{200a}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}\u{feff}";
    text_operand(text).str().strip_chars(lit(TRIM))
}

/// Global replacement with Polars regular expressions.
pub fn gql_replace(text: GDSExpr, pattern: GDSExpr, replacement: GDSExpr) -> GDSExpr {
    text_operand(text)
        .str()
        .replace_all(pattern, replacement, false)
}

/// Zero-based character offsets. Clamp endpoints and swap them when reversed.
pub fn gql_substring(text: GDSExpr, start: i64, length: Option<i64>) -> GDSExpr {
    let end = length
        .map(|n| start.saturating_add(n).max(0))
        .unwrap_or(i64::MAX);
    let start = start.max(0);
    text_operand(text)
        .str()
        .slice(lit(start.min(end)), lit(start.abs_diff(end)))
}

/// FlowQuery range(start, end) includes both endpoints and advances by one.
pub fn gql_range(start: GDSExpr, end: GDSExpr) -> GDSExpr {
    row_functions::RANGE.call(vec![start, end])
}

/// Sum a projection within each list. Use Reducer::Sum for groups of rows.
pub fn gql_sum(items: GDSExpr, map: impl FnOnce(GDSExpr) -> GDSExpr) -> GDSExpr {
    row_functions::SUM_INPUT
        .call(vec![gql_map(items, map)])
        .list()
        .sum()
}

/// Filter before evaluating the projection, as in sum(x IN xs | f(x) WHERE p(x)).
pub fn gql_sum_where(
    items: GDSExpr,
    predicate: impl FnOnce(GDSExpr) -> GDSExpr,
    map: impl FnOnce(GDSExpr) -> GDSExpr,
) -> GDSExpr {
    gql_sum(gql_filter(items, predicate), map)
}

/// Zero-based lookup. FlowQuery's missing property becomes a null cell.
/// Mask negative indices because Polars would count them from the end.
pub fn gql_at(items: GDSExpr, index: GDSExpr) -> GDSExpr {
    let integer = index.clone().strict_cast(DataType::Int64);
    let valid = integer
        .clone()
        .gt_eq(lit(0i64))
        .and(index.eq(integer.clone()));
    items
        .list()
        .get(when(valid).then(integer).otherwise(lit(NULL)), true)
}

/// FlowQuery range lookup with fixed, end-exclusive bounds. Negative
/// offsets count from the end. Its RangeLookup treats a zero end as omitted.
pub fn gql_slice(items: GDSExpr, start: Option<i64>, end: Option<i64>) -> GDSExpr {
    let len = gql_size(items.clone()).cast(DataType::Int64);
    let nonnegative = |n: GDSExpr| when(n.clone().lt(lit(0i64))).then(lit(0i64)).otherwise(n);
    let offset = |n: i64| {
        if n < 0 {
            nonnegative(len.clone() + lit(n))
        } else {
            lit(n)
        }
    };
    let start = offset(start.unwrap_or(0));
    let end = end.filter(|n| *n != 0).map(offset).unwrap_or(len);
    items.list().slice(start.clone(), nonnegative(end - start))
}

/// Split on a literal separator. Pass lit("") for individual characters.
pub fn gql_split(text: GDSExpr, separator: GDSExpr) -> GDSExpr {
    text.str().split(separator)
}

/// Read a statically named field from a record, including JSON objects.
/// The name is literal, even for "*" and names containing dots.
pub fn gql_field(record: GDSExpr, name: &str) -> GDSExpr {
    crate::collections::dataframe::struct_ns(record).field_exact(name)
}

/// Interpret one list of {key: String, value: T} entries per row as a
/// property Map. Reject missing or duplicate keys within a non-null Map.
pub fn gql_map_from_entries(entries: GDSExpr) -> GDSExpr {
    if row_functions::MAP_ENTRIES.matches(&entries) {
        return entries;
    }
    row_functions::MAP_ENTRIES.call(vec![entries])
}

/// Construct a property Map in declaration order. Values share a Polars
/// supertype. Use a record for heterogeneous fields with fixed names.
pub fn gql_map_literal<'a>(entries: impl IntoIterator<Item = (&'a str, GDSExpr)>) -> GDSExpr {
    use crate::collections::dataframe::{concat_list, property_map, record};
    let pairs: Vec<_> = entries
        .into_iter()
        .map(|(key, value)| record(vec![lit(key.to_owned()).alias("key"), value.alias("value")]))
        .collect();
    let items = if pairs.is_empty() {
        property_map::empty()
    } else {
        concat_list(&pairs).expect("nonempty list of map entries")
    };
    gql_map_from_entries(items)
}

/// Look up a dynamic key. A missing key and a present null both return null.
/// Use gql_map_contains_key to distinguish the two cases.
pub fn gql_map_get(map: GDSExpr, key: GDSExpr) -> GDSExpr {
    let matches = gql_filter(gql_map_from_entries(map), |entry| {
        gql_field(entry, "key").eq(key)
    });
    gql_field(gql_head(matches), "value")
}

pub fn gql_map_contains_key(map: GDSExpr, key: GDSExpr) -> GDSExpr {
    gql_in(key, gql_map_keys(map))
}

pub fn gql_map_keys(map: GDSExpr) -> GDSExpr {
    gql_map(gql_map_from_entries(map), |entry| gql_field(entry, "key"))
}

pub fn gql_map_values(map: GDSExpr) -> GDSExpr {
    gql_map(gql_map_from_entries(map), |entry| gql_field(entry, "value"))
}

/// Map each element in order. The closure builds a Polars expression once.
pub fn gql_map(items: GDSExpr, map: impl FnOnce(GDSExpr) -> GDSExpr) -> GDSExpr {
    let (mapped, uses_item) = list_scope::body(map);
    // A scalar list.eval body can yield a single value. Broadcast a constant
    // map over the elements, including null positions and empty lists.
    let body = if uses_item {
        mapped
    } else {
        when(GDSExpr::Element.is_null())
            .then(mapped.clone())
            .otherwise(mapped)
    };
    items.list().eval(body)
}

/// Keep only elements satisfying a Boolean predicate. Compose with gql_map
/// to express [x IN items WHERE predicate | projection].
pub fn gql_filter(items: GDSExpr, predicate: impl FnOnce(GDSExpr) -> GDSExpr) -> GDSExpr {
    items
        .list()
        .eval(GDSExpr::Element.filter(list_scope::body(predicate).0))
}

/// A null predicate result is a non-match, including for universal tests.
fn matches(items: GDSExpr, predicate: impl FnOnce(GDSExpr) -> GDSExpr) -> GDSExpr {
    gql_map(items, |item| predicate(item).fill_null(lit(false)))
}

pub fn gql_any(items: GDSExpr, predicate: impl FnOnce(GDSExpr) -> GDSExpr) -> GDSExpr {
    matches(items, predicate)
        .list()
        .agg(GDSExpr::Element.any(true))
        .fill_null(lit(false))
}

pub fn gql_all(items: GDSExpr, predicate: impl FnOnce(GDSExpr) -> GDSExpr) -> GDSExpr {
    matches(items, predicate)
        .list()
        .agg(GDSExpr::Element.all(true))
        .fill_null(lit(true))
}

pub fn gql_none(items: GDSExpr, predicate: impl FnOnce(GDSExpr) -> GDSExpr) -> GDSExpr {
    gql_any(items, predicate).not()
}

/// Count matching positions, including repeated equal elements.
pub fn gql_single(items: GDSExpr, predicate: impl FnOnce(GDSExpr) -> GDSExpr) -> GDSExpr {
    gql_size(gql_filter(items, predicate))
        .eq(lit(1u32))
        .fill_null(lit(false))
}

/// Preserve a null element's position as an empty field, like FQ join.
pub fn gql_join(items: GDSExpr, separator: GDSExpr) -> GDSExpr {
    gql_map(items, |item| item.fill_null(lit("")))
        .list()
        .join(separator, false)
}

/// FlowQuery size counts list elements, including nulls.
pub fn gql_size(items: GDSExpr) -> GDSExpr {
    items.list().len()
}

pub fn gql_head(items: GDSExpr) -> GDSExpr {
    items.list().first()
}

pub fn gql_last(items: GDSExpr) -> GDSExpr {
    items.list().last()
}

/// Drop one element within each list while retaining the containing row.
pub fn gql_tail(items: GDSExpr) -> GDSExpr {
    items.list().slice(lit(1i64), lit(i64::MAX))
}

/// List membership. Use .not() for NOT IN.
pub fn gql_in(value: GDSExpr, items: GDSExpr) -> GDSExpr {
    items.list().contains(value, true)
}

/// An unlabelled node pattern; use `with_label` and `with_property` to constrain it.
pub fn node(variable: impl Into<String>) -> NodePattern {
    NodePattern::new(variable, None)
}

/// Follow a named outgoing Link to its target node pattern.
pub fn outgoing(variable: impl Into<String>, target: NodePattern) -> LinkPattern {
    LinkPattern {
        variable: Some(variable.into()),
        label: None,
        direction: Direction::Outgoing,
        target,
    }
}

/// Follow a named incoming Link to the node at its stored source endpoint.
pub fn incoming(variable: impl Into<String>, target: NodePattern) -> LinkPattern {
    LinkPattern {
        direction: Direction::Incoming,
        ..outgoing(variable, target)
    }
}

/// MATCH a start node and an ordered sequence of Link patterns.
pub fn matching(start: NodePattern, links: impl IntoIterator<Item = LinkPattern>) -> AstNode {
    AstNode::Match {
        start,
        links: links.into_iter().collect(),
    }
}
