//! Doctrine 043. Can the clock distinguish an event from the origin?
use gds::dataframe::prelude::*;
use serde_json::{json, Value};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const LARGE: i64 = 1 << 53;

fn study(origin: i64) -> Result<Value> {
    let readings = [
        Some(origin.to_string()),
        Some((origin + 1).to_string()),
        Some((origin + 3).to_string()),
        None,
        Some("lost".to_owned()),
    ];
    let raw = GDSSeries::from("raw", &readings[..]).to_frame()?;
    let target = Schema::from_pairs([("raw", DataType::Int64)], true)?;
    let mut strict = raw.lazy().cast_schema(&target, true);
    assert_eq!(Schema::from_lazy(&mut strict)?, target);
    assert!(strict.collect_frame().is_err());

    // Retain the raw token so a parse failure remains distinguishable from absence.
    let parsed = raw.lazy().with_columns_exprs(vec![
        col("raw").cast(DataType::Int64).alias("tick"),
        lit(origin).strict_cast(DataType::Int64).alias("origin"),
        lit(0.5_f64)
            .strict_cast(DataType::Float64)
            .alias("ns_per_tick"),
    ]);
    let scale = col("ns_per_tick");
    let early = col("tick") * scale.clone() - col("origin") * scale.clone();
    let late = (col("tick") - col("origin")) * scale;
    let mut query = parsed.with_columns_exprs(vec![
        col("raw").is_null().alias("missing"),
        col("raw")
            .is_not_null()
            .and(col("tick").is_null())
            .alias("rejected"),
        early.alias("scale_first"),
        late.alias("subtract_first"),
    ]);
    let expected = Schema::from_lazy(&mut query)?;
    for name in ["scale_first", "subtract_first"] {
        assert_eq!(expected.get(name), Some(&DataType::Float64));
    }
    let prepared = query.prepare()?;
    assert_eq!(expected, Schema::from_ir(prepared.optimized()));
    let replay = GDSPlan::from_bytes(&prepared.plan().to_bytes()?)?.collect_frame()?;
    let frame = prepared.collect_frame()?;
    assert_eq!(expected, Schema::from_frame(&frame));
    assert!(frame.equals(&replay));

    let delta = col("subtract_first");
    let summary = frame.select(&[
        len().alias("attempts"),
        delta.clone().count().alias("observed"),
        col("scale_first").mean().alias("scale_first_mean_ns"),
        delta.clone().mean().alias("observed_mean_ns"),
        delta
            .fill_null(lit(0.0))
            .mean()
            .alias("zero_filled_mean_ns"),
    ])?;
    let mut report = json!({"origin": origin.to_string()});
    for name in ["attempts", "observed"] {
        report[name] = json!(summary.column(name)?.get_index(0)?.try_extract::<u32>()?);
    }
    for name in [
        "observed_mean_ns",
        "scale_first_mean_ns",
        "zero_filled_mean_ns",
    ] {
        report[name] = json!(summary.column(name)?.get_index(0)?.try_extract::<f64>()?);
    }
    for name in ["scale_first", "subtract_first"] {
        report["positive_events"][name] = json!(frame.filter(col(name).gt(lit(0.0)))?.height());
    }
    let mut rows = Vec::new();
    for row in frame.to_dicts()? {
        rows.push(json!({
            "raw": row["raw"].extract_str(),
            "missing": row["missing"].extract_bool(),
            "rejected": row["rejected"].extract_bool(),
            "scale_first_ns": row["scale_first"].extract::<f64>(),
            "subtract_first_ns": row["subtract_first"].extract::<f64>(),
        }));
    }
    report["rows"] = json!(rows);
    Ok(report)
}

fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let origin = match args.as_slice() {
        [] => LARGE,
        [flag] if flag == "--record" => LARGE,
        [flag] if flag == "small" => 1000,
        _ => return Err("expected small or --record".into()),
    };
    let output = serde_json::to_string_pretty(&study(origin)?)?;
    println!("{output}");
    if args == ["--record"] {
        std::fs::write(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("fixtures/collections/dataframe/dataframe_clock.json"),
            format!("{output}\n"),
        )?;
    }
    Ok(())
}

#[test]
fn translating_the_clock_preserves_elapsed_time_only_when_subtracting_first() -> Result<()> {
    let small = study(1000)?;
    let large = study(LARGE)?;
    for (i, elapsed) in [0.0, 0.5, 1.5].into_iter().enumerate() {
        assert_eq!(small["rows"][i]["scale_first_ns"], elapsed);
        assert_eq!(small["rows"][i]["subtract_first_ns"], elapsed);
        assert_eq!(large["rows"][i]["subtract_first_ns"], elapsed);
    }
    assert_eq!(large["rows"][1]["scale_first_ns"], 0.0);
    assert_eq!(large["rows"][2]["scale_first_ns"], 2.0);
    assert_eq!(
        large["positive_events"],
        json!({"scale_first": 1, "subtract_first": 2})
    );
    Ok(())
}

#[test]
fn changing_the_denominator_changes_the_question() -> Result<()> {
    let report = study(LARGE)?;
    assert_eq!(report["attempts"], 5);
    assert_eq!(report["observed"], 3);
    assert_eq!(report["rows"][3]["missing"], true);
    assert_eq!(report["rows"][3]["rejected"], false);
    assert_eq!(report["rows"][4]["missing"], false);
    assert_eq!(report["rows"][4]["rejected"], true);
    assert_eq!(report["scale_first_mean_ns"], report["observed_mean_ns"]);
    assert_eq!(report["observed_mean_ns"], 2.0 / 3.0);
    assert_eq!(report["zero_filled_mean_ns"], 0.4);
    Ok(())
}

#[test]
fn recording_matches_the_executed_experiment() -> Result<()> {
    let expected: Value = serde_json::from_str(include_str!(
        "../fixtures/collections/dataframe/dataframe_clock.json"
    ))?;
    assert_eq!(study(LARGE)?, expected);
    Ok(())
}
