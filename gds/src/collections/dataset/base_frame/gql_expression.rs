//! Resolve graph-qualified row expressions into the existing Polars plan.
//!
//! Layer: Kernel. Target: conceptual validity and empirical adequacy.
//! Polars owns evaluation; this module resolves scope and rejects operations
//! that would change row cardinality or require a separate aggregate context.
//! Source correspondence: FQ parsing/expressions and parsing/operations/where.
//! This is a typed Rust/Polars scalar slice, not JS coercion or full FQ parity.

use super::{gql_match::MatchError, source_provider::SourceArguments};
use crate::collections::dataframe::{
    col,
    pl::{BooleanFunction, FunctionExpr, LiteralValue, StringFunction},
    GDSExpr,
};

pub(super) fn lower(
    expression: &GDSExpr,
    mut property: impl FnMut(&str, &str) -> Result<String, MatchError>,
    args: Option<&SourceArguments>,
) -> Result<GDSExpr, MatchError> {
    for node in expression {
        let supported = match node {
            GDSExpr::Column(_)
            | GDSExpr::Alias(..)
            | GDSExpr::BinaryExpr { .. }
            | GDSExpr::Cast { .. }
            | GDSExpr::Ternary { .. } => true,
            GDSExpr::Literal(LiteralValue::Scalar(_) | LiteralValue::Dyn(_)) => true,
            GDSExpr::Function { function, .. } => row_function(function),
            _ => false,
        };
        if !supported {
            return Err(MatchError::Invalid(format!(
                "unsupported row expression {node:?}; aggregates, windows, selectors and row-changing operations require their own query context"
            )));
        }
    }
    let mut error = None;
    let expression = expression.clone().map_expr(|node| {
        let GDSExpr::Column(name) = &node else {
            return node;
        };
        let replacement = if let Some(argument) = name.strip_prefix("$args.") {
            args.and_then(|args| args.get(argument))
                .map(|value| value.expression())
                .ok_or_else(|| {
                    MatchError::Invalid(format!("missing statement argument `{argument}`"))
                })
        } else if let Some((variable, name)) = name.split_once('.') {
            if variable.is_empty() || name.is_empty() {
                Err(MatchError::Invalid(
                    "graph expressions need a variable and property".into(),
                ))
            } else {
                property(variable, name).map(|name| col(&name))
            }
        } else {
            Err(MatchError::Invalid(format!(
                "unqualified column `{name}`; use gql_col(variable, property)"
            )))
        };
        match replacement {
            Ok(expression) => expression,
            Err(problem) => {
                if error.is_none() {
                    error = Some(problem);
                }
                node
            }
        }
    });
    match error {
        Some(error) => Err(error),
        None => Ok(expression),
    }
}

fn row_function(function: &FunctionExpr) -> bool {
    match function {
        FunctionExpr::Negate | FunctionExpr::FillNull | FunctionExpr::Pow(_) => true,
        FunctionExpr::Boolean(function) => matches!(
            function,
            BooleanFunction::Not
                | BooleanFunction::IsNull
                | BooleanFunction::IsNotNull
                | BooleanFunction::IsFinite
                | BooleanFunction::IsInfinite
                | BooleanFunction::IsNan
                | BooleanFunction::IsNotNan
                | BooleanFunction::AllHorizontal
                | BooleanFunction::AnyHorizontal
        ),
        FunctionExpr::StringExpr(function) => matches!(
            function,
            StringFunction::Lowercase
                | StringFunction::Uppercase
                | StringFunction::LenBytes
                | StringFunction::LenChars
                | StringFunction::StartsWith
                | StringFunction::EndsWith
                | StringFunction::Contains { .. }
                | StringFunction::CountMatches(_)
                | StringFunction::Slice
                | StringFunction::Head
                | StringFunction::Tail
                | StringFunction::StripChars
                | StringFunction::StripCharsStart
                | StringFunction::StripCharsEnd
                | StringFunction::StripPrefix
                | StringFunction::StripSuffix
                | StringFunction::Replace { .. }
        ),
        _ => false,
    }
}

#[cfg(test)]
mod tests;
