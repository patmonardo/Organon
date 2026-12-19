//! Array namespace for GDSSeries (py-polars inspired).

use crate::collections::dataframe::GDSSeries;
use polars::prelude::{Expr, Literal, PolarsResult, Series};

use crate::collections::dataframe::expr::SeriesExprArray;
use crate::collections::dataframe::expressions::array::ExprArray;

#[derive(Debug, Clone)]
pub struct ArrayNameSpace {
    series: Series,
}

impl ArrayNameSpace {
    pub fn new(series: Series) -> Self {
        Self { series }
    }

    pub fn series(&self) -> &Series {
        &self.series
    }

    pub fn into_series(self) -> Series {
        self.series
    }

    fn apply_expr<F>(&self, f: F) -> PolarsResult<GDSSeries>
    where
        F: FnOnce(ExprArray) -> Expr,
    {
        SeriesExprArray::new(self.series.clone())
            .apply(f)
            .map(GDSSeries::new)
    }

    fn apply_expr_result<F>(&self, f: F) -> PolarsResult<GDSSeries>
    where
        F: FnOnce(ExprArray) -> PolarsResult<Expr>,
    {
        SeriesExprArray::new(self.series.clone())
            .apply_result(f)
            .map(GDSSeries::new)
    }

    pub fn len(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.len())
    }

    pub fn min(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.min())
    }

    pub fn max(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.max())
    }

    pub fn sum(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.sum())
    }

    pub fn dot(&self, other: impl Into<Expr>) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.dot(other))
    }

    pub fn mean(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.mean())
    }

    pub fn std(&self, ddof: u8) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.std(ddof))
    }

    pub fn var(&self, ddof: u8) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.var(ddof))
    }

    pub fn median(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.median())
    }

    pub fn unique(&self, maintain_order: bool) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.unique(maintain_order))
    }

    pub fn n_unique(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.n_unique())
    }

    pub fn to_list(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.to_list())
    }

    pub fn any(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.any())
    }

    /// A true decides the result. Otherwise a missing element leaves it unknown.
    pub fn any_kleene(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.any_kleene())
    }

    pub fn all(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.all())
    }

    /// A false decides the result. Otherwise a missing element leaves it unknown.
    pub fn all_kleene(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.all_kleene())
    }

    pub fn sort(&self, descending: bool, nulls_last: bool) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.sort(descending, nulls_last))
    }

    pub fn reverse(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.reverse())
    }

    pub fn arg_min(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.arg_min())
    }

    pub fn arg_max(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.arg_max())
    }

    pub fn get(&self, index: i64, null_on_oob: bool) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.get(index, null_on_oob))
    }

    pub fn get_expr(&self, index: Expr, null_on_oob: bool) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.get_expr(index, null_on_oob))
    }

    pub fn first(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.first())
    }

    pub fn last(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.last())
    }

    pub fn join(&self, separator: &str, ignore_nulls: bool) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.join(separator, ignore_nulls))
    }

    pub fn join_expr(&self, separator: Expr, ignore_nulls: bool) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.join_expr(separator, ignore_nulls))
    }

    pub fn explode_with_options(
        &self,
        empty_as_null: bool,
        keep_nulls: bool,
    ) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.explode_with_options(empty_as_null, keep_nulls))
    }

    pub fn explode(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.explode())
    }

    pub fn contains<I: Literal>(&self, item: I, nulls_equal: bool) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.contains(item, nulls_equal))
    }

    pub fn contains_expr(&self, item: Expr, nulls_equal: bool) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.contains_expr(item, nulls_equal))
    }

    pub fn count_matches<I: Literal>(&self, item: I) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.count_matches(item))
    }

    pub fn count_matches_expr(&self, item: Expr) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.count_matches_expr(item))
    }

    pub fn to_struct(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.to_struct())
    }

    pub fn to_struct_named(&self, names: &[&str]) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.to_struct_named(names))
    }

    pub fn slice(
        &self,
        offset: i64,
        length: impl Into<Option<i64>>,
        as_array: bool,
    ) -> PolarsResult<GDSSeries> {
        self.apply_expr_result(|expr| expr.slice(offset, length, as_array))
    }

    pub fn slice_expr(
        &self,
        offset: Expr,
        length: impl Into<Option<Expr>>,
        as_array: bool,
    ) -> PolarsResult<GDSSeries> {
        self.apply_expr_result(|expr| expr.slice_expr(offset, length, as_array))
    }

    pub fn head(&self, n: i64, as_array: bool) -> PolarsResult<GDSSeries> {
        self.apply_expr_result(|expr| expr.head(n, as_array))
    }

    pub fn head_expr(&self, n: Expr, as_array: bool) -> PolarsResult<GDSSeries> {
        self.apply_expr_result(|expr| expr.head_expr(n, as_array))
    }

    pub fn tail(&self, n: i64, as_array: bool) -> PolarsResult<GDSSeries> {
        self.apply_expr_result(|expr| expr.tail(n, as_array))
    }

    pub fn tail_expr(&self, n: Expr, as_array: bool) -> PolarsResult<GDSSeries> {
        self.apply_expr_result(|expr| expr.tail_expr(n, as_array))
    }

    pub fn shift(&self, n: i64) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.shift(n))
    }

    pub fn shift_expr(&self, n: Expr) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.shift_expr(n))
    }

    pub fn eval(&self, expr: Expr, as_list: bool) -> PolarsResult<GDSSeries> {
        self.apply_expr(|e| e.eval(expr, as_list))
    }

    pub fn agg(&self, expr: Expr) -> PolarsResult<GDSSeries> {
        self.apply_expr(|e| e.agg(expr))
    }
}
