//! Doctrine 044. Which events did a detector rule leave undecided?
use gds::dataframe::prelude::*;
use serde_json::{json, Value};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn readings() -> PolarsResult<DataFrame> {
    let (t, f, u) = (Some(true), Some(false), None);
    tbl_def!(
        (event: i64 => [1, 2, 3, 4, 5, 6, 7, 8, 9]),
        (a: Option<bool> => [t, t, t, f, f, f, u, u, u]),
        (b: Option<bool> => [t, f, u, t, f, u, t, f, u])
    )
}

fn execute(query: GDSLazyFrame) -> Result<DataFrame> {
    let prepared = query.prepare()?;
    let replay = GDSPlan::from_bytes(&prepared.plan().to_bytes()?)?.collect_frame()?;
    let frame = prepared.collect_frame()?;
    assert!(frame.equals(&replay));
    Ok(frame)
}

fn ids(frame: &DataFrame) -> PolarsResult<Vec<i64>> {
    let events = frame.column("event")?;
    (0..frame.height())
        .map(|i| events.get_index(i)?.try_extract::<i64>())
        .collect()
}

fn study(either: bool) -> Result<Value> {
    let input = readings()?;
    let rule = if either { "either" } else { "both" };
    let query = input.lazy().with_columns_exprs(vec![
        expr!(a && b).alias("both"),
        expr!(a || b).alias("either"),
        expr!(a ^ b).alias("exactly_one"),
    ]);
    let table = execute(query.clone())?;
    let predicate = col(rule);
    let accepted = execute(query.clone().filter(predicate.clone()))?;
    let denied = execute(query.clone().filter(predicate.clone().not()))?;
    let unresolved = execute(query.clone().filter(predicate.clone().is_null()))?;
    let remaining = execute(query.remove(predicate.clone()))?;
    assert!(accepted.equals(&table.filter(predicate.clone())?));
    assert!(remaining.equals(&table.remove(predicate)?));

    let rows = table
        .to_dicts()?
        .into_iter()
        .map(|row| -> PolarsResult<_> {
            let mut record = json!({"event": row["event"].try_extract::<i64>()?});
            for name in ["a", "b", "both", "either", "exactly_one"] {
                record[name] = json!(row[name].extract_bool());
            }
            Ok(record)
        })
        .collect::<PolarsResult<Vec<_>>>()?;

    // Among the events left by remove, can any still satisfy the rule?
    let rest = remaining.column(rule)?;
    Ok(json!({
        "rule": rule, "rows": rows,
        "filter": ids(&accepted)?, "filter_not": ids(&denied)?,
        "unknown": ids(&unresolved)?, "remove": ids(&remaining)?,
        "any_after_remove": {
            "ignore_nulls": rest.any(true)?,
            "kleene": rest.any(false)?,
        }
    }))
}

fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let either = match args.as_slice() {
        [] => false,
        [arg] if arg == "--record" || arg == "both" => false,
        [arg] if arg == "either" => true,
        _ => return Err("expected both, either or --record".into()),
    };
    let output = serde_json::to_string_pretty(&study(either)?)?;
    println!("{output}");
    if args == ["--record"] {
        std::fs::write(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("fixtures/collections/dataframe/dataframe_predicates.json"),
            format!("{output}\n"),
        )?;
    }
    Ok(())
}

#[test]
fn both_detectors_must_confirm() -> Result<()> {
    let report = study(false)?;
    assert_eq!(report["filter"], json!([1]));
    assert_eq!(report["filter_not"], json!([2, 4, 5, 6, 8]));
    assert_eq!(report["unknown"], json!([3, 7, 9]));
    assert_eq!(report["remove"], json!([2, 3, 4, 5, 6, 7, 8, 9]));
    assert_eq!(
        report["any_after_remove"],
        json!({"ignore_nulls":false,"kleene":null})
    );
    Ok(())
}

#[test]
fn either_detector_can_confirm() -> Result<()> {
    let report = study(true)?;
    assert_eq!(report["filter"], json!([1, 2, 3, 4, 7]));
    assert_eq!(report["filter_not"], json!([5]));
    assert_eq!(report["unknown"], json!([6, 8, 9]));
    assert_eq!(report["remove"], json!([5, 6, 8, 9]));
    Ok(())
}

#[test]
fn recorded_table_and_complement_match_execution() -> Result<()> {
    let recorded: Value = serde_json::from_str(include_str!(
        "../fixtures/collections/dataframe/dataframe_predicates.json"
    ))?;
    assert_eq!(study(false)?, recorded);
    let frame = readings()?;
    for p in [expr!(a && b), expr!(a || b), expr!(a ^ b)] {
        let complement = frame.filter(p.clone().neq_missing(lit(true)))?;
        assert!(complement.equals(&frame.remove(p.clone())?));
        assert_eq!(
            frame.filter(p)?.height() + complement.height(),
            frame.height()
        );
    }
    Ok(())
}
