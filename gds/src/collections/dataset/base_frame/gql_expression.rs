//! Resolve graph-qualified row expressions into the existing Polars plan.
//!
//! Layer: Kernel. Target: conceptual validity and empirical adequacy.
//! Polars owns evaluation; this module resolves scope and rejects operations
//! that would change row cardinality or require a separate aggregate context.
//! Source correspondence: FQ parsing/expressions and parsing/operations/where.
//! This is a typed Rust/Polars scalar slice, not JS coercion or full FQ parity.

use std::sync::Arc;

use super::{gql_ir::list_scope, gql_match::MatchError, source_provider::SourceArguments};
use crate::collections::dataframe::{
    col,
    pl::{
        BooleanFunction, DataTypeExpr, DataTypeFunction, EvalVariant, FunctionExpr, ListFunction,
        LiteralValue, StringFunction, StructFunction, TemporalFunction, UnitVec,
    },
    row_functions, structure, GDSExpr,
};

/// Runtime constants stay separate from provider arguments and lexical row aliases.
#[derive(Clone, Copy, Default)]
pub(super) struct ExpressionInputs<'a> {
    pub args: Option<&'a SourceArguments>,
    pub scalars: Option<&'a std::collections::BTreeMap<String, GDSExpr>>,
}

pub(super) fn lower(
    expression: &GDSExpr,
    mut property: impl FnMut(&str, &str) -> Result<String, MatchError>,
    variables: &std::collections::HashMap<String, String>,
    args: ExpressionInputs<'_>,
) -> Result<GDSExpr, MatchError> {
    lower_row(
        expression,
        |alias, name| property(alias, name).map(|key| col(&key)),
        variables,
        args,
        |alias, op| {
            Err(MatchError::Invalid(format!(
                "{}({alias}) requires a graph row",
                op.name()
            )))
        },
    )
}

