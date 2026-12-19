//! Compare a Series, keep or remove matching rows, then summarize the Frame.
//! Run with `cargo run -p gds --example dataframe_selection`.
//! Add `-- --record` to refresh the dashboard's worked examples.
use gds::dataframe::prelude::*;
use serde_json::{json, Value};

fn summary(
    batches: &DataFrame,
    mask: &GDSSeries,
    predicate: GDSExpr,
    remove: bool,
) -> PolarsResult<Value> {
    let selected = if remove {
        batches.remove(mask)?
    } else {
        batches.filter(mask)?
    };
    let plan = if remove {
        batches.lazy().remove(predicate)
    } else {
        batches.lazy().filter(predicate)
    };
    let totals = plan
        .select_exprs(vec![
            len().alias("rows"),
            col("rolls").count().alias("known"),
            col("rolls").sum().alias("total"),
            col("rolls").mean().alias("average"),
        ])
        .collect_frame()?;

    // A column of the selected Frame and a deferred expression must agree.
    let rolls = selected.column("rolls")?;
    let value = |name| -> PolarsResult<_> { Ok(totals.column(name)?.first(false)) };
    assert_eq!(value("rows")?.extract::<usize>(), Some(selected.height()));
    assert_eq!(value("known")?.extract::<usize>(), Some(rolls.count()));
    assert_eq!(value("total")?, rolls.sum()?);
    assert_eq!(value("average")?, rolls.mean()?);
    let labels = selected.column("batch")?;
    let included: Vec<_> = labels.series().str()?.no_null_iter().collect();
    Ok(json!({
        "included": included, "rows": selected.height(), "known": rolls.count(),
        "total": rolls.sum()?.extract::<i64>(), "average": rolls.mean()?.extract::<f64>(),
    }))
}

fn record() -> PolarsResult<Value> {
    let names = [
        "Mon plain",
        "Mon seeded",
        "Tue plain",
        "Tue seeded",
        "Wed plain",
        "Wed seeded",
    ];
    let counts = [Some(14), Some(9), Some(23), Some(17), Some(30), None];
    let batches = TableBuilder::new()
        .with_str_column("batch", &names)
        .with_i64_opt_column("rolls", &counts)
        .build()?;
    let rolls = batches.column("rolls")?;
    let mut cases = Vec::new();
    for threshold in [14_i64, 30] {
        macro_rules! compare {
            ($method:ident) => {{
                let mask = rolls.$method(threshold)?;
                let predicate = col("rolls").$method(lit(threshold));
                let values: Vec<_> = mask.series().bool()?.iter().collect();
                cases.push(json!({
                    "method": stringify!($method), "threshold": threshold, "mask": values,
                    "filter": summary(&batches, &mask, predicate.clone(), false)?,
                    "remove": summary(&batches, &mask, predicate, true)?,
                }));
            }};
        }
        compare!(gt_eq);
        compare!(gt);
        compare!(eq);
        compare!(neq);
        compare!(lt);
        compare!(lt_eq);
    }
    Ok(json!({
        "engine": gds::dataframe::utils::version::get_polars_version(),
        "batches": names, "rolls": counts, "cases": cases,
    }))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data = record()?;
    if std::env::args().nth(1).as_deref() == Some("--record") {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures/collections/dataframe/dataframe_selection.json");
        std::fs::write(&path, format!("{}\n", serde_json::to_string_pretty(&data)?))?;
        println!("Recorded {}", path.display());
    } else {
        println!("Which batches had at least 14 rolls?");
        println!("{}", serde_json::to_string_pretty(&data["cases"][0])?);
    }
    Ok(())
}

#[test]
fn dashboard_matches_the_rust_client() {
    let expected: Value = serde_json::from_str(include_str!(
        "../fixtures/collections/dataframe/dataframe_selection.json"
    ))
    .unwrap();
    assert_eq!(record().unwrap(), expected);
}
