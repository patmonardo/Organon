//! Eager property Map operations share the deferred expression implementation.
use crate::collections::dataframe::{expr::SeriesExprMap, expressions::map::ExprMap, GDSSeries};
use polars::prelude::{lit, Expr, Literal, PolarsResult, Series};

#[derive(Debug, Clone)]
pub struct MapNameSpace {
    series: Series,
}

impl MapNameSpace {
    pub fn new(series: Series) -> Self {
        Self { series }
    }

    pub fn series(&self) -> &Series {
        &self.series
    }

    pub fn into_series(self) -> Series {
        self.series
    }

    fn apply_expr(&self, build: impl FnOnce(ExprMap) -> Expr) -> PolarsResult<GDSSeries> {
        SeriesExprMap::new(self.series.clone())
            .apply(build)
            .map(GDSSeries::new)
    }

    pub fn entries(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(ExprMap::entries)
    }

    pub fn keys(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(ExprMap::keys)
    }

    pub fn values(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(ExprMap::values)
    }

    pub fn len(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(ExprMap::len)
    }

    pub fn contains_key(&self, key: impl Literal) -> PolarsResult<GDSSeries> {
        self.apply_expr(|map| map.contains_key(lit(key)))
    }

    pub fn get(&self, key: impl Literal) -> PolarsResult<GDSSeries> {
        self.apply_expr(|map| map.get(lit(key)))
    }
}
