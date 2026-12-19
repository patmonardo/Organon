//! Doctrine 046. Which run determines the comparison for this event?
use gds::dataframe::prelude::*;
use serde_json::{json, Value};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn readings() -> PolarsResult<DataFrame> {
    // Arrival order differs from clock order within each run.
    tbl_def!(
        (event: i64 => [102, 203, 101, 201, 103, 202]),
        (run: ["red", "blue", "red", "blue", "red", "blue"]),
        (tick: i64 => [2, 3, 1, 1, 3, 2]),
        (signal: i64 => [12, 4, 20, 8, 4, 6]),
        (keep: bool => [true, true, false, true, true, true])
    )
}

fn windows(input: GDSLazyFrame) -> PolarsResult<GDSLazyFrame> {
    let previous = col("event").shift(lit(1_i64)).over_with_options(
        Some([col("run")]),
        Some(([col("tick")], SortOptions::default())),
        WindowMapping::GroupsToRows,
    )?;
    Ok(input
        .with_columns_exprs(vec![
            col("signal").mean().over([col("run")])?.alias("run_mean"),
            previous.alias("previous_event"),
        ])
        .with_columns_exprs(vec![
            (col("signal") - col("run_mean")).alias("deviation"),
            expr!(signal > run_mean).alias("above"),
        ]))
}

fn execute(query: GDSLazyFrame) -> Result<DataFrame> {
    let prepared = query.prepare()?;
    let replay = GDSPlan::from_bytes(&prepared.plan().to_bytes()?)?.collect_frame()?;
    let result = prepared.collect_frame()?;
    assert!(result.equals(&replay));
    Ok(result)
}

fn annotate(input: &DataFrame) -> Result<DataFrame> {
    let result = execute(windows(input.lazy())?)?;
    assert!(input.equals(&result.select_columns(&["event", "run", "tick", "signal", "keep"])?));
    Ok(result)
}

fn study(before: bool) -> Result<Value> {
    let input = readings()?;
    let population = if before {
        input.filter(col("keep"))?
    } else {
        input.clone()
    };
    let groups = population
        .lazy()
        .group_by(vec![col("run")], true)
        .agg(vec![
            len().alias("events"),
            col("signal").mean().alias("run_mean"),
        ])
        .collect_frame()?;
    let mut summaries = serde_json::Map::new();
    for row in groups.to_dicts()? {
        summaries.insert(
            row["run"].extract_str().unwrap().to_owned(),
            json!({
                "events": row["events"].try_extract::<u32>()?,
                "run_mean": row["run_mean"].try_extract::<f64>()?,
            }),
        );
    }
    let annotated = annotate(&population)?;
    let mut events = Vec::new();
    for row in annotated.to_dicts()? {
        let run = row["run"].extract_str().unwrap();
        let mean = row["run_mean"].try_extract::<f64>()?;
        assert_eq!(summaries[run]["run_mean"], mean);
        events.push(json!({
            "event": row["event"].try_extract::<i64>()?,
            "run": run,
            "tick": row["tick"].try_extract::<i64>()?,
            "signal": row["signal"].try_extract::<i64>()?,
            "run_mean": mean,
            "deviation": row["deviation"].try_extract::<f64>()?,
            "above": row["above"].extract_bool(),
            "previous_event": row["previous_event"].extract::<i64>(),
        }));
    }
    // Check filter placement in a single optimized Plan against the staged calculation.
    let visible = execute(if before {
        windows(input.lazy().filter(col("keep")))?
    } else {
        windows(input.lazy())?.filter(col("keep"))
    })?;
    assert!(visible.equals(&annotated.filter(col("keep"))?));
    let ids = visible.column("event")?;
    let shown = (0..visible.height())
        .map(|i| ids.get_index(i)?.try_extract::<i64>())
        .collect::<PolarsResult<Vec<_>>>()?;
    Ok(json!({
        "filter": if before {"before"} else {"after"},
        "groups": summaries,
        "window_rows": events,
        "visible_events": shown,
    }))
}

fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let before = match args.as_slice() {
        [] => false,
        [arg] if arg == "--record" || arg == "after" => false,
        [arg] if arg == "before" => true,
        _ => return Err("expected before, after or --record".into()),
    };
    let output = serde_json::to_string_pretty(&study(before)?)?;
    println!("{output}");
    if args == ["--record"] {
        std::fs::write(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("fixtures/collections/dataframe/dataframe_windows.json"),
            format!("{output}\n"),
        )?;
    }
    Ok(())
}

#[test]
fn changing_arrival_order_keeps_results_attached_to_their_events() -> Result<()> {
    let input = readings()?;
    let forward = annotate(&input)?;
    assert!(forward.equals(&annotate(&input.reverse())?.reverse()));
    let previous = GDSSeries::from(
        "previous_event",
        &[Some(101_i64), Some(202), None, None, Some(102), Some(201)][..],
    );
    assert!(previous.equals(&forward.column("previous_event")?));
    Ok(())
}

#[test]
fn identical_visible_rows_can_have_different_reference_groups() -> Result<()> {
    let before = study(true)?;
    let after = study(false)?;
    assert_eq!(before["visible_events"], json!([102, 203, 201, 103, 202]));
    assert_eq!(before["visible_events"], after["visible_events"]);
    let first = &before["window_rows"][0];
    let second = &after["window_rows"][0];
    assert_eq!(first["event"], 102);
    assert_eq!(second["event"], 102);
    assert_eq!(first["above"], true);
    assert_eq!(second["above"], false);
    assert_eq!(first["previous_event"], Value::Null);
    assert_eq!(second["previous_event"], 101);
    assert_eq!(before["groups"]["blue"], after["groups"]["blue"]);
    Ok(())
}
