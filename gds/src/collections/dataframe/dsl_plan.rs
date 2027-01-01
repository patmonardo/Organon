//! The Plan of the Polars Essence.
//!
//! A DataFrame in the Organon reading is the triple `<DataFrame, LazyFrame, Plan>`:
//! the eager data, the deferred compute, and the logical plan that compute is
//! made of. Polars keeps that plan inside every `LazyFrame` as a [`DslPlan`]; this
//! module gives it a first-class home so it can be listed, inspected, compared
//! with what an Organon Plan lowered, and persisted without running the query.

use std::collections::BTreeSet;
use std::io::Cursor;

use polars::prelude::{LazyFrame, PolarsResult};
use polars_plan::dsl::{DslPlan, PlanSerializationContext};

use crate::collections::dataframe::{GDSDataFrame, GDSExpr, GDSLazyFrame};

/// The logical plan inside a `LazyFrame`, as an owned, inspectable value.
#[derive(Clone, Debug)]
pub struct GDSPlan {
    plan: DslPlan,
}

impl GDSPlan {
    pub fn new(plan: DslPlan) -> Self {
        Self { plan }
    }

    pub fn dsl(&self) -> &DslPlan {
        &self.plan
    }

    pub fn into_dsl(self) -> DslPlan {
        self.plan
    }

    /// Re-enter the compute moment: the `LazyFrame` this plan describes.
    pub fn lazy(&self) -> GDSLazyFrame {
        GDSLazyFrame::new(LazyFrame::from(self.plan.clone()))
    }

    /// Replay the logical plan with Polars defaults. To retain custom settings,
    /// collect the original LazyFrame or its prepared plan.
    pub fn collect_frame(&self) -> PolarsResult<GDSDataFrame> {
        self.lazy().collect_frame()
    }

    /// Every operation in the plan, depth-first from the output toward its
    /// sources. Polars' internal `IR` cache wrappers are transparent: the
    /// operations they wrap are listed, the wrapper is not.
    pub fn nodes(&self) -> Vec<GDSPlanNode<'_>> {
        (&self.plan)
            .into_iter()
            .filter(|plan| !matches!(plan, DslPlan::IR { .. }))
            .map(|plan| GDSPlanNode { plan })
            .collect()
    }

    /// The operation names in [`GDSPlan::nodes`] order, e.g.
    /// `["Select", "Filter", "HStack", "DataFrameScan"]`.
    pub fn kinds(&self) -> Vec<&'static str> {
        self.nodes().iter().map(GDSPlanNode::kind).collect()
    }

    /// Every expression the plan carries, in node order.
    pub fn exprs(&self) -> Vec<&GDSExpr> {
        self.nodes().iter().flat_map(GDSPlanNode::exprs).collect()
    }

    /// Names of the columns the plan's expressions read.
    pub fn column_references(&self) -> BTreeSet<String> {
        self.exprs()
            .into_iter()
            .flat_map(|expr| expr.clone().meta().root_names())
            .map(|name| name.to_string())
            .collect()
    }

    /// The columns the plan adds (`with_columns`), each with its expression
    /// stripped of the alias: what an additive Feature needs to be recovered from a
    /// persisted plan. Only expressions that carry an output name are listed.
    pub fn added_columns(&self) -> Vec<(String, GDSExpr)> {
        self.nodes()
            .iter()
            .filter(|node| node.kind() == "HStack")
            .flat_map(GDSPlanNode::exprs)
            .filter_map(|expr| {
                let name = expr.clone().meta().output_name().ok()?.to_string();
                Some((name, expr.clone().meta().undo_aliases()))
            })
            .collect()
    }

    /// Recover a single row-wise addition over a table, without its source.
    /// Searching all added columns would silently discard filters, joins or
    /// earlier computations on which the property depends.
    pub(crate) fn row_addition(&self) -> PolarsResult<(String, GDSExpr)> {
        use polars::prelude::PolarsError;
        use polars_plan::plans::is_elementwise_rec;

        let invalid = |reason: &str| PolarsError::InvalidOperation(reason.to_owned().into());
        let DslPlan::HStack { input, exprs, .. } = self.dsl() else {
            return Err(invalid("expected a single property addition"));
        };
        let DslPlan::DataFrameScan { schema, .. } = input.as_ref() else {
            return Err(invalid(
                "the property must be defined directly on its input table",
            ));
        };
        let [GDSExpr::Alias(expr, name)] = exprs.as_slice() else {
            return Err(invalid("expected one explicitly named property"));
        };
        if name.is_empty() || schema.contains(name.as_str()) {
            return Err(invalid("the property must have a new, nonempty name"));
        }
        let resolved = self.resolved()?;
        let plan = resolved.ir();
        let mut outputs = Vec::new();
        plan.lp_arena.get(plan.lp_top).copy_exprs(&mut outputs);
        let [output] = outputs.as_slice() else {
            return Err(invalid("the property must resolve to one column"));
        };
        if !is_elementwise_rec(output.node(), &plan.expr_arena) {
            return Err(invalid(
                "the property must be computed independently for each row",
            ));
        }
        Ok((name.to_string(), expr.as_ref().clone()))
    }

    /// Polars' own rendering of the plan, as authored or after optimization.
    pub fn explain(&self, optimized: bool) -> PolarsResult<String> {
        self.lazy().explain(optimized)
    }

    /// The plan, not its result: versioned Polars bytes that do not run the query.
    pub fn to_bytes(&self) -> PolarsResult<Vec<u8>> {
        let mut bytes = Vec::new();
        self.plan
            .serialize_versioned(&mut bytes, PlanSerializationContext::default())?;
        Ok(bytes)
    }

    pub fn from_bytes(bytes: &[u8]) -> PolarsResult<Self> {
        let mut plan = DslPlan::deserialize_versioned(Cursor::new(bytes))?;
        restore_functions(&mut plan)?;
        Ok(Self::new(plan))
    }
}

