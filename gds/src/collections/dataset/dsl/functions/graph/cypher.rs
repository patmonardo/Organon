//! Typed openCypher 9 scalar and list expressions. See Lists (pp. 16–18), Working
//! with null (p. 23) and List functions in ref/gql/openCypher9.pdf.
//! A query can use these rules without changing the FlowQuery builders.
use super::{gql_map, gql_size};
use crate::collections::dataframe::{
    list_ns, lit,
    pl::{DataType, NULL},
    row_functions, when, GDSExpr,
};

pub use super::{
    gql_end_node as end_node, gql_map_get as property, gql_same_entity as same_entity,
    gql_start_node as start_node,
};

/// Supply a Node or Link name, a property Map, or a projected record for keys.
pub enum PropertySource {
    Entity(String),
    Map(GDSExpr),
}

impl From<&str> for PropertySource {
    fn from(alias: &str) -> Self {
        Self::Entity(alias.to_owned())
    }
}

impl From<String> for PropertySource {
    fn from(alias: String) -> Self {
        Self::Entity(alias)
    }
}

impl From<&String> for PropertySource {
    fn from(alias: &String) -> Self {
        Self::from(alias.as_str())
    }
}

impl From<GDSExpr> for PropertySource {
    fn from(expr: GDSExpr) -> Self {
        // keys(properties(n)) and keys(n) have the same property domain.
        if let GDSExpr::Column(name) = &expr {
            if let Some((super::EntityField::Properties, alias)) = super::EntityField::parse(name) {
                return Self::from(alias);
            }
        }
        Self::Map(expr)
    }
}

/// Keep explicit null entries on Maps. Null graph fields represent absent properties.
pub fn keys(source: impl Into<PropertySource>) -> GDSExpr {
    match source.into() {
        PropertySource::Entity(alias) => super::gql_keys(&alias),
        PropertySource::Map(map) => row_functions::PROPERTY_KEYS.call(vec![map]),
    }
}

pub fn properties(source: impl Into<PropertySource>) -> GDSExpr {
    match source.into() {
        PropertySource::Entity(alias) => super::gql_properties(&alias),
        PropertySource::Map(map) => super::gql_map_from_entries(map),
    }
}

/// Boolean input is unchanged. Unrecognized text and null both yield null.
pub fn to_boolean(value: GDSExpr) -> GDSExpr {
    row_functions::TO_BOOLEAN.call(vec![value])
}

fn number(value: GDSExpr) -> GDSExpr {
    if value == lit(NULL) {
        value.cast(DataType::Float64)
    } else {
        value
    }
}

/// Keep integer precision. A signed minimum has no representable positive
/// counterpart in the same type, so return null instead of a negative result.
pub fn abs(value: GDSExpr) -> GDSExpr {
    let magnitude = number(value).abs();
    when(magnitude.clone().lt(lit(0)))
        .then(lit(NULL))
        .otherwise(magnitude)
}

pub fn ceil(value: GDSExpr) -> GDSExpr {
    number(value).ceil().strict_cast(DataType::Float64)
}

pub fn floor(value: GDSExpr) -> GDSExpr {
    number(value).floor().strict_cast(DataType::Float64)
}

// An untyped null literal needs an element type before a Polars list operation.
fn list_operand(items: GDSExpr) -> GDSExpr {
    if items == lit(NULL) {
        items.cast(DataType::List(Box::new(DataType::Null)))
    } else {
        items
    }
}

pub fn head(items: GDSExpr) -> GDSExpr {
    super::gql_head(items)
}

pub fn last(items: GDSExpr) -> GDSExpr {
    super::gql_last(items)
}

pub fn tail(items: GDSExpr) -> GDSExpr {
    super::gql_tail(items)
}

/// Inclusive integer progression. A missing step defaults to +1.
pub fn range(start: GDSExpr, end: GDSExpr, step: Option<GDSExpr>) -> GDSExpr {
    row_functions::INCLUSIVE_RANGE.call(vec![start, end, step.unwrap_or_else(|| lit(1i64))])
}

fn position(index: GDSExpr) -> GDSExpr {
    row_functions::LIST_INTEGER.call(vec![index])
}

/// Negative indices count from the end. Out-of-bounds lookups return null.
pub fn at(items: GDSExpr, index: GDSExpr) -> GDSExpr {
    let index = position(index);
    let len = list_size(items.clone());
    let valid = index.clone().gt_eq(-len.clone()).and(index.clone().lt(len));
    list_ns(list_operand(items)).get_expr(when(valid).then(index).otherwise(lit(NULL)), true)
}

