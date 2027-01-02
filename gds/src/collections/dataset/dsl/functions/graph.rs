//! Parser-free graph authoring over BaseFrame's existing typed query IR.
//! Helpers construct values; Statement and Runner own execution.
use crate::collections::dataframe::{
    col, list_ns, lit, map_ns,
    pl::{DataType, DataTypeExpr, RoundMode, NULL},
    row_functions, when, GDSExpr,
};
use crate::collections::dataset::base_frame::gql_ir::{
    list_scope, AstNode, Direction, EntityField, FileFormat, FileUri, HopRange, LinkPattern,
    NodePattern, PathSegment,
};

pub use crate::collections::dataset::base_frame::gql_ir::{
    gql_pattern, GraphPattern, PatternComprehension, Projection, Reducer,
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

/// FlowQuery numeric text accepts decimal exponents and unsigned 0x, 0o
/// and 0b prefixes. Blank text is zero. Invalid text fails on selected rows.
pub fn gql_to_float(value: GDSExpr) -> GDSExpr {
    row_functions::FLOW_NUMBER
        .call(vec![value])
        .strict_cast(DataType::Float64)
}

/// Truncate toward zero. Nonfinite and out-of-range values cannot become Int64.
pub fn gql_to_integer(value: GDSExpr) -> GDSExpr {
    row_functions::FLOW_NUMBER
        .call(vec![value])
        .strict_cast(DataType::Int64)
}

/// FlowQuery toString keeps text and nulls intact. Lists and records
/// use compact JSON, including nested nulls.
pub fn gql_to_string(value: GDSExpr) -> GDSExpr {
    row_functions::FLOW_TO_STRING.call(vec![value])
}

/// Count non-null values in each group. For COUNT(DISTINCT x), use
/// Reducer::CountDistinct.on(x).
pub fn gql_count(value: GDSExpr) -> Projection {
    Reducer::Count.on(value)
}

/// COUNT(*) includes rows with a missing OPTIONAL binding.
pub fn gql_count_rows() -> Projection {
    gql_count(lit(1i64))
}

/// Draw one value in [0, 1) per input row. Each authored call chooses a
/// new seed. Clone the expression or replay the Path to repeat the draw.
pub fn gql_rand() -> GDSExpr {
    gql_rand_seeded(rand::random())
}

/// Reproduce the same sequence for the same input order.
pub fn gql_rand_seeded(seed: u64) -> GDSExpr {
    row_functions::random(seed)
}

// Require a numeric operand after column and argument resolution.
// Text conversion is explicit via gql_to_float or gql_to_integer.
fn math_input(value: GDSExpr) -> GDSExpr {
    row_functions::MATH_INPUT.call(vec![value])
}

/// Natural logarithm of a numeric expression.
pub fn gql_log(value: GDSExpr) -> GDSExpr {
    math_input(value).log(lit(std::f64::consts::E))
}

/// Base-10 logarithm of a numeric expression.
pub fn gql_log10(value: GDSExpr) -> GDSExpr {
    math_input(value).log(lit(10.0f64))
}

/// FlowQuery numbers support fractional and negative exponents on integer inputs.
pub fn gql_pow(base: GDSExpr, exponent: GDSExpr) -> GDSExpr {
    row_functions::POWER.call(vec![base, exponent])
}

/// FlowQuery round(x) uses Math.round, which breaks ties toward positive infinity.
pub fn gql_round(value: GDSExpr) -> GDSExpr {
    let value = math_input(value);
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
    gql_round_to_expr(value, lit(precision))
}

/// FlowQuery round(x, precision) with a numeric expression for each operand.
/// An explicit null precision yields null. Use gql_round for omitted precision.
pub fn gql_round_to_expr(value: GDSExpr, precision: GDSExpr) -> GDSExpr {
    row_functions::ROUND_TO.call(vec![value, precision])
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
    text_operand(text)
        .str()
        .strip_chars(lit(row_functions::FLOW_WHITESPACE))
}

/// Literal, case-sensitive CONTAINS. Use `.not()` to negate the result.
pub fn gql_contains(text: GDSExpr, search: GDSExpr) -> GDSExpr {
    row_functions::FLOW_CONTAINS.call(vec![text, search])
}

/// Literal, case-sensitive STARTS WITH. Use `.not()` to negate the result.
pub fn gql_starts_with(text: GDSExpr, prefix: GDSExpr) -> GDSExpr {
    row_functions::FLOW_STARTS_WITH.call(vec![text, prefix])
}

/// Literal, case-sensitive ENDS WITH. Use `.not()` to negate the result.
pub fn gql_ends_with(text: GDSExpr, suffix: GDSExpr) -> GDSExpr {
    row_functions::FLOW_ENDS_WITH.call(vec![text, suffix])
}

/// Global replacement with Polars regular expressions.
pub fn gql_replace(text: GDSExpr, pattern: GDSExpr, replacement: GDSExpr) -> GDSExpr {
    text_operand(text)
        .str()
        .replace_all(pattern, replacement, false)
}

/// FlowQuery substring with fixed UTF-16 offsets. Use cypher::substring for
/// Unicode scalar offsets. A split surrogate cannot be stored as UTF-8.
pub fn gql_substring(text: GDSExpr, start: i64, length: Option<i64>) -> GDSExpr {
    gql_substring_expr(text, lit(start), length.map(lit))
}

/// Per-row FlowQuery bounds. Clamp endpoints and swap them when reversed.
pub fn gql_substring_expr(text: GDSExpr, start: GDSExpr, length: Option<GDSExpr>) -> GDSExpr {
    match length {
        Some(n) => row_functions::FLOW_SUBSTRING.call(vec![text, start, n]),
        None => row_functions::FLOW_SUFFIX.call(vec![text, start]),
    }
}

/// FlowQuery range(start, end) advances by one from start up to and including end when reached.
pub fn gql_range(start: GDSExpr, end: GDSExpr) -> GDSExpr {
    row_functions::RANGE.call(vec![start, end])
}

/// Sum a projection within each list. Use Reducer::Sum for groups of rows.
pub fn gql_sum(items: GDSExpr, map: impl FnOnce(GDSExpr) -> GDSExpr) -> GDSExpr {
    sum_projection(items, map)
}

fn sum_projection(items: GDSExpr, map: impl FnOnce(GDSExpr) -> GDSExpr) -> GDSExpr {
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
    sum_projection(gql_filter(items, predicate), map)
}

/// Zero-based FlowQuery list lookup. A numeric position or its canonical
/// decimal spelling selects an element. Other keys yield a null cell.
pub fn gql_at(items: GDSExpr, index: GDSExpr) -> GDSExpr {
    let position = row_functions::FLOW_INDEX.call(vec![index]);
    list_input(items).list().get(position, true)
}

/// FlowQuery range lookup with fixed, end-exclusive bounds. Negative
/// offsets count from the end. Its RangeLookup treats a zero end as omitted.
pub fn gql_slice(items: GDSExpr, start: Option<i64>, end: Option<i64>) -> GDSExpr {
    gql_slice_expr(items, start.map(lit), end.map(lit))
}

/// FlowQuery selects defaults before coercion. For example, numeric zero
/// omits the exclusive end while text "0" supplies an explicit end of zero.
pub fn gql_slice_expr(items: GDSExpr, start: Option<GDSExpr>, end: Option<GDSExpr>) -> GDSExpr {
    let items = list_input(items);
    let len = items.clone().list().len();
    let position = |bound: Option<GDSExpr>, default: GDSExpr| match bound {
        Some(value) => row_functions::FLOW_SLICE_BOUND
            .call(vec![value, len.clone()])
            .fill_null(default),
        None => default,
    };
    let start = position(start, lit(0i64));
    let end = position(end, len.clone().cast(DataType::Int64));
    let length = when(end.clone().gt(start.clone()))
        .then(end - start.clone())
        .otherwise(lit(0i64));
    list_ns(items).slice_expr(start, length)
}

/// Split on a literal separator. None and empty text split into Unicode
/// scalar values. A null separator is invalid for present text.
pub fn gql_split(text: GDSExpr, separator: impl Into<Option<GDSExpr>>) -> GDSExpr {
    let separator = separator.into().unwrap_or_else(|| lit(""));
    row_functions::FLOW_SPLIT.call(vec![text, separator])
}

/// Parse JSON text per row. Polars needs the output type before execution.
/// A Struct schema selects the named fields and ignores extra keys.
pub fn gql_to_json(text: GDSExpr, dtype: DataType) -> GDSExpr {
    crate::collections::dataframe::str_ns(text_operand(text)).json_decode(dtype)
}

/// Serialize records or lists with FlowQuery's default three-space indent.
pub fn gql_stringify(value: GDSExpr) -> GDSExpr {
    gql_stringify_with_indent(value, lit(3i64))
}

/// Use zero for compact JSON. Positive indentation is capped at ten spaces.
pub fn gql_stringify_with_indent(value: GDSExpr, indent: GDSExpr) -> GDSExpr {
    let encoded = crate::collections::dataframe::struct_ns(value).json_encode();
    row_functions::FORMAT_JSON.call(vec![encoded, indent.strict_cast(DataType::Int64)])
}

/// Read a statically named field from a record, including JSON objects.
/// The name is literal, even for "*" and names containing dots.
pub fn gql_field(record: GDSExpr, name: &str) -> GDSExpr {
    crate::collections::dataframe::struct_ns(record).field_exact(name)
}

/// Interpret one list of {key: String, value: T} entries per row as a
/// property Map. Reject missing or duplicate keys within a non-null Map.
pub fn gql_map_from_entries(entries: GDSExpr) -> GDSExpr {
    list_ns(entries).to_map()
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
    map_ns(map).get(key)
}

pub fn gql_map_contains_key(map: GDSExpr, key: GDSExpr) -> GDSExpr {
    map_ns(map).contains_key(key)
}

pub fn gql_map_keys(map: GDSExpr) -> GDSExpr {
    map_ns(map).keys()
}

pub fn gql_map_values(map: GDSExpr) -> GDSExpr {
    map_ns(map).values()
}

/// Count entries, including keys whose value is null.
pub fn gql_map_len(map: GDSExpr) -> GDSExpr {
    map_ns(map).len()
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
    list_input(items).list().eval(body)
}

/// Keep only elements satisfying a Boolean predicate. Compose with gql_map
/// to express [x IN items WHERE predicate | projection].
pub fn gql_filter(items: GDSExpr, predicate: impl FnOnce(GDSExpr) -> GDSExpr) -> GDSExpr {
    filter_list(list_input(items), predicate)
}

fn filter_list(items: GDSExpr, predicate: impl FnOnce(GDSExpr) -> GDSExpr) -> GDSExpr {
    let (keep, _) = list_scope::body(predicate);
    items
        .list()
        .eval(GDSExpr::Element.filter(keep.fill_null(lit(false))))
}

/// FlowQuery `[x IN items WHERE predicate | projection]`. The list is required.
/// Use `gql_map(gql_filter(...), ...)` to propagate a missing list instead.
pub fn gql_comprehension(
    items: GDSExpr,
    predicate: impl FnOnce(GDSExpr) -> GDSExpr,
    projection: impl FnOnce(GDSExpr) -> GDSExpr,
) -> GDSExpr {
    let items = row_functions::COMPREHENSION_INPUT.call(vec![items, lit(true)]);
    gql_map(filter_list(items, predicate), projection)
}

/// A null predicate result is a non-match. Count failures for all.
fn match_count(
    items: GDSExpr,
    predicate: impl FnOnce(GDSExpr) -> GDSExpr,
    failures: bool,
    limit: i64,
) -> GDSExpr {
    let flags = gql_map(items, |item| {
        let hit = predicate(item).fill_null(lit(false));
        if failures {
            hit.not()
        } else {
            hit
        }
    });
    row_functions::FLOW_MATCH_COUNT.call(vec![flags, lit(limit)])
}

pub fn gql_any(items: GDSExpr, predicate: impl FnOnce(GDSExpr) -> GDSExpr) -> GDSExpr {
    match_count(items, predicate, false, 1).gt(lit(0i64))
}

pub fn gql_all(items: GDSExpr, predicate: impl FnOnce(GDSExpr) -> GDSExpr) -> GDSExpr {
    match_count(items, predicate, true, 1).eq(lit(0i64))
}

pub fn gql_none(items: GDSExpr, predicate: impl FnOnce(GDSExpr) -> GDSExpr) -> GDSExpr {
    gql_any(items, predicate).not()
}

/// Count matching positions, including repeated equal elements.
pub fn gql_single(items: GDSExpr, predicate: impl FnOnce(GDSExpr) -> GDSExpr) -> GDSExpr {
    match_count(items, predicate, false, 2).eq(lit(1i64))
}

/// Join in list order. None omits the separator and concatenates the fields.
/// A null element contributes an empty field. A null list stays null.
pub fn gql_join(items: GDSExpr, separator: impl Into<Option<GDSExpr>>) -> GDSExpr {
    let separator = separator.into().unwrap_or_else(|| lit(""));
    row_functions::FLOW_JOIN.call(vec![items, separator])
}

fn list_input(items: GDSExpr) -> GDSExpr {
    // A list evaluation already supplies a typed list, including when
    // composing a filter with a projection.
    if matches!(
        items,
        GDSExpr::Eval {
            variant: crate::collections::dataframe::pl::EvalVariant::List,
            ..
        }
    ) {
        items
    } else {
        row_functions::LIST_INPUT.call(vec![items])
    }
}

/// FlowQuery size counts list elements, including nulls.
pub fn gql_size(items: GDSExpr) -> GDSExpr {
    list_input(items).list().len()
}

pub fn gql_head(items: GDSExpr) -> GDSExpr {
    list_input(items).list().first()
}

pub fn gql_last(items: GDSExpr) -> GDSExpr {
    list_input(items).list().last()
}

/// Drop one element within each list while retaining the containing row.
pub fn gql_tail(items: GDSExpr) -> GDSExpr {
    list_input(items).list().slice(lit(1i64), lit(i64::MAX))
}

/// FlowQuery membership with a nullable list. Null elements match null.
/// Use `.not()` for NOT IN or [`cypher::in_list`] for three-valued comparison.
pub fn gql_in(value: GDSExpr, items: GDSExpr) -> GDSExpr {
    row_functions::FLOW_IN.call(vec![items, value, lit(false)])
}

/// FlowQuery IN. A missing or non-list right operand is an error.
pub fn gql_in_strict(value: GDSExpr, items: GDSExpr) -> GDSExpr {
    row_functions::FLOW_IN.call(vec![items, value, lit(true)])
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
        direction: Some(Direction::Outgoing),
        target,
    }
}