/// Restore named Rust expressions in the plan nodes emitted by BaseFrame.
/// Keep normal expressions and scan data in place.
fn restore_functions(root: &mut DslPlan) -> PolarsResult<()> {
    use std::sync::Arc;
    use DslPlan::*;
    fn restore(expr: &mut GDSExpr) -> PolarsResult<()> {
        if expr
            .into_iter()
            .any(|e| matches!(e, GDSExpr::AnonymousFunction { .. }))
        {
            *expr = super::row_functions::restore(expr.clone())?;
        }
        Ok(())
    }
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        let child = match node {
            Filter { predicate, input } => {
                restore(predicate)?;
                input
            }
            Select { expr, input, .. }
            | HStack {
                exprs: expr, input, ..
            }
            | Sort {
                by_column: expr,
                input,
                ..
            } => {
                expr.iter_mut().try_for_each(restore)?;
                input
            }
            GroupBy {
                keys,
                predicates,
                aggs,
                input,
                ..
            } => {
                keys.iter_mut()
                    .chain(predicates)
                    .chain(aggs)
                    .try_for_each(restore)?;
                input
            }
            Join {
                input_left,
                input_right,
                left_on,
                right_on,
                predicates,
                ..
            } => {
                left_on
                    .iter_mut()
                    .chain(right_on)
                    .chain(predicates)
                    .try_for_each(restore)?;
                pending.push(Arc::make_mut(input_right));
                input_left
            }
            Union { inputs, .. } | HConcat { inputs, .. } | SinkMultiple { inputs } => {
                pending.extend(inputs);
                continue;
            }
            ExtContext { input, contexts } => {
                pending.extend(contexts);
                input
            }
            IR { dsl: input, .. }
            | Distinct { input, .. }
            | Slice { input, .. }
            | Cache { input, .. }
            | MapFunction { input, .. }
            | Sink { input, .. }
            | MatchToSchema { input, .. } => input,
            _ => continue,
        };
        pending.push(Arc::make_mut(child));
    }
    Ok(())
}