/// Half-open slice. None omits a bound, while an explicit null yields null.
pub fn slice(items: GDSExpr, start: Option<GDSExpr>, end: Option<GDSExpr>) -> GDSExpr {
    let len = list_size(items.clone());
    let bound = |index: GDSExpr| {
        let n = position(index);
        when(n.clone().lt(-len.clone()))
            .then(lit(0i64))
            .when(n.clone().lt(lit(0i64)))
            .then(len.clone() + n.clone())
            .when(n.clone().gt(len.clone()))
            .then(len.clone())
            .otherwise(n)
    };
    let start = start.map(bound).unwrap_or_else(|| lit(0i64));
    let end = end.map(bound).unwrap_or(len);
    let missing = start.clone().is_null().or(end.clone().is_null());
    let length = when(end.clone().gt(start.clone()))
        .then(end - start.clone())
        .otherwise(lit(0i64));
    let sliced = list_ns(list_operand(items)).slice_expr(start.fill_null(lit(0i64)), length);
    when(missing).then(lit(NULL)).otherwise(sliced)
}

pub fn list_size(items: GDSExpr) -> GDSExpr {
    gql_size(items).cast(DataType::Int64)
}

/// Count Unicode scalar values in a string.
pub fn string_size(text: GDSExpr) -> GDSExpr {
    super::text_operand(text)
        .str()
        .len_chars()
        .cast(DataType::Int64)
}

pub fn reverse(items: GDSExpr) -> GDSExpr {
    list_ns(list_operand(items)).reverse()
}

/// Equality of typed values, including unknowns and exact integer/float comparisons.
pub fn equals(left: GDSExpr, right: GDSExpr) -> GDSExpr {
    row_functions::CYPHER_EQUAL.call(vec![left, right])
}

/// IN is an existential comparison. A match wins over an unknown comparison,
/// and the empty list has no matches, even for a null needle.
pub fn in_list(value: GDSExpr, items: GDSExpr) -> GDSExpr {
    any(items, |item| equals(item, value))
}

/// Heterogeneous IN alternatives, e.g. `in_values(x, [lit(1i64), lit("one")])`.
/// Keep each candidate typed instead of coercing the list to a single dtype.
pub fn in_values(value: GDSExpr, items: impl IntoIterator<Item = GDSExpr>) -> GDSExpr {
    items
        .into_iter()
        .map(|item| equals(value.clone(), item))
        .reduce(GDSExpr::or)
        .unwrap_or_else(|| value.is_null().and(lit(false)))
}

pub fn any(items: GDSExpr, predicate: impl FnOnce(GDSExpr) -> GDSExpr) -> GDSExpr {
    list_ns(gql_map(list_operand(items), predicate)).any_kleene()
}

pub fn all(items: GDSExpr, predicate: impl FnOnce(GDSExpr) -> GDSExpr) -> GDSExpr {
    list_ns(gql_map(list_operand(items), predicate)).all_kleene()
}

pub fn none(items: GDSExpr, predicate: impl FnOnce(GDSExpr) -> GDSExpr) -> GDSExpr {
    any(items, predicate).not()
}

/// Two known matches settle the answer even if another predicate is unknown.
pub fn single(items: GDSExpr, predicate: impl FnOnce(GDSExpr) -> GDSExpr) -> GDSExpr {
    let tests = gql_map(list_operand(items), predicate);
    let hits = gql_size(super::gql_filter(tests.clone(), |x| x));
    when(hits.clone().gt(lit(1u32)))
        .then(lit(false))
        .when(any(tests, |x| x.is_null()))
        .then(lit(NULL))
        .otherwise(hits.eq(lit(1u32)))
}

/// Simple CASE compares one expression with each WHEN value in order.
/// For predicate conditions, use `gql_case` instead.
pub fn case(value: GDSExpr) -> CaseOperand {
    CaseOperand(value)
}

#[must_use = "supply the first WHEN value and result"]
pub struct CaseOperand(GDSExpr);

impl CaseOperand {
    pub fn when(self, candidate: GDSExpr, result: GDSExpr) -> SimpleCase {
        let condition = equals(self.0.clone(), candidate);
        SimpleCase {
            value: self.0,
            branches: super::gql_case(condition, result),
        }
    }
}

/// Reuse searched CASE so branch traces and guarded conversions stay identical.
#[must_use = "finish the CASE with otherwise(value) or end()"]
pub struct SimpleCase {
    value: GDSExpr,
    branches: super::GqlCase,
}

impl SimpleCase {
    pub fn when(mut self, candidate: GDSExpr, result: GDSExpr) -> Self {
        let condition = equals(self.value.clone(), candidate);
        self.branches = self.branches.when(condition, result);
        self
    }

    pub fn otherwise(self, fallback: GDSExpr) -> GDSExpr {
        self.branches.otherwise(fallback)
    }

    pub fn end(self) -> GDSExpr {
        self.branches.end()
    }
}

/// openCypher 9 Table 119. Truncate toward zero and return null for invalid text.
pub fn to_integer(value: GDSExpr) -> GDSExpr {
    row_functions::TO_INTEGER.call(vec![value])
}

/// openCypher 9 Table 118. Unparseable text and missing inputs produce null.
pub fn to_float(value: GDSExpr) -> GDSExpr {
    row_functions::TO_FLOAT.call(vec![value])
}