pub(super) fn lower_row(
    expression: &GDSExpr,
    mut property: impl FnMut(&str, &str) -> Result<GDSExpr, MatchError>,
    variables: &std::collections::HashMap<String, String>,
    args: ExpressionInputs<'_>,
    mut entity: impl FnMut(&str, super::gql_ir::EntityField) -> Result<GDSExpr, MatchError>,
) -> Result<GDSExpr, MatchError> {
    validate(expression, &mut Vec::new())?;
    let mut error = None;
    let expression = resolve_columns(expression.clone(), &mut |node| {
        // map_expr visits the list and its body before the Eval node.
        if let GDSExpr::Eval {
            expr,
            evaluation,
            variant: EvalVariant::List,
        } = node
        {
            return bind_list_scope(expr, evaluation);
        }
        let GDSExpr::Column(name) = &node else {
            return node;
        };
        if list_scope::distance(name).is_some() {
            return node;
        }
        let replacement = if let Some((op, alias)) = super::gql_ir::EntityField::parse(name) {
            entity(alias, op)
        } else if let Some(argument) = name.strip_prefix("$args.") {
            args.args
                .and_then(|args| args.get(argument))
                .map(|value| value.expression())
                .ok_or_else(|| {
                    MatchError::Invalid(format!("missing statement argument `{argument}`"))
                })
        } else if let Some(binding) = name.strip_prefix("$let.") {
            args.scalars
                .and_then(|values| values.get(binding))
                .cloned()
                .ok_or_else(|| MatchError::Invalid(format!("Binding '{binding}' is not defined")))
        } else if let Some(alias) = name.strip_prefix("$with.") {
            variables
                .get(alias)
                .map(|key| col(key))
                .ok_or_else(|| MatchError::Invalid(format!("unbound WITH variable `{alias}`")))
        } else if let Some((variable, name)) = name.split_once('.') {
            if variable.is_empty() || name.is_empty() {
                Err(MatchError::Invalid(
                    "graph expressions need a variable and property".into(),
                ))
            } else {
                property(variable, name)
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
        None => Ok(guard_conversions(expression, None)),
    }
}

// Polars treats dtype tests as leaves. Their operands still need the same
// graph property, argument and WITH resolution as the value being converted.
pub(super) fn resolve_columns(
    expr: GDSExpr,
    resolve: &mut impl FnMut(GDSExpr) -> GDSExpr,
) -> GDSExpr {
    expr.map_expr(|node| match node {
        GDSExpr::DataTypeFunction(DataTypeFunction::Eq(DataTypeExpr::OfExpr(input), dtype)) => {
            // OfExpr rejects unresolved literal types. Materialize only the
            // type probe so ordinary arithmetic retains Polars inference.
            let input = resolve_columns(*input, resolve).map_expr(|expr| match expr {
                GDSExpr::Literal(value) => GDSExpr::Literal(value.materialize()),
                other => other,
            });
            DataTypeExpr::OfExpr(Box::new(input)).equals(dtype)
        }
        _ => resolve(node),
    })
}

// Polars list.eval only permits element references. For a correlated
// body, each element becomes {item, row: {c0, c1, ...}}. Keep the authored
// expression intact for lineage. Arguments are already literals here.
fn bind_list_scope(items: Arc<GDSExpr>, body: Arc<GDSExpr>) -> GDSExpr {
    if !body
        .as_ref()
        .into_iter()
        .any(|node| matches!(node, GDSExpr::Column(_)))
    {
        return GDSExpr::Eval {
            expr: items,
            evaluation: body,
            variant: EvalVariant::List,
        };
    }
    let mut fields = std::collections::BTreeMap::new();
    // Inner evaluations are already bound. Only rewrite this body's
    // references and the sources supplying those inner evaluations.
    let body = list_scope::rewrite(
        Arc::unwrap_or_clone(body),
        0,
        &mut |node, depth| match node {
            _ if depth != 0 => node,
            GDSExpr::Element => GDSExpr::Element.struct_().field_by_name("item"),
            GDSExpr::Column(name) => {
                let next = fields.len();
                let key = fields.entry(name).or_insert_with(|| format!("c{next}"));
                GDSExpr::Element
                    .struct_()
                    .field_by_name("row")
                    .struct_()
                    .field_by_name(key)
            }
            other => other,
        },
    );
    let row = structure(
        fields
            .into_iter()
            .map(|(name, key)| {
                // Pass an outer element through one enclosing list at a time.
                let source = match list_scope::distance(&name) {
                    Some(levels) => list_scope::reference(levels - 1),
                    None => GDSExpr::Column(name),
                };
                source.alias(key)
            })
            .collect(),
    );
    row_functions::LIST_SCOPE
        .call(vec![Arc::unwrap_or_clone(items), row])
        .list()
        .eval(body)
}

fn validate(expression: &GDSExpr, scopes: &mut Vec<bool>) -> Result<(), MatchError> {
    // Only the top of a list body may filter, and only the element itself.
    // Every node inside the predicate must be a scalar operation.
    let root = match expression {
        GDSExpr::Filter { input, by }
            if !scopes.is_empty() && matches!(input.as_ref(), GDSExpr::Element) =>
        {
            *scopes.last_mut().unwrap() = true;
            by.as_ref()
        }
        _ => expression,
    };
    let mut pending = UnitVec::from([root]);
    while let Some(node) = pending.pop() {
        if scopes.is_empty() && row_functions::is_random(node) {
            continue;
        }
        let supported = match node {
            GDSExpr::DataTypeFunction(DataTypeFunction::Eq(
                DataTypeExpr::OfExpr(input),
                DataTypeExpr::Literal(_),
            )) => {
                pending.push(input.as_ref());
                true
            }
            GDSExpr::Element if !scopes.is_empty() => {
                *scopes.last_mut().unwrap() = true;
                true
            }
            GDSExpr::Column(name) => {
                if let Some(levels) = list_scope::distance(name) {
                    let Some(used) = scopes.iter_mut().rev().nth(levels) else {
                        return Err(MatchError::Invalid("unbound outer list element".into()));
                    };
                    *used = true;
                }
                true
            }
            GDSExpr::Alias(..)
            | GDSExpr::BinaryExpr { .. }
            | GDSExpr::Cast { .. }
            | GDSExpr::Ternary { .. } => true,
            GDSExpr::Literal(LiteralValue::Scalar(_) | LiteralValue::Dyn(_)) => true,
            // A list-local Boolean reduction consumes only its own element.
            // Other aggregations still require an explicit query context.
            GDSExpr::Eval {
                expr,
                evaluation,
                variant: EvalVariant::ListAgg,
            } if matches!(evaluation.as_ref(), GDSExpr::Function {
                    function: FunctionExpr::Boolean(BooleanFunction::Any { .. } | BooleanFunction::All { .. }),
                    input,
                } if matches!(input.as_slice(), [GDSExpr::Element])) =>
            {
                pending.push(expr.as_ref());
                continue;
            }
            // Reverse the elements of this list only. A top-level reverse
            // would reorder values independently of their row witnesses.
            GDSExpr::Eval {
                expr,
                evaluation,
                variant: EvalVariant::List,
            } if matches!(evaluation.as_ref(), GDSExpr::Function {
                function: FunctionExpr::Reverse, input,
            } if matches!(input.as_slice(), [GDSExpr::Element])) =>
            {
                pending.push(expr.as_ref());
                continue;
            }
            // A nested body can be the only use of an enclosing element.
            GDSExpr::Eval {
                expr,
                evaluation,
                variant: EvalVariant::List,
            } => {
                scopes.push(false);
                validate(evaluation, scopes)?;
                if scopes.pop() != Some(true) {
                    return Err(MatchError::Invalid(
                        "list evaluation must preserve element scope".into(),
                    ));
                }
                pending.push(expr.as_ref());
                continue;
            }
            GDSExpr::Function {
                function: FunctionExpr::Coalesce,
                input,
            } => !input.is_empty(),
            // Polars inserts each input at a byte offset in the literal text.
            // Validate the plan shape before the formatter indexes UTF-8.
            GDSExpr::Function {
                function: FunctionExpr::StringExpr(StringFunction::Format { format, insertions }),
                input,
            } => {
                !input.is_empty()
                    && input.len() == insertions.len()
                    && insertions.is_sorted()
                    && insertions.iter().all(|&at| format.is_char_boundary(at))
            }
            // A record and a list of entries preserve the current row.
            // Only exact field access is scalar. Selectors can expand columns.
            GDSExpr::Function {
                function: FunctionExpr::AsStruct | FunctionExpr::ListExpr(ListFunction::Concat),
                input,
            } => !input.is_empty(),
            GDSExpr::Function {
                function:
                    FunctionExpr::StructExpr(
                        StructFunction::FieldByName(_) | StructFunction::JsonEncode,
                    )
                    | FunctionExpr::StringExpr(StringFunction::JsonDecode(DataTypeExpr::Literal(_))),
                input,
            } => input.len() == 1,
            GDSExpr::AnonymousFunction { .. } => row_functions::is_builtin(node),
            GDSExpr::Function { function, .. } => row_function(function),
            _ => false,
        };
        if !supported {
            return Err(MatchError::Invalid(format!(
                "unsupported row expression {node:?}; aggregates, windows, selectors and row-changing operations require their own query context"
            )));
        }
        node.nodes(&mut pending);
    }
    Ok(())
}

fn row_function(function: &FunctionExpr) -> bool {
    match function {
        FunctionExpr::Negate
        | FunctionExpr::Abs
        | FunctionExpr::Ceil
        | FunctionExpr::Floor
        | FunctionExpr::FillNull
        | FunctionExpr::Pow(_)
        | FunctionExpr::Log
        | FunctionExpr::Round { .. } => true,
        FunctionExpr::ListExpr(function) => matches!(
            function,
            ListFunction::Sum
                | ListFunction::Length
                | ListFunction::DropNulls
                | ListFunction::Get(true)
                | ListFunction::Slice
                | ListFunction::Join(false)
                | ListFunction::Contains { nulls_equal: true }
        ),
        FunctionExpr::TemporalExpr(function) => matches!(
            function,
            TemporalFunction::ConvertTimeZone(_)
                | TemporalFunction::Year
                | TemporalFunction::Month
                | TemporalFunction::Day
                | TemporalFunction::WeekDay
                | TemporalFunction::OrdinalDay
                | TemporalFunction::Quarter
                | TemporalFunction::Date
                | TemporalFunction::Time
                | TemporalFunction::Hour
                | TemporalFunction::Minute
                | TemporalFunction::Second
                | TemporalFunction::Millisecond
                | TemporalFunction::TimeStamp(_)
                | TemporalFunction::ToString(_)
        ),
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
            StringFunction::Split(false)
                | StringFunction::Lowercase
                | StringFunction::Uppercase
                | StringFunction::Reverse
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

// Use the original predicate or coalesce input to determine which rows
// reach the next branch. Copying previously guarded predicates here would
// grow a chain of fallible conditions exponentially. Only this auxiliary
// probe tolerates conversion errors. The selected value and predicate stay strict.
fn conversion_probe(expr: &GDSExpr) -> GDSExpr {
    expr.clone().map_expr(|node| match node {
        GDSExpr::Cast {
            expr,
            dtype,
            options,
        } if options.is_strict() => Arc::unwrap_or_clone(expr).cast(dtype),
        other => row_functions::conversion_probe(other),
    })
}

// Polars evaluates both arms of a ternary and all coalesce inputs. Mask
// values *before* a strict cast so only a selected row can fail conversion.
// Keep the original choice nodes visible to the CASE provenance probes.
fn guard_conversions(expr: GDSExpr, active: Option<&GDSExpr>) -> GDSExpr {
    use crate::collections::dataframe::{
        lit,
        pl::{Operator, TreeWalker, NULL},
        when,
    };

    let fallible = |expr: &GDSExpr| {
        expr.into_iter().any(|node| {
            matches!(node, GDSExpr::Cast { options, .. } if options.is_strict())
                || row_functions::needs_conversion_guard(node)
                || matches!(
                    node,
                    GDSExpr::Function {
                        function: FunctionExpr::StringExpr(StringFunction::JsonDecode(_)),
                        ..
                    }
                )
        })
    };
    if !fallible(&expr) {
        return expr;
    }
    let restrict = |test: GDSExpr| match active {
        Some(outer) => outer.clone().and(test),
        None => test,
    };
    let mask = |value: GDSExpr| match active {
        Some(rows) => when(rows.clone()).then(value).otherwise(lit(NULL)),
        None => value,
    };
    // Polars evaluates a list body in a batch. Probe fallible predicates
    // to locate the deciding element, then evaluate strictly through that
    // position. An earlier error is always inside the retained prefix.
    if row_functions::FLOW_MATCH_COUNT.matches(&expr) {
        let GDSExpr::AnonymousFunction { input, .. } = expr else {
            unreachable!()
        };
        let [flags, limit] = input.try_into().expect("match count has two inputs");
        let mut flags = guard_conversions(flags, active);
        if let GDSExpr::Eval {
            expr: source,
            evaluation,
            variant: EvalVariant::List,
        } = &mut flags
        {
            if fallible(evaluation) {
                let probe = source
                    .as_ref()
                    .clone()
                    .list()
                    .eval(conversion_probe(evaluation));
                let length = row_functions::FLOW_MATCH_PREFIX.call(vec![probe, limit.clone()]);
                *source = Arc::new(source.as_ref().clone().list().slice(lit(0i64), length));
            }
        }
        return row_functions::FLOW_MATCH_COUNT.call(vec![flags, limit]);
    }
    // FlowQuery evaluates round(x, p) in order. A missing x skips even
    // conversions nested inside p. pow, in contrast, evaluates both inputs.
    if row_functions::ROUND_TO.matches(&expr) {
        let GDSExpr::AnonymousFunction { input, .. } = expr else {
            unreachable!()
        };
        let [value, precision] = input.try_into().expect("round has two inputs");
        let present = restrict(conversion_probe(&value).is_not_null());
        return row_functions::ROUND_TO.call(vec![
            mask(guard_conversions(value, active)),
            guard_conversions(precision, Some(&present)),
        ]);
    }
    // IN evaluates the list first. A missing list skips the lookup value,
    // but an empty list still evaluates it. A null policy marks unused rows.
    if row_functions::FLOW_IN.matches(&expr) {
        let GDSExpr::AnonymousFunction { input, .. } = expr else {
            unreachable!()
        };
        let [items, value, strict] = input.try_into().expect("IN has three inputs");
        let value = if fallible(&value) {
            let list = row_functions::LIST_INPUT_PROBE.call(vec![conversion_probe(&items)]);
            guard_conversions(value, Some(&restrict(list.is_not_null())))
        } else {
            value
        };
        return row_functions::FLOW_IN.call(vec![
            mask(guard_conversions(items, active)),
            value,
            mask(strict),
        ]);
    }
    // A sum rejects a missing list. Masking an unused arm with null
    // would make it indistinguishable from a selected, missing input.
    if let Some(rows) = active {
        if row_functions::SUM_INPUT.matches(&expr) {
            let GDSExpr::AnonymousFunction { input, .. } = expr else {
                unreachable!()
            };
            let [items] = input.try_into().expect("sum has one input");
            return row_functions::SUM_SELECTED
                .call(vec![guard_conversions(items, active), rows.clone()]);
        }
    }
    if row_functions::needs_conversion_guard(&expr) {
        return expr
            .map_children(
                &mut |child, _| Ok(mask(guard_conversions(child, active))),
                &mut (),
            )
            .expect("infallible guarded input rewrite");
    }
    match expr {
        // A null left side is inconclusive for Kleene AND and OR.
        // FlowQuery truthiness has already converted it to false. Keep
        // ordinary Polars bitwise And/Or outside this logical rewrite.
        GDSExpr::BinaryExpr {
            left,
            op: op @ (Operator::LogicalAnd | Operator::LogicalOr),
            right,
        } if fallible(&right) => {
            let lhs =
                conversion_probe(&left).cast(crate::collections::dataframe::pl::DataType::Boolean);
            let needed = match op {
                Operator::LogicalAnd => lhs,
                _ => lhs.not(),
            };
            let selected = restrict(needed.fill_null(lit(true)));
            GDSExpr::BinaryExpr {
                left: Arc::new(guard_conversions(Arc::unwrap_or_clone(left), active)),
                op,
                right: Arc::new(guard_conversions(
                    Arc::unwrap_or_clone(right),
                    Some(&selected),
                )),
            }
        }
        // FlowQuery lookup.ts stops before evaluating the index only for
        // a missing list. An empty list still evaluates its index.
        GDSExpr::Function {
            function: FunctionExpr::ListExpr(ListFunction::Get(true)),
            input,
        } if input.len() == 2 && row_functions::FLOW_INDEX.matches(&input[1]) => {
            let [items, index] = input.try_into().expect("lookup has two inputs");
            let present = restrict(conversion_probe(&items).is_not_null());
            guard_conversions(items, active)
                .list()
                .get(guard_conversions(index, Some(&present)), true)
        }
        GDSExpr::Ternary {
            predicate,
            truthy,
            falsy,
        } => {
            let probe = conversion_probe(&predicate);
            let yes = restrict(probe.clone());
            // A null condition follows ELSE, while the trace retains null.
            let no = restrict(probe.fill_null(lit(false)).not());
            GDSExpr::Ternary {
                predicate: Arc::new(guard_conversions(Arc::unwrap_or_clone(predicate), active)),
                truthy: Arc::new(guard_conversions(Arc::unwrap_or_clone(truthy), Some(&yes))),
                falsy: Arc::new(guard_conversions(Arc::unwrap_or_clone(falsy), Some(&no))),
            }
        }
        GDSExpr::Function {
            function: FunctionExpr::Coalesce,
            input,
        } => {
            let mut remaining = active.cloned();
            let mut guarded = Vec::with_capacity(input.len());
            for value in input {
                let missing = conversion_probe(&value).is_null();
                guarded.push(guard_conversions(value, remaining.as_ref()));
                remaining = Some(match remaining {
                    Some(prior) => prior.and(missing),
                    None => missing,
                });
            }
            GDSExpr::Function {
                function: FunctionExpr::Coalesce,
                input: guarded,
            }
        }
        GDSExpr::Function {
            function: function @ FunctionExpr::StringExpr(StringFunction::JsonDecode(_)),
            input,
        } => GDSExpr::Function {
            function,
            input: input
                .into_iter()
                .map(|text| mask(guard_conversions(text, active)))
                .collect(),
        },
        GDSExpr::Cast {
            expr,
            dtype,
            options,
        } if options.is_strict() => {
            let input = guard_conversions(Arc::unwrap_or_clone(expr), active);
            mask(input).strict_cast(dtype)
        }
        GDSExpr::Eval {
            expr,
            evaluation,
            variant,
        } => {
            // A null list can still have physical elements that list.eval
            // visits. Give inactive rows a zero-length slice instead. The
            // element scope can then apply its own independent conditions.
            let source = guard_conversions(Arc::unwrap_or_clone(expr), active);
            let source = match active {
                Some(rows) => source.list().slice(
                    lit(0i64),
                    when(rows.clone()).then(lit(i64::MAX)).otherwise(lit(0i64)),
                ),
                None => source,
            };
            GDSExpr::Eval {
                expr: Arc::new(source),
                evaluation: Arc::new(guard_conversions(Arc::unwrap_or_clone(evaluation), None)),
                variant,
            }
        }
        other => other
            .map_children(
                &mut |child, _| Ok(guard_conversions(child, active)),
                &mut (),
            )
            .expect("infallible conditional conversion rewrite"),
    }
}

#[cfg(test)]
mod tests;