impl From<GDSPlan> for GDSLazyFrame {
    fn from(plan: GDSPlan) -> Self {
        plan.lazy()
    }
}

/// One operation of a [`GDSPlan`].
#[derive(Clone, Copy)]
pub struct GDSPlanNode<'a> {
    plan: &'a DslPlan,
}

impl<'a> GDSPlanNode<'a> {
    /// The Polars operation name: `Filter`, `Select`, `HStack` (with_columns),
    /// `GroupBy`, `Join`, `DataFrameScan`, ...
    pub fn kind(&self) -> &'static str {
        <&'static str>::from(self.plan)
    }

    /// The expressions this operation itself carries, not those of its inputs.
    pub fn exprs(&self) -> Vec<&'a GDSExpr> {
        match self.plan {
            DslPlan::Filter { predicate, .. } => vec![predicate],
            DslPlan::Select { expr, .. } => expr.iter().collect(),
            DslPlan::HStack { exprs, .. } => exprs.iter().collect(),
            DslPlan::GroupBy {
                keys,
                predicates,
                aggs,
                ..
            } => keys.iter().chain(predicates).chain(aggs).collect(),
            DslPlan::Join {
                left_on,
                right_on,
                predicates,
                ..
            } => left_on.iter().chain(right_on).chain(predicates).collect(),
            DslPlan::Sort { by_column, .. } => by_column.iter().collect(),
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::{col, lit};
    use crate::tbl_def;

    fn authored() -> GDSLazyFrame {
        let table = tbl_def!((id: i64 => [1, 2, 3, 4])).expect("table");
        let lf = table
            .lazy()
            .into_lazyframe()
            .with_columns([(col("id") * lit(2_i64)).alias("double")])
            .filter(col("id").gt(lit(1_i64)))
            .select([col("id")]);
        GDSLazyFrame::new(lf)
    }

    #[test]
    fn plan_lists_operations_from_output_to_source() {
        let plan = authored().plan();

        assert_eq!(
            plan.kinds(),
            ["Select", "Filter", "HStack", "DataFrameScan"]
        );
    }

    #[test]
    fn plan_exposes_the_expressions_and_columns_it_reads() {
        let plan = authored().plan();

        // select(id), filter(id > 1), with_columns(id * 2 as double)
        assert_eq!(plan.exprs().len(), 3);
        assert_eq!(plan.column_references(), BTreeSet::from(["id".to_string()]));
    }

    #[test]
    fn schema_probing_does_not_change_the_listed_operations() {
        let mut lazy = authored();
        lazy.collect_schema().expect("schema");
        let plan = lazy.plan();

        // Polars wrapped the plan in an `IR` cache node; listing looks through it.
        assert!((&plan.dsl()).into_iter().count() > plan.nodes().len());
        assert_eq!(
            plan.kinds(),
            ["Select", "Filter", "HStack", "DataFrameScan"]
        );
    }

    #[test]
    fn plan_round_trips_through_bytes_without_running() {
        let plan = authored().plan();

        let restored = GDSPlan::from_bytes(&plan.to_bytes().expect("bytes")).expect("restored");

        assert_eq!(restored.kinds(), plan.kinds());
        assert_eq!(
            restored.explain(false).expect("restored explain"),
            plan.explain(false).expect("explain")
        );
        assert_eq!(
            restored.lazy().collect().expect("collected").shape(),
            (3, 1)
        );
    }

    #[test]
    fn added_columns_recovers_each_expression_without_its_alias() {
        let plan = authored().plan();

        let added = plan.added_columns();

        assert_eq!(added.len(), 1);
        assert_eq!(added[0].0, "double");
        // With the alias stripped the expression names itself after the column it reads,
        // so an additive Feature can put its own alias back.
        assert_eq!(
            added[0]
                .1
                .clone()
                .meta()
                .output_name()
                .expect("name")
                .as_str(),
            "id"
        );
    }
}
