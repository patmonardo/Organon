//! Struct namespace for GDSSeries (py-polars inspired).

use crate::collections::dataframe::{col_exact, GDSDataFrame, GDSSeries};
use polars::prelude::{Expr, PlSmallStr, PolarsResult, Series};

use crate::collections::dataframe::expr::SeriesExprStruct;
use crate::collections::dataframe::expressions::structure::ExprStruct;

#[derive(Debug, Clone)]
pub struct StructNameSpace {
    series: Series,
}

impl StructNameSpace {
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
        F: FnOnce(ExprStruct) -> Expr,
    {
        SeriesExprStruct::new(self.series.clone())
            .apply(f)
            .map(GDSSeries::new)
    }

    pub fn field(&self, name: &str) -> PolarsResult<GDSSeries> {
        self.field_by_name(name)
    }

    /// A Series must select one field. Use multiple_fields for patterns.
    pub fn field_by_name(&self, name: &str) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.field_by_name(name))
    }

    pub fn field_exact(&self, name: &str) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.field_exact(name))
    }

    pub fn field_many(&self, names: &[&str]) -> PolarsResult<GDSDataFrame> {
        self.multiple_fields(names)
    }

    pub fn multiple_fields(&self, names: &[&str]) -> PolarsResult<GDSDataFrame> {
        let expr = ExprStruct::new(col_exact(self.series.name())).multiple_fields(names);
        GDSDataFrame::from_series(vec![self.series.clone()])?.select(&[expr])
    }

    pub fn field_by_index(&self, index: i64) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.field_by_index(index))
    }

    pub fn unnest(&self) -> PolarsResult<GDSDataFrame> {
        GDSSeries::new(self.series.clone()).struct_unnest()
    }

    pub fn rename_fields(&self, names: &[&str]) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.rename_fields(names))
    }

    pub fn rename_fields_pl(&self, names: &[PlSmallStr]) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.rename_fields_pl(names))
    }

    pub fn json_encode(&self) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.json_encode())
    }

    pub fn drop(&self, names: &[&str], strict: bool) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.drop(names, strict))
    }

    pub fn eval(&self, fields: Vec<Expr>) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.eval(fields))
    }

    pub fn with_fields(&self, fields: Vec<Expr>) -> PolarsResult<GDSSeries> {
        self.apply_expr(|expr| expr.with_fields(fields))
    }
}
