//! The IR moment of the Polars Essence.
//!
//! A [`GDSPlan`] is the plan as authored: a tree of operations with no schema
//! attached to its nodes. Polars resolves it into an IR, an arena of nodes in
//! which every node carries its resolved output schema, and the optimizer then
//! rewrites that IR. [`GDSIrPlan`] exposes both IR moments, `resolved()` and
//! `optimized()`, so a Feature's domain and range can be checked against Polars'
//! own schema for the node where the Feature applies.

use std::collections::BTreeSet;

use polars::prelude::{LazyFrame, PolarsResult, SchemaRef};
use polars_plan::plans::{IRPlan, IR};
use polars_plan::utils::aexpr_to_leaf_names;

use crate::collections::dataframe::GDSPlan;

impl GDSPlan {
    /// The plan with every node's schema resolved, before any optimization.
    pub fn resolved(&self) -> PolarsResult<GDSIrPlan> {
        GDSIrPlan::resolve(LazyFrame::from(self.dsl().clone()))
    }

    /// Optimize this standalone logical plan with Polars defaults.
    /// Use `GDSLazyFrame::prepare` to inspect a configured computation.
    pub fn optimized(&self) -> PolarsResult<GDSIrPlan> {
        GDSIrPlan::optimize(LazyFrame::from(self.dsl().clone()))
    }
}

/// A Polars IR plan: an arena of schema-carrying nodes.
pub struct GDSIrPlan {
    plan: IRPlan,
}

impl GDSIrPlan {
    pub(super) fn resolve(lazy: LazyFrame) -> PolarsResult<Self> {
        Ok(Self {
            plan: super::lazy::with_plan_stack(|| lazy.to_alp())?,
        })
    }

    pub(super) fn optimize(lazy: LazyFrame) -> PolarsResult<Self> {
        Ok(Self {
            plan: super::lazy::with_plan_stack(|| lazy.to_alp_optimized())?,
        })
    }

    pub fn ir(&self) -> &IRPlan {
        &self.plan
    }

    /// Every node, depth-first from the output toward its sources.
    pub fn nodes(&self) -> Vec<GDSIrNode<'_>> {
        let mut nodes = Vec::new();
        let mut stack = vec![self.plan.lp_top];
        while let Some(node) = stack.pop() {
            let ir = self.plan.lp_arena.get(node);
            nodes.push(GDSIrNode {
                plan: &self.plan,
                ir,
            });
            stack.extend(ir.inputs());
        }
        nodes
    }

    pub fn kinds(&self) -> Vec<&'static str> {
        self.nodes().iter().map(GDSIrNode::kind).collect()
    }

    /// The schema of the plan's output.
    pub fn schema(&self) -> SchemaRef {
        self.plan.root().schema(&self.plan.lp_arena).into_owned()
    }

    /// Polars' rendering of this IR.
    pub fn explain(&self) -> String {
        self.plan.describe()
    }

    /// Names of the columns the plan's expressions read.
    pub fn column_references(&self) -> BTreeSet<String> {
        self.nodes()
            .iter()
            .flat_map(GDSIrNode::column_references)
            .collect()
    }
}

/// One node of a [`GDSIrPlan`].
#[derive(Clone, Copy)]
pub struct GDSIrNode<'a> {
    plan: &'a IRPlan,
    ir: &'a IR,
}

impl GDSIrNode<'_> {
    pub fn kind(&self) -> &'static str {
        self.ir.name()
    }

    /// The schema Polars resolved for this node's output.
    pub fn schema(&self) -> SchemaRef {
        self.ir.schema(&self.plan.lp_arena).into_owned()
    }

    /// Each expression this node itself carries: its output name and the
    /// columns it reads.
    fn exprs(&self) -> Vec<(String, BTreeSet<String>)> {
        let mut exprs = Vec::new();
        self.ir.copy_exprs(&mut exprs);
        exprs
            .iter()
            .map(|expr| {
                let reads = aexpr_to_leaf_names(expr.node(), &self.plan.expr_arena)
                    .into_iter()
                    .map(|name| name.to_string())
                    .collect();
                (expr.output_name().to_string(), reads)
            })
            .collect()
    }

    /// Output names of the expressions this node itself carries.
    pub fn output_names(&self) -> Vec<String> {
        self.exprs().into_iter().map(|(name, _)| name).collect()
    }

    /// Columns this node's own expressions read.
    pub fn column_references(&self) -> BTreeSet<String> {
        self.exprs()
            .into_iter()
            .flat_map(|(_, reads)| reads)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::{col, lit, GDSLazyFrame};
    use crate::tbl_def;
    use polars::prelude::DataType;

    fn authored() -> GDSPlan {
        let table = tbl_def!((id: i64 => [1, 2, 3, 4])).expect("table");
        let lf = table
            .lazy()
            .into_lazyframe()
            .with_columns([(col("id") * lit(2_i64)).alias("double")])
            .filter(col("id").gt(lit(1_i64)))
            .select([col("id")]);
        GDSLazyFrame::new(lf).plan()
    }

    fn columns(schema: &SchemaRef) -> Vec<(String, DataType)> {
        schema
            .iter()
            .map(|(name, dtype)| (name.to_string(), dtype.clone()))
            .collect()
    }

    #[test]
    fn resolved_ir_carries_a_schema_at_every_node_before_anything_runs() {
        let ir = authored().resolved().expect("resolved");

        assert_eq!(ir.kinds(), ["projection", "filter", "hstack", "df"]);
        let widths: Vec<usize> = ir.nodes().iter().map(|node| node.schema().len()).collect();
        assert_eq!(widths, [1, 2, 2, 1]);
        // `double` exists, typed, at the node that creates it.
        let hstack = &ir.nodes()[2];
        assert_eq!(hstack.schema().get("double"), Some(&DataType::Int64));
    }

    #[test]
    fn optimized_ir_eliminates_the_unused_column_and_keeps_the_output_schema() {
        let resolved = authored().resolved().expect("resolved");
        let optimized = authored().optimized().expect("optimized");

        assert_eq!(optimized.kinds(), ["filter", "df"]);
        for node in optimized.nodes() {
            assert!(node.schema().get("double").is_none(), "{}", node.kind());
        }
        // The optimizer rewrites the plan but not what it produces.
        assert_eq!(columns(&optimized.schema()), columns(&resolved.schema()));
        assert_eq!(
            columns(&optimized.schema()),
            [("id".to_string(), DataType::Int64)]
        );
    }

    #[test]
    fn ir_nodes_report_the_expressions_they_carry_and_the_columns_those_read() {
        let ir = authored().resolved().expect("resolved");
        let nodes = ir.nodes();

        assert_eq!(nodes[2].kind(), "hstack");
        assert_eq!(nodes[2].output_names(), ["double"]);
        assert_eq!(
            nodes[2].column_references(),
            BTreeSet::from(["id".to_string()])
        );
        assert_eq!(ir.column_references(), BTreeSet::from(["id".to_string()]));
    }

    #[test]
    fn a_missing_column_fails_at_schema_resolution_not_at_collect() {
        let table = tbl_def!((id: i64 => [1, 2])).expect("table");
        let lf = table.lazy().into_lazyframe().select([col("nope")]);
        let plan = GDSLazyFrame::new(lf).plan();

        let error = plan.resolved().err().expect("unresolvable plan");

        assert!(error.to_string().contains("nope"), "{error}");
    }
}
