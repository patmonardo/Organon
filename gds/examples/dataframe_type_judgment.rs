//! Doctrine 042. Can the schema tell us which roll costs more?
use gds::collections::catalog::CollectionsSchema;
use gds::dataframe::prelude::*;
use serde_json::{json, Value};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn price(orders: &DataFrame, rates: [i64; 2]) -> Result<DataFrame> {
    let prices = GDSSeries::from("prices", &rates[..]).reshape(&[1, 2])?;
    let counts = arr_ns(col("counts"));
    let mut query = orders.lazy().select_exprs(vec![
        col("counts"),
        counts.clone().to_list().alias("items"),
        counts
            .clone()
            .to_struct_named(&["plain", "seeded"])
            .alias("receipt"),
        counts.dot(&prices).alias("total"),
    ]);

    // Inspect the output before collecting a single order.
    let expected = Schema::from_lazy(&mut query)?;
    let field = dtype_of(col("receipt")).structure().field_dtype("seeded");
    assert_eq!(expected.resolve(&field)?, DataType::Int64);
    let prepared = query.prepare()?;
    assert_eq!(expected, Schema::from_ir(prepared.resolved()));
    assert_eq!(expected, Schema::from_ir(prepared.optimized()));
    let replay = GDSPlan::from_bytes(&prepared.plan().to_bytes()?)?.collect_frame()?;
    let result = prepared.collect_frame()?;
    assert_eq!(expected, Schema::from_frame(&result));
    assert!(result.equals(&replay));
    Ok(result)
}

fn study(p: u32, s: u32) -> Result<Value> {
    let orders = tbl_def!((plain: i64 => [i64::from(p), 1]), (seeded: i64 => [i64::from(s), 1]))?;
    let plain = orders.column("plain")?;
    let seeded = orders.column("seeded")?;
    // State the rule independently of the position of either variety.
    let named = plain.mul(2_i64)?.add(seeded.mul(3_i64)?)?;
    let pairs = orders.select(&[concat_arr(&[col("plain"), col("seeded")])?.alias("counts")])?;
    let normal = price(&pairs, [2, 3])?;
    let reversed = price(&pairs, [3, 2])?;
    let schema = Schema::from_frame(&normal);
    assert_eq!(schema, Schema::from_frame(&reversed));
    let empty = schema.to_frame();
    assert_eq!(empty.shape(), (0, 4));
    assert_eq!(schema, Schema::from_lazy(&mut schema.to_lazyframe())?);

    let receipt = normal.column("receipt")?.struct_();
    assert!(orders.equals(&receipt.unnest()?));
    let agreed = normal.column("total")?;
    let swapped = reversed.column("total")?;
    assert!(named.equals(&agreed));
    assert_eq!(named.first(false) == swapped.first(false), p == s);
    assert_eq!(named.last(false), swapped.last(false));

    let rows = (0..normal.height())
        .map(|i| -> PolarsResult<_> {
            Ok(json!({
                "plain": plain.get_index(i)?.try_extract::<i64>()?,
                "seeded": seeded.get_index(i)?.try_extract::<i64>()?,
                "named": named.get_index(i)?.try_extract::<i64>()?,
                "prices_2_3": agreed.get_index(i)?.try_extract::<i64>()?,
                "prices_3_2": swapped.get_index(i)?.try_extract::<i64>()?,
            }))
        })
        .collect::<PolarsResult<Vec<_>>>()?;

    let fields = CollectionsSchema::project_types(&schema)
        .into_iter()
        .map(|p| {
            json!({
                "name": p.name, "source": p.source.to_string(), "catalog": p.value_type.name(),
                "reconstructed": p.reconstructed.as_ref().map(ToString::to_string),
                "preserved": p.preserves_dtype()
            })
        })
        .collect::<Vec<_>>();
    let receipt_fields = Schema::from_frame(&receipt.unnest()?)
        .fields()
        .map(|(name, dtype)| json!([name, dtype.to_string()]))
        .collect::<Vec<_>>();
    Ok(json!({"fields": fields, "receipt_fields": receipt_fields, "orders": rows}))
}

fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let data = match args.as_slice() {
        [] => study(2, 1)?,
        [flag] if flag == "--record" => study(2, 1)?,
        [plain, seeded] => study(plain.parse()?, seeded.parse()?)?,
        _ => return Err("expected two nonnegative counts or --record".into()),
    };
    let output = serde_json::to_string_pretty(&data)?;
    println!("{output}");
    if args == ["--record"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures/collections/dataframe/dataframe_type_judgment.json");
        std::fs::write(path, format!("{output}\n"))?;
    }
    Ok(())
}

#[test]
fn the_recording_follows_the_executed_plans() -> Result<()> {
    let expected: Value = serde_json::from_str(include_str!(
        "../fixtures/collections/dataframe/dataframe_type_judgment.json"
    ))?;
    assert_eq!(study(2, 1)?, expected);
    Ok(())
}

#[test]
fn equal_counts_conceal_the_swap() -> Result<()> {
    let same = study(4, 4)?;
    let other = study(1, 3)?;
    assert_eq!(same["orders"][0]["prices_3_2"], 20);
    assert_eq!(other["orders"][0]["prices_2_3"], 11);
    assert_eq!(other["orders"][0]["prices_3_2"], 9);
    assert_eq!(same["fields"], other["fields"]);
    Ok(())
}

#[test]
fn reversing_both_lists_recovers_totals_but_mislabels_the_receipt() -> Result<()> {
    let orders = tbl_def!((plain: i64 => [2, 1]), (seeded: i64 => [1, 1]))?;
    let wrong = orders.select(&[concat_arr(&[col("seeded"), col("plain")])?.alias("counts")])?;
    let result = price(&wrong, [3, 2])?;
    assert!(result
        .column("total")?
        .equals(&GDSSeries::from("expected", &[7_i64, 5][..])));
    assert!(!orders.equals(&result.column("receipt")?.struct_().unnest()?));
    Ok(())
}
