//! Exercise the native counterparts of the examples published by gql_functions.
//! The optional live comparison also executes the text with the local FlowQuery runner.
use gds::collections::{
    dataframe::{
        coalesce, concat_list, lit,
        pl::{DataType, Field, TimeZone, NULL},
        record, GDSPlan,
    },
    dataset::{
        base_frame::{
            api::{AstNode, GraphSources, KnowledgeGraph, Statement},
            compute::Runner,
        },
        dsl::functions::graph::*,
    },
};
use gds::{gql_return, gql_with, tbl_def};
use serde_json::{json, Value};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn graph() -> Result<GraphSources> {
    let nodes = tbl_def!((id:["1","2"]), (label:["Item","Item"]), (name:["alpha","beta"]))?;
    let links =
        tbl_def!((id:["3"]), (source:["1"]), (target:["2"]), (kind:["USES"]), (weight:i64 => [4]))?;
    Ok(KnowledgeGraph::new(nodes, links)?.sources())
}

// Anchor literal expressions to one row. Graph examples use the full fixture.
fn one() -> AstNode {
    matching(node("n").with_identity(lit("1")), [])
}

fn example(builder: &str, index: usize) -> Result<AstNode> {
    let positive_integer = |x| gql_to_integer(x).gt(lit(0i64));
    let pair = concat_list(&[lit(4i64), lit(8i64)])?;
    let sparse = concat_list(&[lit(4i64), lit(NULL), lit(8i64)])?;
    let empty = || gql_to_json(lit("[]"), DataType::List(Box::new(DataType::Int64)));
    let instant = || lit("2024-02-29T12:30:00Z");
    let rows = match (builder, index) {
        ("gql_id" | "gql_element_id" | "gql_properties" | "gql_labels", 0) => {
            matching(node("n"), [])
        }
        ("gql_length" | "gql_nodes" | "gql_relationships" | "gql_type", 0) => {
            matching(node("a"), [outgoing("r", node("b"))]).named_path("p")
        }
        _ => one(),
    };
    let value = match (builder, index) {
        ("gql_id", 0) => gql_id("n"),
        ("gql_element_id", 0) => gql_element_id("n"),
        ("gql_properties", 0) => gql_properties("n"),
        ("gql_labels", 0) => gql_labels("n"),
        ("gql_length", 0) => gql_length("p"),
        ("gql_nodes", 0) => gql_nodes("p"),
        ("gql_relationships", 0) => gql_relationships("p"),
        ("gql_type", 0) => gql_type("r"),
        ("gql_type", 1) => gql_value_type(lit(42i64)),
        ("gql_date", 0) => gql_date(lit("2024-02-29")),
        ("gql_datetime", 0) => gql_datetime(instant()),
        ("gql_duration", 0) => gql_duration(lit("P3DT12H")),
        ("gql_local_datetime", 0) => gql_local_datetime(instant(), TimeZone::UTC),
        ("gql_local_time", 0) => gql_local_time(instant(), TimeZone::UTC),
        ("gql_time", 0) => gql_time(instant()),
        ("gql_timestamp", 0) => gql_timestamp(),
        ("gql_rand", 0) => gql_rand(),
        ("gql_functions", 0) => gql_functions(Some("aggregate")),
        ("coalesce", 0) => coalesce(&[lit(NULL), lit("oak")]),
        ("gql_log", 0) => gql_log(lit(1i64)),
        ("gql_log", 1) => gql_to_string(gql_log(lit(0i64))),
        ("gql_log10", 0) => gql_log10(lit(100i64)),
        ("gql_log10", 1) => gql_to_string(gql_log10(lit(-1i64))),
        ("gql_pow", 0) => gql_pow(lit(16i64), lit(0.5f64)),
        ("gql_pow", 1) => gql_to_string(gql_pow(gql_to_float(lit("-Infinity")), lit(0.5f64))),
        ("gql_round", 0) => gql_round(lit(-2.5f64)),
        ("gql_round", 1) => gql_round_to(lit(-2.5f64), 0),
        ("gql_round", 2) => gql_to_string(gql_round_to(lit(2i64), 309)),
        ("gql_to_float", 0) => gql_to_float(lit("4.5")),
        ("gql_to_float", 1) => gql_to_float(lit("0b11")),
        ("gql_to_integer", 0) => gql_to_integer(lit("4.5")),
        ("gql_to_integer", 1) => gql_to_integer(lit("0x10")),
        ("gql_to_integer", 2) => gql_to_integer(lit("0o17")),
        ("gql_to_string", 0) => gql_to_string(lit(42i64)),
        ("gql_to_string", 1) => gql_to_string(concat_list(&[lit(1i64), lit(2i64), lit(3i64)])?),
        ("gql_to_string", 2) => gql_to_string(record(vec![lit(7i64).alias("age")])),
        ("gql_to_string", 3) => gql_to_string(gql_to_float(lit("1e20"))),
        ("gql_to_string", 4) => gql_to_string(concat_list(
            &["1e-7", "1e-6", "1e20", "1e21"].map(|s| gql_to_float(lit(s))),
        )?),
        ("gql_to_lower", 0) => gql_to_lower(lit("OAK")),
        ("gql_trim", 0) => gql_trim(lit(" oak ")),
        ("gql_replace", 0) => gql_replace(lit("oak leaf"), lit("oak"), lit("ash")),
        ("gql_string_distance", 0) => gql_string_distance(lit("oak"), lit("oar")),
        ("gql_substring", 0) => gql_substring(lit("sapling"), 3, None),
        ("gql_stringify", 0) => {
            gql_stringify_with_indent(record(vec![lit(7i64).alias("age")]), lit(0i64))
        }
        ("gql_stringify", 1) => gql_stringify_with_indent(
            record(vec![
                gql_to_float(lit("1e-6")).alias("tiny"),
                gql_to_float(lit("1e20")).alias("big"),
            ]),
            lit(2i64),
        ),
        ("gql_to_json", 0) => gql_to_json(
            lit(r#"{"age":7}"#),
            DataType::Struct(vec![Field::new("age".into(), DataType::Int64)]),
        ),
        ("gql_head", 0) => gql_head(pair),
        ("gql_head", 1) => gql_head(lit(NULL)),
        ("gql_head", 2) => gql_head(empty()),
        ("gql_head", 3) => gql_head(concat_list(&[lit(NULL), lit(8i64)])?),
        ("gql_last", 0) => gql_last(pair),
        ("gql_last", 1) => gql_last(lit(NULL)),
        ("gql_last", 2) => gql_last(empty()),
        ("gql_last", 3) => gql_last(concat_list(&[lit(4i64), lit(NULL)])?),
        ("gql_tail", 0) => gql_tail(pair),
        ("gql_tail", 1) => gql_tail(lit(NULL)),
        ("gql_tail", 2) => gql_tail(empty()),
        ("gql_tail", 3) => gql_tail(concat_list(&[lit(NULL), lit(2i64), lit(NULL)])?),
        ("gql_size", 0) => gql_size(sparse),
        ("gql_size", 1) => gql_size(lit(NULL)),
        ("gql_size", 2) => gql_size(empty()),
        ("gql_size", 3) => gql_size(concat_list(&[lit(NULL)])?),
        ("gql_range", 0) => gql_range(lit(4i64), lit(8i64)),
        ("gql_range", 1) => gql_range(lit(NULL), lit("3")),
        ("gql_range", 2) => gql_range(lit(1.5f64), lit(3.7f64)),
        ("gql_range", 3) => gql_range(lit(3i64), lit(1i64)),
        ("gql_range", 4) => gql_case(lit(true), concat_list(&[lit(1i64)])?)
            .otherwise(gql_range(lit("1"), lit(3i64))),
        ("gql_join", 0) => gql_join(concat_list(&[lit("oak"), lit("ash")])?, lit(" / ")),
        ("gql_join", 1) => gql_join(concat_list(&[lit(1i64), lit(NULL), lit(2i64)])?, lit("|")),
        ("gql_join", 2) => gql_join(concat_list(&[lit(true), lit(false)])?, None),
        ("gql_join", 3) => gql_join(
            gql_to_json(
                lit("[[1,2],[],[3]]"),
                DataType::List(Box::new(DataType::List(Box::new(DataType::Int64)))),
            ),
            lit("|"),
        ),
        ("gql_join", 4) => gql_join(
            concat_list(&["1e-6", "1e21"].map(|s| gql_to_float(lit(s))))?,
            lit("|"),
        ),
        ("gql_split", 0) => gql_split(lit("oak/ash"), lit("/")),
        ("gql_split", 1) => gql_split(lit("oak"), None),
        ("gql_split", 2) => gql_split(lit(""), lit("")),
        ("gql_split", 3) => gql_split(lit("a..b."), lit(".")),
        ("gql_split", 4) => gql_split(lit("a🌱b🌱"), lit("🌱")),
        ("gql_map_keys", 0) => gql_map_keys(gql_map_literal([
            ("species", lit("oak")),
            ("age", lit(7i64)),
        ])),
        ("gql_all", 0) => gql_all(pair, |x| x.gt(lit(0i64))),
        ("gql_all", 1) => gql_all(lit(NULL), |x| x.gt(lit(0i64))),
        ("gql_any", 1) => gql_any(lit(NULL), |x| x.gt(lit(0i64))),
        ("gql_none", 1) => gql_none(lit(NULL), |x| x.gt(lit(0i64))),
        ("gql_single", 1) => gql_single(lit(NULL), |x| x.gt(lit(0i64))),
        ("gql_all", 2) => gql_all(concat_list(&[lit("0"), lit("bad")])?, positive_integer),
        ("gql_any", 2) => gql_any(concat_list(&[lit("1"), lit("bad")])?, positive_integer),
        ("gql_none", 2) => gql_none(concat_list(&[lit("1"), lit("bad")])?, positive_integer),
        ("gql_single", 2) => gql_single(
            concat_list(&[lit("1"), lit("1"), lit("bad")])?,
            positive_integer,
        ),
        ("gql_any", 0) => gql_any(pair, |x| x.gt(lit(5i64))),
        ("gql_none", 0) => gql_none(pair, |x| x.lt(lit(0i64))),
        ("gql_single", 0) => gql_single(pair, |x| x.gt(lit(5i64))),
        ("gql_sum", 0) => gql_sum(pair, |x| x * lit(2i64)),
        ("gql_sum", 1) => gql_sum(sparse, |x| x),
        ("gql_sum", 2) => gql_sum(empty(), |x| x),
        ("gql_sum", 3) => gql_sum_where(
            concat_list(&[lit("2"), lit("bad"), lit("3")])?,
            |x| x.neq(lit("bad")),
            gql_to_integer,
        ),
        ("gql_sum", 4) => coalesce(&[lit(7i64), gql_sum(lit(NULL), |x| x)]),
        (_, 0) if builder.starts_with("Reducer::") => {
            let reducer = match builder {
                "Reducer::Avg" => Reducer::Avg,
                "Reducer::Collect" => Reducer::Collect,
                "Reducer::Count" => Reducer::Count,
                "Reducer::Max" => Reducer::Max,
                "Reducer::Min" => Reducer::Min,
                "Reducer::Sum" => Reducer::Sum,
                _ => panic!("uncovered reducer {builder}"),
            };
            let values = if reducer == Reducer::Count {
                sparse
            } else {
                pair
            };
            let rows = rows.unwind(values, "x");
            return Ok(gql_with!(rows; value=reducer.on(gql_var("x"))));
        }
        _ => panic!("uncovered example {index} for {builder}"),
    };
    Ok(gql_with!(rows; value=value))
}

// Wrap the column in a record to preserve the distinction between text and
// numbers when transporting scalar, nested and graph results to the reference.
fn values(rows: AstNode, sources: &GraphSources) -> Result<Vec<Value>> {
    let object = record(vec![gql_var("value").alias("v")]);
    let query = gql_return!(rows; encoded=gql_stringify_with_indent(object,lit(0i64)));
    let mut runner = Runner::new(Statement::new(query, sources.clone()), None).with_provenance();
    runner.run()?;
    let base = runner.base().unwrap();
    let plan = GDSPlan::from_bytes(&base.path().plan().to_bytes()?)?;
    assert!(plan.collect_frame()?.equals(base.dataframe()));
    let column = base.dataframe().get_column("encoded")?;
    column
        .str()?
        .iter()
        .map(|text| {
            let mut row: Value = serde_json::from_str(text.ok_or("missing result")?)?;
            Ok(row.get_mut("v").ok_or("missing value")?.take())
        })
        .collect()
}

fn native_examples() -> Result<Vec<Value>> {
    let sources = graph()?;
    let rows = one().unwind(gql_functions(None), "value");
    let catalog = values(rows, &sources)?;
    let mut cases = Vec::new();
    for entry in catalog {
        let builder = entry["builder"].as_str().unwrap();
        let mut results = Vec::new();
        for (i, query) in entry["examples"].as_array().unwrap().iter().enumerate() {
            let output =
                values(example(builder, i)?, &sources).map_err(|e| format!("{query}: {e}"))?;
            // A missing list and a null endpoint each yield one null cell.
            // Distinguish that result from a projection returning no rows.
            if matches!(
                (builder, i),
                ("gql_head" | "gql_last", 1..=3) | ("gql_tail" | "gql_size" | "gql_range", 1)
            ) {
                assert_eq!(output, [Value::Null], "{query}");
            } else {
                assert!(
                    !output.is_empty() && output.iter().all(|x| !x.is_null()),
                    "{query}"
                );
            }
            results.push(output);
        }
        cases.push(json!({"entry":entry,"results":results}));
    }
    Ok(cases)
}

#[test]
fn every_catalog_example_has_a_native_result_and_replays() -> Result {
    let cases = native_examples()?;
    assert_eq!(cases.len(), 51);
    assert_eq!(
        cases
            .iter()
            .map(|c| c["results"].as_array().unwrap().len())
            .sum::<usize>(),
        101
    );
    Ok(())
}

#[test]
#[ignore = "requires Node and the local ref/flowquery dependencies"]
fn compare_with_local_flowquery() -> Result {
    use std::process::{Command, Stdio};
    let started = chrono::Utc::now().timestamp_millis();
    let cases = native_examples()?;
    let operators = operators::native()?;
    let mut child = Command::new("node")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../ref/flowquery"))
        .env("TZ", "UTC")
        .args([
            "-r",
            "ts-node/register/transpile-only",
            "-e",
            include_str!("flowquery_catalog/compare.cjs"),
        ])
        .stdin(Stdio::piped())
        .spawn()?;
    serde_json::to_writer(
        child.stdin.take().unwrap(),
        &json!({"started":started, "cases":cases,"operators":operators}),
    )?;
    assert!(
        child.wait()?.success(),
        "FlowQuery catalog comparison failed"
    );
    Ok(())
}

#[path = "flowquery_catalog/operators.rs"]
mod operators;
