//! A bakery counts two kinds of rolls over three days.
//! Run with `cargo run -p gds --example dataframe_arithmetic`.
//! Add `-- --record` to refresh the dashboard after reviewing the results.
use gds::dataframe::prelude::*;
use serde_json::{json, Value};

fn columns(data: &DataFrame) -> PolarsResult<Vec<Value>> {
    data.get_columns()?
        .iter()
        .map(|s| {
            let values: Vec<_> = s.f64()?.iter().collect();
            Ok(json!({"name": s.name().as_str(), "dtype": s.dtype().to_string(), "values": values}))
        })
        .collect()
}

fn record() -> PolarsResult<Value> {
    let rolls = TableBuilder::new()
        .with_f64_column("plain", &[14., 23., 30.])
        .with_f64_opt_column("seeded", &[Some(9.), Some(17.), None])
        .build()?;
    let sizes = TableBuilder::new()
        .with_f64_column("plain", &[4., 2., 5.])
        .with_f64_column("seeded", &[2., 4., 2.])
        .build()?;
    let plain = rolls.column("plain")?;
    let daily = sizes.column("plain")?;
    let fixed = 4_f64;

    // Each result is produced by the same public methods shown in the lesson.
    macro_rules! results {
        ($method:ident, $paired:ident) => {{
            let single = plain.$method(&daily)?;
            json!({
                "series": columns(&DataFrame::from_series(vec![single.into_series()])?)?,
                "scalar": columns(&rolls.$method(fixed)?)?,
                "broadcast": columns(&rolls.$method(&daily)?)?,
                "paired": columns(&rolls.$paired(&sizes)?)?,
            })
        }};
    }
    Ok(json!({
        "engine": gds::dataframe::utils::version::get_polars_version(),
        "rolls": columns(&rolls)?, "sizes": columns(&sizes)?, "fixed": fixed,
        "results": {
            "add": results!(add, add_df),
            "sub": results!(sub, sub_df),
            "mul": results!(mul, mul_df),
            "div": results!(div, div_df),
            "floordiv": results!(floordiv, floordiv_df),
            "rem": results!(rem, rem_df),
        }
    }))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data = record()?;
    let text = serde_json::to_string_pretty(&data)?;
    if std::env::args().nth(1).as_deref() == Some("--record") {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures/collections/dataframe/dataframe_arithmetic.json");
        std::fs::write(&path, format!("{text}\n"))?;
        println!("Recorded {}", path.display());
    } else {
        println!("Full bags per day, with each variety packed separately");
        println!("{}", data["results"]["floordiv"]["paired"]);
        println!("Rolls left over");
        println!("{}", data["results"]["rem"]["paired"]);
    }
    Ok(())
}

#[test]
fn dashboard_matches_the_rust_client() {
    let expected: Value = serde_json::from_str(include_str!(
        "../fixtures/collections/dataframe/dataframe_arithmetic.json"
    ))
    .unwrap();
    assert_eq!(record().unwrap(), expected);
}
