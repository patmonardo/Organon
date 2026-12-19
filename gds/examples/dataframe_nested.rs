//! Follow an order from a List of rolls to a fixed Array of counts and a Struct receipt.
//! Run with cargo run -p gds --example dataframe_nested [-- --record].
use gds::dataframe::prelude::*;
use serde_json::{json, Value};

fn orders() -> Result<Value, Box<dyn std::error::Error>> {
    let items = GDSSeries::from_list_str(
        "items",
        &[
            &["plain", "seeded", "plain"],
            &["seeded"],
            &["plain", "plain"],
            &[],
        ],
    );
    // The two positions always mean plain, then seeded.
    let prices = GDSSeries::from("prices", &[2_u32, 3][..]).reshape(&[1, 2])?;
    let plain = items.list().count_matches("plain")?;
    let seeded = items.list().count_matches("seeded")?;
    let frame = items.to_frame()?;
    let counts = frame
        .select(&[concat_arr(&[lit(plain), lit(seeded)])?.alias("counts")])?
        .column("counts")?;
    let total = counts.arr().dot(&prices)?.alias("total");
    let receipt = counts
        .arr()
        .to_struct_named(&["plain", "seeded"])?
        .struct_()
        .with_fields(vec![lit(&total).alias("total")])?
        .alias("receipt");
    let table = receipt.struct_().unnest()?;

    // Write the same calculation as expressions, then replay the saved Plan.
    let quantities = concat_arr(&[
        list_ns(col("items")).count_matches("plain"),
        list_ns(col("items")).count_matches("seeded"),
    ])?;
    let values = arr_ns(col("counts"));
    let named = values.clone().to_struct_named(&["plain", "seeded"]);
    let bill = struct_ns(named).with_fields(vec![values.dot(&prices).alias("total")]);
    let plan = frame
        .lazy()
        .with_columns_exprs(vec![quantities.alias("counts")])
        .with_columns_exprs(vec![bill.alias("receipt")])
        .prepare()?;
    let replay = GDSPlan::from_bytes(&plan.plan().to_bytes()?)?.collect_frame()?;
    assert!(replay.equals(&plan.collect_frame()?));
    assert!(counts.equals_with_options(&replay.column("counts")?, true, true, true));
    assert!(receipt.equals_with_options(&replay.column("receipt")?, true, true, true));
    assert!(table.equals(&replay.select(&[struct_ns(col("receipt")).unnest()])?));

    let mut rows = Vec::new();
    let pairs = counts.arr().to_list()?;
    for i in 0..items.len() {
        let order = items.get_list(i).unwrap();
        let labels = (0..order.len())
            .map(|j| {
                order
                    .get_index(j)
                    .map(|v| v.extract_str().unwrap().to_owned())
            })
            .collect::<PolarsResult<Vec<_>>>()?;
        let pair = pairs.get_list(i).unwrap();
        rows.push(json!({
            "items": labels,
            "counts": [pair.get_index(0)?.try_extract::<u32>()?, pair.get_index(1)?.try_extract::<u32>()?],
            "receipt": {
                "plain": table.column("plain")?.get_index(i)?.try_extract::<u32>()?,
                "seeded": table.column("seeded")?.get_index(i)?.try_extract::<u32>()?,
                "total": table.column("total")?.get_index(i)?.try_extract::<u32>()?,
            },
        }));
    }
    let rates = prices.arr().to_list()?.get_list(0).unwrap();
    Ok(json!({
        "engine": gds::dataframe::utils::version::get_polars_version(),
        "prices": [rates.get_index(0)?.try_extract::<u32>()?, rates.get_index(1)?.try_extract::<u32>()?],
        "rows": rows,
    }))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data = orders()?;
    if std::env::args().nth(1).as_deref() == Some("--record") {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures/collections/dataframe/dataframe_nested.json");
        std::fs::write(&path, format!("{}\n", serde_json::to_string_pretty(&data)?))?;
        println!("Recorded {}", path.display());
    } else {
        for row in data["rows"].as_array().unwrap() {
            println!("{} → {} → {}", row["items"], row["counts"], row["receipt"]);
        }
    }
    Ok(())
}

#[test]
fn dashboard_matches_the_series_and_replayed_plan() {
    let expected: Value = serde_json::from_str(include_str!(
        "../fixtures/collections/dataframe/dataframe_nested.json"
    ))
    .unwrap();
    assert_eq!(orders().unwrap(), expected);
}
