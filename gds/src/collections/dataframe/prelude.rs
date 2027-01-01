//! Standalone Frame, LazyFrame and Plan authoring with Polars as the engine.
//! The combined `gds::dsl` also exports Dataset's distinct `Plan`.

pub use super::expr::{arr_ns, list_ns, map_ns, str_ns, struct_ns};
pub use super::expressions::{
    array::ExprArray, list::ExprList, map::ExprMap, string::ExprString, structure::ExprStruct,
};
pub use super::functions::{
    aggregation::*, col_exact, concat_arr, concat_list, concat_str, dtype_of, field,
    format as format_str, len, record, structure,
};
pub use super::pl::{AnyValue, DataType, PolarsResult, QuantileMethod, Series};
pub use super::selectors as cs;
pub use super::utils::parse::{
    parse_into_expression, parse_projection, ExprInput, ParseExprOptions,
};
pub use super::{
    col, element, lit, when, DataFrame, DataFramePlanError, GDSDataFrame, GDSExpr, GDSFrameError,
    GDSIrPlan, GDSLazyFrame, GDSPlan, GDSSeries, PolarsSortMultipleOptions, PreparedDataFramePlan,
    QueryOptFlags, Schema, SchemaDType, SchemaError, Selector, TableBuilder,
};
pub use crate::{agg, expr, filter, group_by, join, mutate, select, tbl, tbl_def};
pub use polars::prelude::{
    SortOptions, StrptimeOptions, TimeUnit, UnicodeForm, WindowMapping, NULL,
};
pub use polars::series::ops::NullBehavior;
pub use polars_ops::prelude::SetOperation;
