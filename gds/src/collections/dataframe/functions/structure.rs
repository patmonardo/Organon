//! Struct construction helpers.

use polars::lazy::dsl::as_struct as pl_as_struct;
use polars::prelude::Expr;

pub fn structure(exprs: Vec<Expr>) -> Expr {
    pl_as_struct(exprs)
}

pub fn record(exprs: Vec<Expr>) -> Expr {
    structure(exprs)
}

/// Refer to a field of the current struct in `eval` or `with_fields`.
pub fn field(name: &str) -> Expr {
    Expr::Field([name.into()].into())
}
