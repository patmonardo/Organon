//! FlowQuery graph/data_resolver.ts extractArgs for eager virtual reads.
//! Evaluate the property map before any candidate rows exist.
use super::super::{
    gql_expression::{self, ExpressionInputs},
    gql_match::MatchError,
    source_provider::{SourceArguments, SourceValue},
};
use crate::collections::dataframe::{
    pl::{AnyValue, DataFrame, PolarsError, PolarsResult},
    GDSDataFrame, GDSExpr,
};
use std::collections::BTreeMap;

fn invalid(key: &str, reason: impl std::fmt::Display) -> PolarsError {
    PolarsError::ComputeError(format!("virtual property `{key}`: {reason}").into())
}

/// Local Component checks also accept ordinary Polars column expressions.
/// Substitute only caller parameters, leaving those row references intact.
pub(crate) fn bind_local(expr: &GDSExpr, args: Option<&SourceArguments>) -> PolarsResult<GDSExpr> {
    let mut missing = None;
    let bound = gql_expression::resolve_columns(expr.clone(), &mut |node| {
        if let GDSExpr::Column(name) = &node {
            if let Some(key) = name.strip_prefix("$args.") {
                if let Some(value) = args.and_then(|args| args.get(key)) {
                    return value.expression();
                }
                missing = Some(PolarsError::ComputeError(
                    format!("missing statement argument `{key}`").into(),
                ));
            }
        }
        node
    });
    missing.map_or(Ok(bound), Err)
}

pub(crate) fn bind_properties(
    properties: &BTreeMap<String, GDSExpr>,
    args: Option<&SourceArguments>,
) -> PolarsResult<BTreeMap<String, GDSExpr>> {
    properties
        .iter()
        .map(|(key, expr)| Ok((key.clone(), bind_local(expr, args)?)))
        .collect()
}

/// Bind qualified graph references on an execution copy. Caller arguments,
/// LET names and lexical list variables belong to their own scopes.
pub(crate) fn bind_row(
    expr: &GDSExpr,
    lookup: &mut impl FnMut(&str, &str) -> PolarsResult<GDSExpr>,
) -> PolarsResult<GDSExpr> {
    let mut failure = None;
    let bound = gql_expression::resolve_columns(expr.clone(), &mut |node| {
        if failure.is_none() {
            if let GDSExpr::Column(name) = &node {
                if !name.starts_with('$') {
                    if let Some((alias, field)) = name.split_once('.') {
                        match lookup(alias, field) {
                            Ok(value) => return value,
                            Err(err) => failure = Some(err),
                        }
                    }
                }
            }
        }
        node
    });
    failure.map_or(Ok(bound), Err)
}

pub(crate) fn scalar(key: &str, value: AnyValue<'_>) -> PolarsResult<SourceValue> {
    match value {
        AnyValue::String(text) => Ok(SourceValue::String(text.into())),
        AnyValue::StringOwned(text) => Ok(SourceValue::String(text.to_string())),
        AnyValue::Boolean(flag) => Ok(SourceValue::Bool(flag)),
        number if number.is_integer() || number.is_float() => {
            let n = number
                .extract::<f64>()
                .ok_or_else(|| invalid(key, "invalid number"))?;
            if number.is_integer() {
                let converted = AnyValue::Float64(n);
                let exact = match number.extract::<i128>() {
                    Some(i) => converted.extract::<i128>() == Some(i),
                    None => converted.extract::<u128>() == number.extract::<u128>(),
                };
                if !exact {
                    return Err(invalid(key, "integer loses precision as a source number"));
                }
            }
            Ok(SourceValue::Number(n))
        }
        other => Err(invalid(
            key,
            format!(
                "expected a string, number or boolean, got {}",
                other.dtype()
            ),
        )),
    }
}

/// Conservative conversion shared by pattern properties and WHERE hints.
pub(in crate::collections::dataset::base_frame) fn literal_value(
    expr: &GDSExpr,
) -> Option<SourceValue> {
    use crate::collections::dataframe::pl::{DynLiteralValue, LiteralValue};
    let GDSExpr::Literal(value) = expr else {
        return None;
    };
    if matches!(value, LiteralValue::Dyn(DynLiteralValue::List(_))) {
        return None;
    }
    let LiteralValue::Scalar(value) = value.clone().materialize() else {
        return None;
    };
    finite_value(value.as_any_value())
}

pub(in crate::collections::dataset::base_frame) fn finite_value(
    value: AnyValue<'_>,
) -> Option<SourceValue> {
    let value = scalar("source predicate", value).ok()?;
    (!matches!(value,SourceValue::Number(n) if !n.is_finite())).then_some(value)
}

/// None preserves the ordinary unparameterized cache path. Explicit arguments
/// remain available to expressions, with authored properties taking precedence.
pub(super) fn extract(
    properties: Option<&BTreeMap<String, GDSExpr>>,
    args: Option<&SourceArguments>,
) -> PolarsResult<Option<SourceArguments>> {
    let Some(properties) = properties.filter(|map| !map.is_empty()) else {
        return Ok(None);
    };
    let inputs = ExpressionInputs {
        args,
        ..Default::default()
    };
    let variables = Default::default();
    let mut expressions = Vec::with_capacity(properties.len());
    for (key, expr) in properties {
        let expression = gql_expression::lower(
            expr,
            |alias, property| {
                Err(MatchError::Invalid(format!(
                    "cannot read {alias}.{property} before resolving the source"
                )))
            },
            &variables,
            inputs,
        )
        .map_err(|err| invalid(key, err))?;
        expressions.push(expression.alias(key));
    }
    let values = GDSDataFrame::new(DataFrame::new(1, vec![])?)
        .lazy()
        .select_exprs(expressions)
        .collect()?;
    let mut output = args.cloned().unwrap_or_default();
    for key in properties.keys() {
        output.insert(key.clone(), scalar(key, values.column(key)?.get(0)?)?);
    }
    Ok(Some(output))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::lit;
    #[test]
    fn typed_scalars_are_evaluated_together_and_empty_maps_do_not_bypass_cache() {
        let properties = [
            ("score".into(), lit(2i64) + lit(3i64)),
            ("enabled".into(), lit(2i64).gt(lit(1i64))),
            ("tag".into(), lit("noun")),
        ]
        .into();
        let values = extract(Some(&properties), None).unwrap().unwrap();
        assert_eq!(values["score"], SourceValue::Number(5.0));
        assert_eq!(values["enabled"], SourceValue::Bool(true));
        assert_eq!(values["tag"], SourceValue::String("noun".into()));
        assert!(extract(Some(&BTreeMap::new()), None).unwrap().is_none());
    }
}
