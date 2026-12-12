//! Polars DataFrame integration for Collections.

pub mod column;
pub mod config;
pub mod datatype_expr;
pub mod datatypes;
pub mod dsl_plan;
pub mod errors;
pub mod expr;
pub mod expressions;
pub mod fingerprint;
pub mod frame;
pub mod functions;
pub mod interchange;
pub mod ir_plan;
pub mod lazy;
pub mod namespace;
pub mod namespaces;
pub mod pl;
pub mod row;
pub mod schema;
pub mod selectors;
pub mod series;
pub mod streaming;
pub(crate) mod row_functions;
mod string_distance;
pub mod table;
pub mod utils;
pub mod workbench;

pub mod macros;
pub mod prelude;

pub use column::*;
pub use datatype_expr::*;
pub use datatypes::*;
pub use dsl_plan::*;
pub use expr::*;
pub use frame::*;
pub use functions::*;
pub use interchange::*;
pub use ir_plan::*;
pub use lazy::*;
pub use namespace::*;
pub use row::*;
pub use schema::*;
pub use selectors::{
    expand_exprs, expand_selector, selector_all, selector_by_dtype, selector_by_name,
    selector_contains, selector_matches, selector_numeric, selector_starts_with, selector_string,
    selector_temporal, Selector,
};
pub use series::*;
pub use streaming::*;
pub use table::*;
pub use workbench::*;

/// The Organon `DataFrame`: the Collections wrapper over `polars::prelude::DataFrame`.
///
/// Polars' own type stays addressable by its full path; inside Organon the bare
/// name `DataFrame` means this one, which is the Base moment of a Dataset.
pub type DataFrame = GDSDataFrame;
pub type GDSExpr = polars::prelude::Expr;
pub type FillNullStrategy = polars::prelude::FillNullStrategy;
pub type PolarsSortMultipleOptions = polars::prelude::SortMultipleOptions;
pub type UniqueKeepStrategy = polars::prelude::UniqueKeepStrategy;
pub type JoinType = polars::prelude::JoinType;
pub use errors::GDSFrameError;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bare_dataframe_names_the_organon_frame_over_the_polars_body() {
        let frame: DataFrame = GDSDataFrame::new(polars::prelude::DataFrame::empty());
        let body: polars::prelude::DataFrame = frame.into_inner();
        assert_eq!(body.shape(), (0, 0));
    }
}
