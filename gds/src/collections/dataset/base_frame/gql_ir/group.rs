//! Build a scalar Polars expression over explicit reducers in one WITH or RETURN.
//! Reducer inputs read the matched rows. Only their results enter the scalar.
use super::{AggregateItem, AstNode, ExpressionItem, Projection, ProjectionItem, Reducer};
use crate::collections::dataframe::{col, GDSExpr};
use crate::collections::dataset::{
    base_frame::gql_expression::resolve_columns, dsl::functions::graph::gql_var,
};
use std::collections::HashSet;

/// Operand numbers are local to this expression until its output gets a name.
#[derive(Clone, Debug, PartialEq)]
pub struct GroupExpression {
    inputs: Vec<(Reducer, GDSExpr)>,
    value: GDSExpr,
}

const OPERAND: &str = "\0group.";
fn operand(index: usize) -> GDSExpr {
    col(&format!("{OPERAND}{index}"))
}

fn bind(value: GDSExpr, mut resolve: impl FnMut(usize) -> Option<GDSExpr>) -> GDSExpr {
    resolve_columns(value, &mut |node| {
        if let GDSExpr::Column(name) = &node {
            if let Some(index) = name.strip_prefix(OPERAND).and_then(|n| n.parse().ok()) {
                return resolve(index).unwrap_or(node);
            }
        }
        node
    })
}

impl Projection {
    fn unpack(self, inputs: &mut Vec<(Reducer, GDSExpr)>) -> GDSExpr {
        match self {
            Self::Row(value) => value,
            Self::Reduce(reducer, input) => {
                inputs.push((reducer, input));
                operand(inputs.len() - 1)
            }
            Self::Computed(group) => {
                let offset = inputs.len();
                inputs.extend(group.inputs);
                if offset == 0 {
                    group.value
                } else {
                    bind(group.value, |i| i.checked_add(offset).map(operand))
                }
            }
        }
    }

    fn computed(inputs: Vec<(Reducer, GDSExpr)>, value: GDSExpr) -> Self {
        if inputs.is_empty() {
            Self::Row(value)
        } else {
            Self::Computed(GroupExpression { inputs, value })
        }
    }

    /// Transform a reducer result with a supported scalar Polars expression.
    pub fn map(self, apply: impl FnOnce(GDSExpr) -> GDSExpr) -> Self {
        let mut inputs = Vec::new();
        let value = apply(self.unpack(&mut inputs));
        Self::computed(inputs, value)
    }

    /// Combine two projections in the same group, for example with a CASE.
    pub fn zip(
        self,
        other: impl Into<Self>,
        apply: impl FnOnce(GDSExpr, GDSExpr) -> GDSExpr,
    ) -> Self {
        let mut inputs = Vec::new();
        let left = self.unpack(&mut inputs);
        let right = other.into().unpack(&mut inputs);
        Self::computed(inputs, apply(left, right))
    }
}

macro_rules! arithmetic {
    ($trait:ident, $method:ident, $apply:expr) => {
        impl<R: Into<Projection>> std::ops::$trait<R> for Projection {
            type Output = Self;
            fn $method(self, rhs: R) -> Self {
                self.zip(rhs, $apply)
            }
        }
    };
}

arithmetic!(Add, add, |a, b| a + b);
arithmetic!(Sub, sub, |a, b| a - b);
arithmetic!(Mul, mul, |a, b| a * b);
// Preserve fractional results for integer sums and counts.
arithmetic!(Div, div, |a, b| a.true_div(b));
arithmetic!(Rem, rem, |a, b| a % b);

impl GroupExpression {
    fn lower(
        self,
        alias: &str,
        reserved: &mut HashSet<String>,
        aggregates: &mut Vec<AggregateItem>,
    ) -> GDSExpr {
        // Keep independent snapshots even for two reductions of one property.
        let mut names = Vec::with_capacity(self.inputs.len());
        for (index, (reducer, input)) in self.inputs.into_iter().enumerate() {
            let mut name = format!("{alias}#{}:{reducer:?}", index + 1);
            while !reserved.insert(name.clone()) {
                name.push('_');
            }
            aggregates.push(reducer.of(input, &name));
            names.push(name);
        }
        bind(self.value, |i| names.get(i).map(|name| gql_var(name)))
    }
}

impl AstNode {
    pub(super) fn project_columns(
        self,
        columns: impl IntoIterator<Item = impl Into<ProjectionItem>>,
        returning: bool,
    ) -> Self {
        let columns: Vec<_> = columns.into_iter().map(Into::into).collect();
        let computed = columns
            .iter()
            .any(|item| matches!(item.value, Projection::Computed(_)));
        // Polars places keys first. Restore authored order if necessary.
        let reorder = returning
            && columns.windows(2).any(|pair| {
                matches!(
                    (&pair[0].value, &pair[1].value),
                    (Projection::Reduce(..), Projection::Row(_))
                )
            });
        let mut reserved = HashSet::new();
        if computed {
            // A user reference must never resolve to a generated operand.
            let mut names = super::BranchNames::default();
            for column in &columns {
                reserved.insert(column.alias.clone());
                if let Projection::Computed(group) = &column.value {
                    names.expression(&group.value);
                }
            }
            reserved.extend(names.values);
        }
        let mut keys = Vec::new();
        let mut aggregates = Vec::new();
        let mut outputs = Vec::new();
        for ProjectionItem { alias, value } in columns {
            if (computed || reorder) && !matches!(value, Projection::Computed(_)) {
                outputs.push(ExpressionItem::new(gql_var(&alias), &alias));
            }
            match value {
                Projection::Computed(group) => {
                    let result = group.lower(&alias, &mut reserved, &mut aggregates);
                    outputs.push(ExpressionItem::new(result, alias));
                }
                Projection::Row(expr) => {
                    keys.push(ExpressionItem::new(expr, alias));
                }
                Projection::Reduce(reducer, expr) => {
                    aggregates.push(reducer.of(expr, alias));
                }
            }
        }
        if aggregates.is_empty() {
            return if returning {
                self.returning_exprs(keys)
            } else {
                self.with_exprs(keys)
            };
        }
        if returning && !computed && !reorder {
            return self.aggregate(keys, aggregates);
        }
        let grouped = self.with_aggregates(keys, aggregates);
        if !computed {
            return if returning {
                grouped.returning_exprs(outputs)
            } else {
                grouped
            };
        }
        let result = returning.then(|| {
            outputs
                .iter()
                .map(|c| ExpressionItem::new(gql_var(&c.alias), &c.alias))
                .collect::<Vec<_>>()
        });
        let grouped = Self::GroupResults {
            input: Box::new(grouped),
            columns: outputs,
        };
        match result {
            Some(columns) => grouped.returning_exprs(columns),
            None => grouped,
        }
    }
}