/// Zero-based Unicode scalar offsets. None takes the remainder of the text.
/// A null source yields null. Explicit null or negative bounds are errors.
pub fn substring(text: GDSExpr, start: GDSExpr, length: Option<GDSExpr>) -> GDSExpr {
    let text = super::text_operand(text);
    let bound = |n| row_functions::SUBSTRING_BOUND.call(vec![text.clone(), n]);
    let start = bound(start);
    let length = length.map(bound).unwrap_or_else(|| lit(i64::MAX));
    text.cast(DataType::String).str().slice(start, length)
}

/// First n Unicode scalar values. openCypher 9 requires a positive length.
pub fn left(text: GDSExpr, n: GDSExpr) -> GDSExpr {
    let text = super::text_operand(text);
    let length = row_functions::EDGE_LENGTH.call(vec![text.clone(), n]);
    text.cast(DataType::String).str().head(length)
}

/// Last n Unicode scalar values. openCypher 9 requires a positive length.
pub fn right(text: GDSExpr, n: GDSExpr) -> GDSExpr {
    let text = super::text_operand(text);
    let length = row_functions::EDGE_LENGTH.call(vec![text.clone(), n]);
    text.cast(DataType::String).str().tail(length)
}

pub use super::gql_to_lower as to_lower;

/// Preserve scalar display independently of FlowQuery collection rendering.
pub fn to_string(value: GDSExpr) -> GDSExpr {
    let text = value.clone().strict_cast(DataType::String);
    let formatted = text
        .clone()
        .str()
        .replace(lit(r"\.0$"), lit(""), false)
        .str()
        .replace(lit(r"^-0$"), lit("0"), false);
    when(super::is_text(&value))
        .then(text)
        .otherwise(formatted)
        .strict_cast(DataType::String)
}

pub fn to_upper(text: GDSExpr) -> GDSExpr {
    super::text_operand(text).str().to_uppercase()
}

pub fn trim(text: GDSExpr) -> GDSExpr {
    super::text_operand(text).str().strip_chars(lit(NULL))
}

pub fn ltrim(text: GDSExpr) -> GDSExpr {
    super::text_operand(text).str().strip_chars_start(lit(NULL))
}

pub fn rtrim(text: GDSExpr) -> GDSExpr {
    super::text_operand(text).str().strip_chars_end(lit(NULL))
}

/// Polars reverses grapheme clusters, keeping combining marks with their base.
pub fn string_reverse(text: GDSExpr) -> GDSExpr {
    super::text_operand(text).str().reverse()
}

/// Replace all literal matches, including row-dependent search strings.
pub fn replace(text: GDSExpr, search: GDSExpr, replacement: GDSExpr) -> GDSExpr {
    row_functions::LITERAL_REPLACE.call(vec![text, search, replacement])
}

pub fn split(text: GDSExpr, delimiter: GDSExpr) -> GDSExpr {
    row_functions::CYPHER_SPLIT.call(vec![text, delimiter])
}

/// Literal CONTAINS. Null and non-string operands yield null.
pub fn contains(text: GDSExpr, search: GDSExpr) -> GDSExpr {
    row_functions::CYPHER_CONTAINS.call(vec![text, search])
}

/// Literal STARTS WITH. Null and non-string operands yield null.
pub fn starts_with(text: GDSExpr, prefix: GDSExpr) -> GDSExpr {
    row_functions::CYPHER_STARTS_WITH.call(vec![text, prefix])
}

/// Literal ENDS WITH. Null and non-string operands yield null.
pub fn ends_with(text: GDSExpr, suffix: GDSExpr) -> GDSExpr {
    row_functions::CYPHER_ENDS_WITH.call(vec![text, suffix])
}

fn boolean(value: GDSExpr) -> GDSExpr {
    row_functions::CYPHER_BOOL.call(vec![value])
}

/// Three-valued conjunction. False decides the result even with null.
pub fn and(left: GDSExpr, right: GDSExpr) -> GDSExpr {
    boolean(left).logical_and(boolean(right))
}

/// Three-valued disjunction. True decides the result even with null.
pub fn or(left: GDSExpr, right: GDSExpr) -> GDSExpr {
    boolean(left).logical_or(boolean(right))
}

pub fn xor(left: GDSExpr, right: GDSExpr) -> GDSExpr {
    boolean(left).xor(boolean(right))
}

pub fn not(value: GDSExpr) -> GDSExpr {
    boolean(value).not()
}

/// Ordered scalar tests preserve numeric precision. Null and incomparable
/// inputs produce null. Use Polars ordering for a total sort of a column.
fn order(left: GDSExpr, right: GDSExpr) -> GDSExpr {
    row_functions::SCALAR_ORDER.call(vec![left, right])
}

pub fn lt(left: GDSExpr, right: GDSExpr) -> GDSExpr {
    order(left, right).lt(lit(0i32))
}
pub fn lte(left: GDSExpr, right: GDSExpr) -> GDSExpr {
    order(left, right).lt_eq(lit(0i32))
}
pub fn gt(left: GDSExpr, right: GDSExpr) -> GDSExpr {
    order(left, right).gt(lit(0i32))
}
pub fn gte(left: GDSExpr, right: GDSExpr) -> GDSExpr {
    order(left, right).gt_eq(lit(0i32))
}
