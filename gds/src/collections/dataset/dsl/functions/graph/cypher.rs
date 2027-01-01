//! Typed openCypher 9 list expressions. See Lists (pp. 16–18), Working
//! with null (p. 23) and List functions in ref/gql/openCypher9.pdf.
//! A query can use these rules without changing the FlowQuery builders.
use super::{gql_map, gql_size};
use crate::collections::dataframe::{
    list_ns, lit,
    pl::{DataType, NULL},
    row_functions, when, GDSExpr,
};

/// Map operands use checked Kernel property Maps. Entity operands require
/// their own graph bindings and are outside this overload.
pub use super::{
    gql_map_from_entries as properties, gql_map_get as property, gql_map_keys as keys,
};

// An untyped null literal needs an element type before a Polars list operation.
fn list_operand(items: GDSExpr) -> GDSExpr {
    if items == lit(NULL) {
        items.cast(DataType::List(Box::new(DataType::Null)))
    } else {
        items
    }
}

pub fn head(items: GDSExpr) -> GDSExpr {
    super::gql_head(list_operand(items))
}

pub fn last(items: GDSExpr) -> GDSExpr {
    super::gql_last(list_operand(items))
}

pub fn tail(items: GDSExpr) -> GDSExpr {
    super::gql_tail(list_operand(items))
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
    gql_size(list_operand(items)).cast(DataType::Int64)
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

/// IN is an existential comparison. A match wins over an unknown comparison,
/// and the empty list has no matches, even for a null needle.
pub fn in_list(value: GDSExpr, items: GDSExpr) -> GDSExpr {
    any(items, |item| item.eq(value))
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
