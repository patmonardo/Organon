//! Clean bakery labels and count the batches at each step.
//! Run with `cargo run -p gds --example dataframe_labels`.
//! Add `-- --record` to refresh the Dashboard lesson.
use gds::dataframe::prelude::*;
use serde_json::{json, Value};

fn stage(labels: &GDSSeries, deferred: &GDSSeries) -> PolarsResult<Value> {
    assert!(labels.equals_with_options(deferred, true, true, true));
    let chars = labels.str().len_chars()?;
    let bytes = labels.str().len_bytes()?;
    let mut rows = Vec::new();
    for i in 0..labels.len() {
        rows.push(json!({
            "label": labels.get_index(i)?.extract_str(),
            "chars": chars.get_index(i)?.extract::<u32>(),
            "bytes": bytes.get_index(i)?.extract::<u32>(),
        }));
    }

    // Sort by label so ties in frequency have a reproducible order.
    let frequencies = labels.value_counts(false, false, "batches", false)?.sort(
        &["label"],
        PolarsSortMultipleOptions::default().with_nulls_last(true),
    )?;
    let names = frequencies.column("label")?;
    let counts = frequencies.column("batches")?;
    let mut groups = Vec::new();
    for i in 0..frequencies.height() {
        groups.push(json!({
            "label": names.get_index(i)?.extract_str(),
            "batches": counts.get_index(i)?.try_extract::<u32>()?,
        }));
    }
    Ok(json!({"rows": rows, "groups": groups, "distinct": labels.n_unique()?}))
}

fn record() -> Result<Value, Box<dyn std::error::Error>> {
    // The last named batch spells é as e followed by a combining accent.
    let raw = GDSSeries::from(
        "label",
        &[
            Some(" Rye "),
            Some("RYE"),
            Some("rye"),
            Some("Café"),
            Some("Cafe\u{301}"),
            None,
        ][..],
    );
    let trimmed = raw.str().strip_whitespace()?;
    let lower = trimmed.str().to_lowercase()?;
    let normalized = lower.str().normalize(UnicodeForm::NFC)?;

    // Ask the same questions of a LazyFrame, then replay its recorded Plan.
    let trim = str_ns(col("label")).strip_whitespace();
    let fold = trim.clone().str().to_lowercase();
    let plan = raw
        .to_frame()?
        .lazy()
        .select_exprs(vec![
            col("label"),
            trim.alias("trimmed"),
            fold.clone().alias("lower"),
            fold.str().normalize(UnicodeForm::NFC).alias("normalized"),
        ])
        .prepare()?;
    let replay = GDSPlan::from_bytes(&plan.plan().to_bytes()?)?.collect_frame()?;
    assert!(replay.equals(&plan.collect_frame()?));
    Ok(json!({
        "engine": gds::dataframe::utils::version::get_polars_version(),
        "raw": stage(&raw, &replay.column("label")?)?,
        "trimmed": stage(&trimmed, &replay.column("trimmed")?.alias("label"))?,
        "lower": stage(&lower, &replay.column("lower")?.alias("label"))?,
        "normalized": stage(&normalized, &replay.column("normalized")?.alias("label"))?,
    }))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data = record()?;
    if std::env::args().nth(1).as_deref() == Some("--record") {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures/collections/dataframe/dataframe_labels.json");
        std::fs::write(&path, format!("{}\n", serde_json::to_string_pretty(&data)?))?;
        println!("Recorded {}", path.display());
    } else {
        for key in ["raw", "trimmed", "lower", "normalized"] {
            println!("{key} · {}", data[key]["groups"]);
        }
    }
    Ok(())
}

#[test]
fn dashboard_matches_the_series_and_replayed_plan() {
    let expected: Value = serde_json::from_str(include_str!(
        "../fixtures/collections/dataframe/dataframe_labels.json"
    ))
    .unwrap();
    assert_eq!(record().unwrap(), expected);
}