/// Follow a named incoming Link to the node at its stored source endpoint.
pub fn incoming(variable: impl Into<String>, target: NodePattern) -> LinkPattern {
    LinkPattern {
        direction: Some(Direction::Incoming),
        ..outgoing(variable, target)
    }
}

/// Follow a Link from either endpoint. A self-loop contributes one match.
pub fn undirected(variable: impl Into<String>, target: NodePattern) -> LinkPattern {
    LinkPattern {
        direction: None,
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

/// MATCH a single segment with inclusive bounds (`0..=2`) or no maximum (`1..`).
/// The Path is available to gql_nodes, gql_relationships and gql_length.
/// A named Link binds the traversed list via gql_var, including an empty
/// list for a zero-hop match. Endpoint constraints apply only at the ends.
pub fn matching_range(
    path: impl Into<String>,
    start: NodePattern,
    link: LinkPattern,
    hops: impl Into<HopRange>,
) -> AstNode {
    matching_range_between(path, start, [], link, hops, [])
}

/// MATCH a single Path with fixed Links before and/or after a range.
/// The range may be empty. Its endpoint then coincides with its start.
/// The fixed Links remain in the Path and share its Link uniqueness rule.
pub fn matching_range_between(
    path: impl Into<String>,
    start: NodePattern,
    prefix: impl IntoIterator<Item = LinkPattern>,
    link: LinkPattern,
    hops: impl Into<HopRange>,
    suffix: impl IntoIterator<Item = LinkPattern>,
) -> AstNode {
    let hops = hops.into();
    let HopRange::Bounded(hops) = hops else {
        return matching_ranges(
            path,
            start,
            prefix
                .into_iter()
                .map(LinkPattern::fixed)
                .chain(std::iter::once(link.hops(hops)))
                .chain(suffix.into_iter().map(LinkPattern::fixed)),
        );
    };
    AstNode::MatchRange {
        alias: path.into(),
        start,
        prefix: prefix.into_iter().collect(),
        link,
        hops,
        suffix: suffix.into_iter().collect(),
    }
}

/// MATCH one named Path with fixed, bounded or open segments in order.
/// Use `outgoing("r", node("b")).hops(0..=2)` for a list binding and
/// `outgoing("s", node("c")).fixed()` for an ordinary Link binding.
/// A Link can occur only once across the entire MATCH.
pub fn matching_ranges(
    path: impl Into<String>,
    start: NodePattern,
    segments: impl IntoIterator<Item = PathSegment>,
) -> AstNode {
    AstNode::MatchRanges {
        alias: path.into(),
        start,
        segments: segments.into_iter().collect(),
    }
}

/// MATCH one shortest Path by hop count for each eligible endpoint pair.
/// Use 1.. for an open search or 0..=n to include the starting Node.
/// A directly attached WHERE restricts candidates before shortest selection.
pub fn shortest_path(
    path: impl Into<String>,
    start: NodePattern,
    link: LinkPattern,
    hops: impl Into<HopRange>,
) -> AstNode {
    matching_ranges(path, start, [link.shortest(hops)])
}

/// MATCH all shortest Paths, retaining distinct Link sequences on ties.
pub fn all_shortest_paths(
    path: impl Into<String>,
    start: NodePattern,
    link: LinkPattern,
    hops: impl Into<HopRange>,
) -> AstNode {
    matching_ranges(path, start, [link.all_shortest(hops)])
}

mod catalog;
/// Explicit openCypher 9 semantics for typed graph expressions.
pub mod cypher;
mod temporal;
pub use catalog::gql_functions;
pub use temporal::{
    gql_date, gql_datetime, gql_duration, gql_local_datetime, gql_local_time, gql_time,
    gql_timestamp,
};

/// Local string identity of a bound Node or Link. Graph identity checks
/// still use the graph namespace and, for a Link, its effective type.
pub fn gql_id(variable: &str) -> GDSExpr {
    EntityField::Id.column(variable)
}

/// GraphSources already require string identities for both kinds of entity.
pub fn gql_element_id(variable: &str) -> GDSExpr {
    gql_id(variable)
}

/// Labels of a bound Node, in source order. An unlabeled Node has an empty list.
pub fn gql_labels(variable: &str) -> GDSExpr {
    EntityField::Labels.column(variable)
}

/// Stored type of a bound Link. A missing OPTIONAL Link yields null.
pub fn gql_type(variable: &str) -> GDSExpr {
    EntityField::Type.column(variable)
}

/// User fields of a Node or Link as a typed record in source column order.
/// Read a field with `gql_field`. A missing OPTIONAL binding yields null.
/// A present binding retains the flat schema, including nullable fields.
pub fn gql_properties(variable: &str) -> GDSExpr {
    EntityField::Properties.column(variable)
}

/// Present user property names of a bound Node or Link, in schema order.
/// A missing OPTIONAL binding yields null and a bare entity yields [].
pub fn gql_keys(variable: &str) -> GDSExpr {
    EntityField::Keys.column(variable)
}

/// Local ID of a Node or Link expression, including a list element.
pub fn gql_id_expr(entity: GDSExpr) -> GDSExpr {
    EntityField::Id.apply(entity)
}

/// GraphSources use string IDs for both Nodes and Links.
pub fn gql_element_id_expr(entity: GDSExpr) -> GDSExpr {
    gql_id_expr(entity)
}

/// Labels of a Node expression in source order.
pub fn gql_labels_expr(node: GDSExpr) -> GDSExpr {
    EntityField::Labels.apply(node)
}

/// Effective type of a Link expression in either traversal direction.
pub fn gql_type_expr(link: GDSExpr) -> GDSExpr {
    EntityField::Type.apply(link)
}

/// User properties of a Node or Link expression as a typed record.
pub fn gql_properties_expr(entity: GDSExpr) -> GDSExpr {
    EntityField::Properties.apply(entity)
}

/// Read one statically named user property of a Node or Link expression.
pub fn gql_property_expr(entity: GDSExpr, name: &str) -> GDSExpr {
    gql_field(gql_properties_expr(entity), name)
}

/// Read one literal user property, returning null even when the entire
/// graph lacks the column. Use gql_property_expr for strict schema checks.
pub fn gql_property_or_null_expr(entity: GDSExpr, name: &str) -> GDSExpr {
    EntityField::property_or_null(entity, name)
}

/// Names of present user properties of a Node or Link expression.
pub fn gql_keys_expr(entity: GDSExpr) -> GDSExpr {
    EntityField::Keys.apply(entity)
}

/// Compare two Node aliases or two Link aliases in their graph namespaces.
/// A missing operand yields null. Use .not() for inequality.
pub fn gql_same_entity(left: &str, right: &str) -> GDSExpr {
    cypher::equals(
        EntityField::Identity.column(left),
        EntityField::Identity.column(right),
    )
}

/// Stored source Node of a bound or selected Link, even on a reverse hop.
pub fn gql_start_node(link: &str) -> GDSExpr {
    EntityField::StartNode.column(link)
}

/// Stored target Node of a bound or selected Link. A missing Link yields null.
pub fn gql_end_node(link: &str) -> GDSExpr {
    EntityField::EndNode.column(link)
}

/// Stored source Node of a Link expression, including a list element.
pub fn gql_start_node_expr(link: GDSExpr) -> GDSExpr {
    EntityField::StartNode.apply(link)
}

/// Stored target Node of a Link expression, including a list element.
pub fn gql_end_node_expr(link: GDSExpr) -> GDSExpr {
    EntityField::EndNode.apply(link)
}

/// Ordered Node records of a named MATCH pattern, including revisits.
pub fn gql_nodes(path: &str) -> GDSExpr {
    gql_nodes_expr(gql_var(path))
}

/// Ordered Nodes from a Path expression, including a list-local Path.
pub fn gql_nodes_expr(path: GDSExpr) -> GDSExpr {
    gql_field(path, "nodes")
}

/// Traversal-ordered Link records. startNode and endNode follow the walk.
/// source and target retain the stored direction.
pub fn gql_relationships(path: &str) -> GDSExpr {
    gql_relationships_expr(gql_var(path))
}

/// Ordered Links from a Path expression, including a list-local Path.
pub fn gql_relationships_expr(path: GDSExpr) -> GDSExpr {
    gql_field(path, "relationships")
}

/// Number of traversed Links. A single-Node pattern has length zero.
pub fn gql_length(path: &str) -> GDSExpr {
    gql_length_expr(gql_var(path))
}

/// Number of traversed Links in a Path expression.
pub fn gql_length_expr(path: GDSExpr) -> GDSExpr {
    gql_size(gql_relationships_expr(path)).cast(DataType::Int64)
}

/// Format graph expressions using the DataFrame template syntax. Positional
/// slots take expressions, named slots read WITH aliases, and {{ }} escape braces.
/// For example, `gql_format("{word} × {}", [gql_col("t", "count")])?`.
pub fn gql_format(
    template: &str,
    args: impl IntoIterator<Item = GDSExpr>,
) -> crate::collections::dataframe::pl::PolarsResult<GDSExpr> {
    use crate::collections::dataframe::{
        functions,
        pl::{FunctionExpr, StringFunction},
    };
    let part = |value| row_functions::FORMAT_PART.call(vec![value]);
    let args = args.into_iter().map(part).collect::<Vec<_>>();
    let mut expr = functions::format(template, &args)?;
    if let GDSExpr::Function {
        function: FunctionExpr::StringExpr(StringFunction::Format { format, .. }),
        input,
    } = &mut expr
    {
        if input.is_empty() {
            return Ok(lit(format.to_string()));
        }
        // Positional expressions already have a display operation. Only
        // identifiers parsed by the DataFrame formatter are bare columns.
        for slot in input {
            if let GDSExpr::Column(name) = slot {
                *slot = part(gql_var(name));
            }
        }
    }
    Ok(expr)
}

/// FlowQuery type of a value. Missing cells produce the text "null".
/// Use gql_type("r") for a bound Link's stored type.
pub fn gql_value_type(value: GDSExpr) -> GDSExpr {
    row_functions::VALUE_TYPE.call(vec![value])
}

/// FlowQuery truthiness. WHERE itself continues to require a Boolean.
pub fn gql_truthy(value: GDSExpr) -> GDSExpr {
    row_functions::FLOW_TRUTH.call(vec![value])
}

/// FlowQuery AND treats null as false.
pub fn gql_and(left: GDSExpr, right: GDSExpr) -> GDSExpr {
    gql_truthy(left).logical_and(gql_truthy(right))
}

pub fn gql_or(left: GDSExpr, right: GDSExpr) -> GDSExpr {
    gql_truthy(left).logical_or(gql_truthy(right))
}

pub fn gql_not(value: GDSExpr) -> GDSExpr {
    gql_truthy(value).not()
}

/// Fractional division of numeric operands, even for two integers.
pub fn gql_divide(left: GDSExpr, right: GDSExpr) -> GDSExpr {
    math_input(left).true_div(math_input(right))
}

/// Numeric remainder with the sign of the dividend.
pub fn gql_modulo(left: GDSExpr, right: GDSExpr) -> GDSExpr {
    row_functions::REMAINDER.call(vec![math_input(left), math_input(right)])
}

/// Array + array. Polars determines the common element type.
pub fn gql_concat_lists(left: GDSExpr, right: GDSExpr) -> GDSExpr {
    crate::collections::dataframe::concat_list(&[list_input(left), list_input(right)])
        .expect("two list operands")
}

/// Deep equality with matching nulls. Use .not() for inequality.
pub fn gql_equals(left: GDSExpr, right: GDSExpr) -> GDSExpr {
    row_functions::FLOW_EQUAL.call(vec![left, right])
}

/// Project a matched Node or Link under a new WITH name. The result
/// retains graph identity and metadata as a value in the row.
pub fn gql_entity(variable: &str) -> GDSExpr {
    EntityField::Value.column(variable)
}
