//! Lexical references shared by the Rust list builders and graph lowering.
//! Element means the nearest binder. An outer reference counts intervening
//! list bodies, so cloning a complete comprehension preserves its meaning.
use crate::collections::dataframe::{
    col,
    pl::{DataTypeExpr, DataTypeFunction, EvalVariant, TreeWalker},
    GDSExpr,
};
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc,
};

const OUTER: &str = "$outer:";

pub(crate) fn distance(name: &str) -> Option<usize> {
    name.strip_prefix(OUTER)?.parse().ok().filter(|&n| n > 0)
}

pub(crate) fn reference(levels: usize) -> GDSExpr {
    if levels == 0 {
        GDSExpr::Element
    } else {
        col(&format!("{OUTER}{levels}"))
    }
}

// A temporary identity lets a Rust closure capture its parent even when
// a nested closure uses the same parameter name. No id survives construction.
pub(crate) fn body(build: impl FnOnce(GDSExpr) -> GDSExpr) -> (GDSExpr, bool) {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let binding = col(&format!(
        "$element:{}",
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let expr = build(binding.clone());
    let mut used = false;
    let expr = rewrite(expr, 0, &mut |node, depth| {
        if node == binding {
            used = true;
            reference(depth)
        } else {
            node
        }
    });
    (expr, used)
}

// A list source is evaluated in the enclosing scope. Only its evaluation
// body introduces a binder. Polars treats dtype probes as leaves.
pub(crate) fn rewrite(
    expr: GDSExpr,
    depth: usize,
    f: &mut impl FnMut(GDSExpr, usize) -> GDSExpr,
) -> GDSExpr {
    match expr {
        GDSExpr::Eval {
            expr,
            evaluation,
            variant: variant @ (EvalVariant::List | EvalVariant::ListAgg),
        } => GDSExpr::Eval {
            expr: Arc::new(rewrite(Arc::unwrap_or_clone(expr), depth, f)),
            evaluation: Arc::new(rewrite(Arc::unwrap_or_clone(evaluation), depth + 1, f)),
            variant,
        },
        GDSExpr::DataTypeFunction(DataTypeFunction::Eq(DataTypeExpr::OfExpr(inner), dtype)) => {
            DataTypeExpr::OfExpr(Box::new(rewrite(*inner, depth, f))).equals(dtype)
        }
        GDSExpr::Column(_) | GDSExpr::Element => f(expr, depth),
        other => other
            .map_children(&mut |child, _| Ok(rewrite(child, depth, f)), &mut ())
            .expect("infallible list reference substitution"),
    }
}
