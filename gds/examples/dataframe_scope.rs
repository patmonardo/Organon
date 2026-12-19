//! Doctrine 045. Can the witness change from one event to the next?
use gds::dataframe::prelude::*;
use serde_json::{json, Value};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn readings() -> PolarsResult<DataFrame> {
    let (t, f, u) = (Some(true), Some(false), None);
    tbl_def!(
        (run: ["split", "split", "steady", "steady", "steady", "gap", "gap", "miss", "idle"]),
        (event: i64 => [1, 2, 3, 4, 5, 6, 7, 8, 9]),
        (eligible: bool => [true, true, true, true, false, true, true, true, false]),
        (a: Option<bool> => [t, f, t, t, f, t, u, f, f]),
        (b: Option<bool> => [f, t, f, u, f, f, f, f, f])
    )
}

fn study(include_all: bool) -> Result<Value> {
    let input = readings()?;
    let scoped = |expr: GDSExpr| {
        if include_all {
            expr
        } else {
            expr.filter(col("eligible"))
        }
    };
    let covered = any_horizontal([col("a"), col("b")])?;
    let grouped = input.lazy().group_by(vec![col("run")], true).agg(vec![
        len().alias("recorded"),
        scoped(col("event")).len().alias("events"),
        scoped(covered.clone()).all(false).alias("every_event"),
        scoped(col("a")).all(false).alias("a_always"),
        scoped(col("b")).all(false).alias("b_always"),
        scoped(covered).alias("reports"),
    ]);
    let reports = list_ns(col("reports"));
    let query = grouped.with_columns_exprs(vec![
        any_horizontal([col("a_always"), col("b_always")])?.alias("same_detector"),
        expr!((events > 0) && every_event).alias("nonempty_coverage"),
        reports.clone().all_kleene().alias("from_list"),
        reports.clone().all().alias("ignoring_nulls"),
        reports.any_kleene().alias("some_event"),
    ]);
    let prepared = query.prepare()?;
    let replay = GDSPlan::from_bytes(&prepared.plan().to_bytes()?)?.collect_frame()?;
    let result = prepared.collect_frame()?;
    assert!(result.equals(&replay));
    assert!(result
        .column("every_event")?
        .equals(&result.column("from_list")?));

    // Move the filter outside the aggregations to see which groups still exist.
    let selected = if include_all {
        input.clone()
    } else {
        input.filter(col("eligible"))?
    };
    let surviving = selected
        .lazy()
        .group_by(vec![col("run")], true)
        .agg(vec![len().alias("events")])
        .collect_frame()?;
    let mut runs = Vec::new();
    for row in result.to_dicts()? {
        let mut summary = json!({
            "run": row["run"].extract_str(),
            "recorded": row["recorded"].try_extract::<u32>()?,
            "events": row["events"].try_extract::<u32>()?,
        });
        for name in [
            "every_event",
            "same_detector",
            "nonempty_coverage",
            "a_always",
            "b_always",
            "some_event",
            "ignoring_nulls",
        ] {
            summary[name] = json!(row[name].extract_bool());
        }
        runs.push(summary);
    }
    let mut evidence = Vec::new();
    for row in input.to_dicts()? {
        evidence.push(json!({
            "run": row["run"].extract_str(),
            "event": row["event"].try_extract::<i64>()?,
            "eligible": row["eligible"].extract_bool(),
            "a": row["a"].extract_bool(),
            "b": row["b"].extract_bool(),
        }));
    }
    let names = surviving.column("run")?;
    let mut retained = Vec::new();
    for i in 0..names.len() {
        retained.push(json!(names.get_index(i)?.extract_str()));
    }
    Ok(json!({
        "scope": if include_all {"all"} else {"eligible"},
        "readings": evidence,
        "runs": runs,
        "runs_after_frame_filter": retained,
    }))
}

fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let include_all = match args.as_slice() {
        [] => false,
        [arg] if arg == "--record" || arg == "eligible" => false,
        [arg] if arg == "all" => true,
        _ => return Err("expected eligible, all or --record".into()),
    };
    let output = serde_json::to_string_pretty(&study(include_all)?)?;
    println!("{output}");
    if args == ["--record"] {
        std::fs::write(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("fixtures/collections/dataframe/dataframe_scope.json"),
            format!("{output}\n"),
        )?;
    }
    Ok(())
}

#[test]
fn changing_the_domain_keeps_the_evidence_fixed() -> Result<()> {
    let eligible = study(false)?;
    let all = study(true)?;
    assert_eq!(eligible["readings"], all["readings"]);
    assert_eq!(
        eligible["runs_after_frame_filter"],
        json!(["split", "steady", "gap", "miss"])
    );
    assert_eq!(
        all["runs_after_frame_filter"],
        json!(["split", "steady", "gap", "miss", "idle"])
    );
    let runs = &eligible["runs"];
    assert_eq!(runs[0]["every_event"], true);
    assert_eq!(runs[0]["same_detector"], false);
    assert_eq!(runs[1]["same_detector"], true);
    assert_eq!(all["runs"][1]["every_event"], false);
    assert_eq!(runs[2]["ignoring_nulls"], true);
    assert_eq!(runs[2]["every_event"], Value::Null);
    assert_eq!(runs[2]["nonempty_coverage"], Value::Null);
    assert_eq!(runs[3]["every_event"], false);
    assert_eq!(runs[4]["events"], 0);
    assert_eq!(runs[4]["some_event"], false);
    assert_eq!(runs[4]["every_event"], true);
    assert_eq!(runs[4]["same_detector"], true);
    assert_eq!(runs[4]["nonempty_coverage"], false);
    assert_eq!(all["runs"][4]["every_event"], false);
    Ok(())
}

#[test]
fn recording_matches_the_replayed_plan() -> Result<()> {
    let recorded: Value = serde_json::from_str(include_str!(
        "../fixtures/collections/dataframe/dataframe_scope.json"
    ))?;
    assert_eq!(study(false)?, recorded);
    Ok(())
}
