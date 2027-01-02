//! The Polars items the rest of Collections may name, in one place.
//!
//! Organon is joined at the hip with Polars and does not reimplement its DSL, so
//! this is a choke point, not a wall. Everything above the dataframe layer (the
//! Dataset, MetaFrame and Corpus layers, and the examples) reaches Polars through
//! here instead of writing `polars::` paths, much as Python code writes
//! `import polars as pl`. That keeps the dependency visible in one file: a Polars
//! upgrade that renames or moves an item is absorbed here, and a test
//! (`dataset::core::polars`) fails if a `polars::` path reappears above the
//! layer.
//!
//! Inside this module the names are Polars' own: `pl::DataFrame` is Polars'
//! `DataFrame`, while a bare `DataFrame` elsewhere is our `GDSDataFrame`.
//! Prefer `GDSDataFrame`, `GDSLazyFrame`, `GDSPlan` and `GDSExpr` in public APIs;
//! use `pl::` for what has no GDS wrapper, such as `Series` and `DataType`.

pub use polars::df;
pub use polars::prelude::{QuantileMethod, RoundMode, TimeUnit, TimeZone, NULL};
pub(crate) use polars_plan::dsl::LazySerde;
pub(crate) use polars_plan::prelude::FunctionOptions;
pub(crate) use polars_plan::dsl::function_expr::{StructFunction, TemporalFunction};
pub use polars_plan::dsl::{DataTypeExpr, DataTypeFunction, EvalVariant, ListFunction, Operator};
pub(crate) use polars_utils::idx_vec::UnitVec;
pub(crate) use polars_plan::plans::{visitor::TreeWalker, DynLiteralValue};
pub use polars_utils::pl_path::PlRefPath;
pub use polars::prelude::{
    AnyValue, BooleanChunked, BooleanFunction, Column, DataFrame, DataType, Expr, Field, FunctionExpr, JoinArgs, JoinCoalesce, MaintainOrderJoin,
    IdxCa, IdxSize, LazyFrame, LiteralValue, NamedFrom, PlSmallStr, PolarsError, PolarsResult, Scalar, Schema,
    SchemaRef, Series, SortMultipleOptions, StringFunction,
};
