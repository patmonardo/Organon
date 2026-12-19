//! Expression parsing helpers (py-polars inspired).

use polars::error::PolarsError;
use polars::lazy::dsl::as_struct;
use polars::prelude::{col, lit, AnyValue, Expr, LiteralValue, Series};

use crate::collections::dataframe::{selectors::Selector, GDSSeries};

/// Input types that can be parsed into Polars expressions.
#[derive(Debug, Clone)]
pub enum ExprInput {
    Expr(Expr),
    /// Raw string input (interpreted as column name or literal).
    String(String),
    /// Explicit column name (always treated as a column).
    Column(String),
    Literal(AnyValue<'static>),
    Series(Series),
    Selector(Selector),
}

impl ExprInput {
    pub fn column(name: impl Into<String>) -> Self {
        Self::Column(name.into())
    }

    pub fn string(value: impl Into<String>) -> Self {
        Self::String(value.into())
    }

    pub fn literal(value: AnyValue<'static>) -> Self {
        Self::Literal(value)
    }

    pub fn series(value: Series) -> Self {
        Self::Series(value)
    }

    pub fn selector(value: Selector) -> Self {
        Self::Selector(value)
    }
}

impl From<Expr> for ExprInput {
    fn from(value: Expr) -> Self {
        Self::Expr(value)
    }
}

impl From<&str> for ExprInput {
    fn from(value: &str) -> Self {
        Self::String(value.to_string())
    }
}

impl From<String> for ExprInput {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<AnyValue<'static>> for ExprInput {
    fn from(value: AnyValue<'static>) -> Self {
        Self::Literal(value)
    }
}

impl From<GDSSeries> for ExprInput {
    fn from(value: GDSSeries) -> Self {
        Self::Series(value.into_series())
    }
}

impl From<&GDSSeries> for ExprInput {
    fn from(value: &GDSSeries) -> Self {
        Self::Series(value.series().clone())
    }
}

impl polars::prelude::Literal for GDSSeries {
    fn lit(self) -> Expr {
        self.into()
    }
}

impl polars::prelude::Literal for &GDSSeries {
    fn lit(self) -> Expr {
        self.into()
    }
}

impl From<GDSSeries> for Expr {
    fn from(value: GDSSeries) -> Self {
        lit(value.into_series())
    }
}

impl From<&GDSSeries> for Expr {
    fn from(value: &GDSSeries) -> Self {
        lit(value.series().clone())
    }
}

impl From<Series> for ExprInput {
    fn from(value: Series) -> Self {
        Self::Series(value)
    }
}

impl From<Selector> for ExprInput {
    fn from(value: Selector) -> Self {
        Self::Selector(value)
    }
}

/// Options controlling expression parsing behavior.
#[derive(Debug, Clone, Copy)]
pub struct ParseExprOptions {
    pub str_as_lit: bool,
    pub structify: bool,
    pub require_selector: bool,
}

impl Default for ParseExprOptions {
    fn default() -> Self {
        Self {
            str_as_lit: false,
            structify: false,
            require_selector: false,
        }
    }
}

impl From<bool> for ExprInput {
    fn from(value: bool) -> Self {
        Self::Literal(AnyValue::Boolean(value))
    }
}

/// Strings name columns by default. A scalar literal must remain scalar so
/// Polars can broadcast it alongside any number of input rows.
pub fn parse_into_expression(
    input: impl Into<ExprInput>,
    options: ParseExprOptions,
) -> Result<Expr, PolarsError> {
    let expr = match input.into() {
        ExprInput::Expr(expr) => expr,
        ExprInput::Selector(selector) => selector.as_expr(),
        ExprInput::String(value) if options.str_as_lit => lit(value),
        ExprInput::String(value) => col(value),
        ExprInput::Column(value) => Expr::Column(value.into()),
        ExprInput::Literal(value) => lit(LiteralValue::from(value)),
        ExprInput::Series(value) => lit(value),
    };
    if options.require_selector && !expr.clone().meta().is_column_selection(false) {
        return Err(PolarsError::InvalidOperation(
            "expected a column name or selector".into(),
        ));
    }
    if options.structify {
        let unaliased = expr.clone().meta().undo_aliases();
        if unaliased.clone().meta().has_multiple_outputs() {
            return Ok(match expr.clone().meta().output_name() {
                Ok(name) => as_struct(vec![unaliased]).alias(name),
                Err(_) => as_struct(vec![expr]),
            });
        }
    }
    Ok(expr)
}

/// Python positional expressions followed by keyword expressions in call order.
/// Selectors remain in the plan until schema resolution.
pub fn parse_projection(
    inputs: &[ExprInput],
    named: &[(&str, ExprInput)],
    options: ParseExprOptions,
) -> Result<Vec<Expr>, PolarsError> {
    let mut exprs = inputs
        .iter()
        .cloned()
        .map(|input| parse_into_expression(input, options))
        .collect::<Result<Vec<_>, _>>()?;
    for (name, input) in named {
        exprs.push(parse_into_expression(input.clone(), options)?.alias(*name));
    }
    Ok(exprs)
}
