//! Row-wise reductions use the same DSL builders as the Rust Python bindings.
use polars::lazy::dsl::as_struct;
pub use polars::lazy::dsl::{
    all_horizontal, any_horizontal, max_horizontal, mean_horizontal, min_horizontal, sum_horizontal,
};
use polars::prelude::{Expr, PolarsError, PolarsResult};

/// Polars 0.55.2 predates the native cumulative horizontal sum. Each
/// explicit input names its field in the resulting struct.
pub fn cum_sum_horizontal(exprs: &[Expr]) -> PolarsResult<Expr> {
    if exprs.is_empty() {
        return Err(PolarsError::ComputeError(
            "expected at least one expression".into(),
        ));
    }
    let mut cumulated = Vec::with_capacity(exprs.len());
    for (index, expr) in exprs.iter().enumerate() {
        let name = expr.clone().meta().output_name()?;
        cumulated.push(sum_horizontal(&exprs[..=index], true)?.alias(name));
    }
    Ok(as_struct(cumulated).alias("cum_sum"))
}
