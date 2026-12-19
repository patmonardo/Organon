//! One judgment, two uses. Run with `cargo run -p gds --example dataframe_root`.

use gds::dataframe::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let frame: GDSDataFrame = tbl_def!(
        (word: ["birds", "sing", "fly", "rest"]),
        (occurrences: i64 => [4, 2, 1, 1]),
    )?;
    let counts: Series = frame.get_column("occurrences")?;
    println!(
        "Frame · {:?} · {} {:?}",
        frame.shape(),
        counts.name(),
        counts.dtype()
    );

    // Mark every row, then use the same expression to select rows.
    let repeated: GDSExpr = expr!(occurrences > 1_i64);
    let marked = frame.with_columns(&[repeated.clone().alias("repeated")])?;
    let lazy: GDSLazyFrame = frame
        .lazy()
        .filter(repeated)
        .select_exprs(vec![col("word")]);
    let prepared = lazy.prepare()?;
    let plan: &GDSPlan = prepared.plan();
    println!("LazyFrame · reads {:?}", plan.column_references());
    println!("Plan · authored {:?}", plan.kinds());
    println!("Resolved {:?}", prepared.resolved().kinds());
    println!("Optimized {:?}", prepared.optimized().kinds());
    println!("Output schema {:?}", prepared.optimized().schema());

    let result: DataFrame = prepared.collect_frame()?;
    let via_mark = marked.filter(col("repeated"))?.select_columns(&["word"])?;
    assert_eq!(result.fingerprint(), via_mark.fingerprint());
    println!(
        "Repeated words {:?}",
        result
            .get_column("word")?
            .str()?
            .iter()
            .flatten()
            .collect::<Vec<_>>()
    );
    Ok(())
}
