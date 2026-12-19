//! Column selector helpers.

use polars::prelude::{col as pl_col, Expr};

/// The current item in a list or array expression.
pub fn element() -> Expr {
    Expr::Element
}

pub fn col(name: &str) -> Expr {
    pl_col(name)
}

/// Address one column literally, even if its name looks like a selector.
pub fn col_exact(name: &str) -> Expr {
    Expr::Column(name.into())
}

pub fn cols(names: &[&str]) -> Vec<Expr> {
    names.iter().map(|name| pl_col(*name)).collect()
}

pub fn expr_col(name: &str) -> Expr {
    pl_col(name)
}

pub fn expr_cols(names: &[&str]) -> Vec<Expr> {
    names.iter().map(|name| pl_col(*name)).collect()
}
