//! Property Maps use the same Kernel types in the catalog and GQL Path.
use gds::collections::{
    backends::polars::PolarsNodePropertyValues,
    catalog::{polars_dtype_to_value_type, value_type_to_polars_dtype},
    dataset::{
        base_frame::{
            compute::{BindingOperation, Runner},
            graph_source::GraphSources,
            kg::KnowledgeGraph,
            statement::Statement,
        },
        dsl::functions::graph::*,
    },
};
use gds::dataframe::prelude::*;
use gds::types::{properties::PropertyValues, ValueType};
use gds::{gql_return, gql_with};
use serde_json::json;

fn graph() -> GraphSources {
    let nodes =
        tbl_def!((id: ["a", "b"]), (label: ["Item", "Item"]), (score: i64 => [3, 7])).unwrap();
    let links = tbl_def!((id: ["ab"]), (source: ["a"]), (target: ["b"]), (kind: ["USES"])).unwrap();
    KnowledgeGraph::new(nodes, links).unwrap().sources()
}

#[test]
fn typed_map_storage_round_trips_in_the_catalog() {
    use ValueType::*;
    for t in [
        StringMap,
        LongMap,
        DoubleMap,
        BooleanMap,
        StringMapArray,
        LongMapArray,
        DoubleMapArray,
        BooleanMapArray,
    ] {
        let dtype = value_type_to_polars_dtype(t, None).unwrap();
        assert_eq!(polars_dtype_to_value_type(&dtype), t);
        if matches!(t, StringMap | LongMap | DoubleMap | BooleanMap) {
            assert!(t.is_compatible_with(UntypedMap));
        } else {
            assert!(t.is_compatible_with(UntypedArray));
            assert!(!t.is_compatible_with(UntypedMap));
        }
    }
    assert_eq!(
        polars_dtype_to_value_type(&DataType::List(Box::new(DataType::Struct(vec![])))),
        UntypedArray
    );
    assert!(value_type_to_polars_dtype(UntypedMap, None).is_none());
}

#[test]
fn graph_maps_follow_with_filter_and_plan_replay() -> Result<(), Box<dyn std::error::Error>> {
    let query = matching(node("n"), []);
    let scores = gql_map_literal([
        ("now", gql_col("n", "score")),
        ("next", gql_col("n", "score") + lit(1_i64)),
    ]);
    let query = gql_with!(query; scores = scores);
    let query = query.where_expr(gql_map_get(gql_var("scores"), lit("next")).gt(lit(5)));
    let query = gql_return!(query;
        scores = gql_var("scores"),
        keys = gql_map_keys(gql_var("scores")),
        values = gql_map_values(gql_var("scores")),
        value = gql_map_get(gql_var("scores"),lit("now"))
    );
    let base = Statement::new(query, graph()).run_base(None, None)?;
    let frame = base.dataframe();
    assert_eq!(frame.height(), 1);
    assert_eq!(frame.column("value")?.first(false), AnyValue::Int64(7));
    assert_eq!(
        frame
            .column("keys")?
            .get_list(0)
            .unwrap()
            .first(false)
            .extract_str(),
        Some("now")
    );
    assert_eq!(
        frame.column("values")?.get_list(0).unwrap().last(false),
        AnyValue::Int64(8)
    );
    let scores = frame.get_column("scores")?;
    assert_eq!(
        polars_dtype_to_value_type(scores.dtype()),
        ValueType::LongMap
    );
    assert_eq!(
        PolarsNodePropertyValues::new(scores.into()).value_type(),
        ValueType::LongMap
    );
    let replay = GDSPlan::from_bytes(&base.path().plan().to_bytes()?)?.collect_frame()?;
    assert!(frame.equals(&replay));
    Ok(())
}

#[test]
fn per_row_lookup_distinguishes_missing_present_null_and_absent_map(
) -> Result<(), Box<dyn std::error::Error>> {
    let entries = gql_col("r", "entries");
    let key = gql_col("r", "pick");
    let query = gql_return!(gql_load("rows","r");
        value = gql_map_get(entries.clone(),key.clone()),
        present = gql_map_contains_key(entries.clone(),key),
        size = gql_map_len(entries.clone()),
        keys = gql_map_keys(entries),
        field = gql_field(gql_col("r","meta"),"*")
    );
    let mut runner = Runner::program(
        [BindingOperation::json(
            "rows",
            json!([
                {"entries":[{"key":"a","value":2},{"key":"b","value":4}],"pick":"b","meta":{"*":"ok","label":"test"}},
                {"entries":[{"key":"b","value":null}],"pick":"b"},
                {"entries":[{"key":"a","value":1}],"pick":"b"},
                {"entries":[],"pick":"a"},
                {"entries":null,"pick":"b"}
            ]),
        )],
        Statement::new(query, graph()),
        None,
    );
    runner.run()?;
    let base = runner.into_base()?;
    let frame = base.dataframe();
    let replay = GDSPlan::from_bytes(&base.path().plan().to_bytes()?)?.collect_frame()?;
    assert!(frame.equals(&replay));
    assert!(frame.column("present")?.equals(&GDSSeries::from(
        "p",
        &[Some(true), Some(true), Some(false), Some(false), None][..]
    )));
    assert!(frame.column("value")?.equals(&GDSSeries::from(
        "v",
        &[Some(4_i64), None, None, None, None][..]
    )));
    assert_eq!(
        frame.column("field")?.first(false).extract_str(),
        Some("ok")
    );
    let keys = frame.column("keys")?;
    assert_eq!(
        keys.get_list(1).unwrap().first(false).extract_str(),
        Some("b")
    );
    assert!(keys.get_list(3).unwrap().is_empty());
    assert_eq!(keys.last(false), AnyValue::Null);
    assert_eq!(frame.column("size")?.get_index(1)?, AnyValue::UInt32(1));
    assert_eq!(frame.column("size")?.get_index(3)?, AnyValue::UInt32(0));
    assert_eq!(frame.column("size")?.last(false), AnyValue::Null);
    Ok(())
}

#[test]
fn malformed_entries_and_expanding_selectors_are_rejected() {
    for (data, reason) in [
        (
            json!([{"key":"x","value":1},{"key":"x","value":2}]),
            "duplicate Map key",
        ),
        (
            json!([{"key":null,"value":1},{"key":"x","value":2}]),
            "Map keys cannot be null",
        ),
        (json!([{"key":3,"value":1}]), "expected a list"),
        (json!([{"name":"x","value":1}]), "expected a list"),
        (json!([null]), "Map keys cannot be null"),
    ] {
        let query =
            gql_return!(gql_load("rows","r"); map = gql_map_from_entries(gql_col("r","entries")));
        let mut runner = Runner::program(
            [BindingOperation::json("rows", json!([{"entries":data}]))],
            Statement::new(query, graph()),
            None,
        );
        let failure = runner.run().unwrap_err().to_string();
        assert!(failure.contains(reason), "{failure}");
    }
    let input = matching(node("n"), []);
    for invalid in [
        gql_map_literal([("x", lit(1)), ("x", lit(2))]),
        gql_map_literal([("x", gql_col("n", "score").sum())]),
        record(vec![gql_col("n", "id"), gql_col("n", "score")])
            .struct_()
            .field_by_name("*"),
    ] {
        let query = gql_return!(input.clone(); map = invalid);
        assert!(Statement::new(query, graph()).run(None, None).is_err());
    }
}

#[test]
fn empty_map_keeps_the_input_rows() -> Result<(), Box<dyn std::error::Error>> {
    let query = gql_return!(matching(node("n"), []); id = gql_col("n","id"),
        size = gql_size(gql_map_keys(gql_map_literal([]))),
        missing = gql_map_get(gql_map_literal([]),lit("x"))
    );
    let frame = Statement::new(query, graph()).run(None, None)?;
    assert_eq!(frame.height(), 2);
    assert_eq!(frame.column("size")?.last(false), AnyValue::UInt32(0));
    assert_eq!(frame.column("missing")?.null_count(), 2);
    Ok(())
}

#[test]
fn scalar_literals_resolve_to_typed_maps() -> Result<(), Box<dyn std::error::Error>> {
    let query = gql_return!(matching(node("n"), []);
        id = gql_col("n","id"),
        labels = gql_map_literal([("name",lit("test"))]),
        flags = gql_map_literal([("enabled",lit(true))]),
        weights = gql_map_literal([("weight",lit(0.75))]),
        counts = gql_map_literal([("a",lit(1)), ("b",lit(2))]),
        total = gql_map_get(gql_map_literal([("a",lit(1)), ("b",lit(2))]), lit("b"))
    );
    let frame = Statement::new(query, graph()).run(None, None)?;
    assert_eq!(frame.column("total")?.last(false), AnyValue::Int64(2));
    for (name, expected) in [
        ("labels", ValueType::StringMap),
        ("flags", ValueType::BooleanMap),
        ("weights", ValueType::DoubleMap),
        ("counts", ValueType::LongMap),
    ] {
        assert_eq!(
            polars_dtype_to_value_type(frame.column(name)?.dtype()),
            expected
        );
    }
    Ok(())
}

#[test]
fn one_map_serves_row_and_list_keys_without_losing_order() -> Result<(), Box<dyn std::error::Error>>
{
    let scores = gql_map_literal([("a", lit(3_i64)), ("b", lit(7_i64))]);
    let query = gql_return!(matching(node("n"), []);
        score = gql_map_get(scores.clone(), gql_col("n","id")),
        present = gql_map_contains_key(scores.clone(), gql_col("n","id")),
        picked = gql_map(gql_split(lit("b,z,a,b"),lit(",")), |k| gql_map_get(scores.clone(), k)),
    );
    let base = Statement::new(query, graph()).run_base(None, None)?;
    let frame = base.dataframe();
    assert!(frame
        .column("score")?
        .equals(&GDSSeries::from("v", &[3_i64, 7][..])));
    assert!(frame
        .column("present")?
        .equals(&GDSSeries::from("ok", &[true, true][..])));
    assert!(frame
        .column("picked")?
        .get_list(0)
        .unwrap()
        .equals(&GDSSeries::from(
            "v",
            &[Some(7_i64), None, Some(3), Some(7)][..]
        )));
    let replay = GDSPlan::from_bytes(&base.path().plan().to_bytes()?)?.collect_frame()?;
    assert!(frame.equals(&replay));
    Ok(())
}

#[test]
fn json_expressions_decode_render_and_replay_nested_values(
) -> Result<(), Box<dyn std::error::Error>> {
    use gds::collections::dataframe::pl::Field;

    let list = DataType::List(Box::new(DataType::Int64));
    let record = DataType::Struct(vec![
        Field::new("name".into(), DataType::String),
        Field::new("scores".into(), list.clone()),
    ]);
    let raw = gql_col("r", "raw");
    let query = gql_with!(gql_load("rows","r"); obj=gql_to_json(raw,record),
        xs=gql_to_json(gql_col("r","xs"),list), spaces=gql_col("r","spaces"));
    let query = gql_return!(query;
        name=gql_field(gql_var("obj"),"name"),
        pretty=gql_stringify(gql_var("obj")),
        compact=gql_stringify_with_indent(gql_var("obj"),lit(0i64)),
        rendered=gql_stringify_with_indent(gql_var("xs"),gql_var("spaces")),
        empty=gql_stringify(lit(NULL))
    );
    let text = r#"{"name":"β","scores":[2,null,4]}"#;
    let rows = json!([
        {"raw":text,"xs":"[1,null,2]","spaces":2},
        {"raw":null,"xs":"[]","spaces":0},
        {"raw":"null","xs":null,"spaces":1}
    ]);
    let mut runner = Runner::program(
        [BindingOperation::json("rows", rows)],
        Statement::new(query, graph()),
        None,
    )
    .with_provenance();
    runner.run()?;
    let base = runner.base().unwrap();
    let frame = base.dataframe();
    assert_eq!(frame.get_column("name")?.str()?.get(0), Some("β"));
    assert_eq!(frame.get_column("compact")?.str()?.get(0), Some(text));
    assert_eq!(
        frame.get_column("pretty")?.str()?.get(0),
        Some(
            r#"{
   "name": "β",
   "scores": [
      2,
      null,
      4
   ]
}"#
        )
    );
    assert_eq!(frame.get_column("pretty")?.null_count(), 2);
    assert_eq!(frame.get_column("empty")?.null_count(), 3);
    assert_eq!(
        frame
            .get_column("rendered")?
            .str()?
            .iter()
            .collect::<Vec<_>>(),
        [Some("[\n  1,\n  null,\n  2\n]"), Some("[]"), None]
    );
    assert_eq!(runner.trace_row(0)?["rendered"].bindings.len(), 2);
    let restored = GDSPlan::from_bytes(&base.path().plan().to_bytes()?)?;
    assert!(restored.collect_frame()?.equals(frame));
    Ok(())
}

#[test]
fn json_errors_only_parse_selected_case_rows() -> Result<(), Box<dyn std::error::Error>> {
    let parsed = gql_to_json(gql_col("r", "text"), DataType::Int64);
    let chosen = gql_case(gql_col("r", "read"), parsed.clone()).otherwise(lit(0i64));
    let run = |expr| {
        let query = gql_return!(gql_load("rows","r"); value=expr);
        let mut runner = Runner::program(
            [BindingOperation::json(
                "rows",
                json!([
                    {"text":"bad","read":false},{"text":"12","read":true}
                ]),
            )],
            Statement::new(query, graph()),
            None,
        );
        runner.run()?;
        Ok::<_, Box<dyn std::error::Error>>(runner)
    };
    assert_eq!(
        run(chosen)?
            .results()
            .unwrap()
            .get_column("value")?
            .i64()?
            .no_null_iter()
            .collect::<Vec<_>>(),
        [0, 12]
    );
    assert!(run(parsed).is_err());
    assert!(run(gql_stringify(gql_col("r", "text"))).is_err());
    Ok(())
}

#[test]
fn flow_to_string_preserves_outer_nulls_and_encodes_nested_values(
) -> Result<(), Box<dyn std::error::Error>> {
    use gds::collections::dataframe::pl::Field;
    let list = DataType::List(Box::new(DataType::Int64));
    let object = DataType::Struct(vec![
        Field::new("name".into(), DataType::String),
        Field::new("scores".into(), list.clone()),
    ]);
    let rows = gql_with!(gql_load("rows","r");
        obj=gql_to_json(gql_col("r","obj"),object),
        groups=gql_to_json(gql_col("r","groups"),DataType::List(Box::new(list)))
    );
    let query = gql_return!(rows;
        text=gql_to_string(gql_var("obj")),
        nested=gql_map(gql_var("groups"),gql_to_string),
        whole=gql_to_string(gql_var("groups")),
        original=gql_to_string(gql_col("r","obj")),
        missing=gql_to_string(lit(NULL))
    );
    let first = r#"{"name":"β","scores":[2,null,4]}"#;
    let escaped = r#"{"name":"\"a\"\n","scores":null}"#;
    let groups = "[[1,2],[],null,[3,null]]";
    let rows = json!([
        {"obj":first,"groups":groups},
        {"obj":escaped,"groups":"[]"},
        {"obj":null,"groups":null},
        {"obj":"null","groups":"null"}
    ]);
    let mut runner = Runner::program(
        [BindingOperation::json("rows", rows)],
        Statement::new(query, graph()),
        None,
    )
    .with_provenance();
    runner.run()?;
    let base = runner.base().unwrap();
    let frame = base.dataframe();
    for (name, expected) in [
        ("text", [Some(first), Some(escaped), None, None]),
        ("whole", [Some(groups), Some("[]"), None, None]),
        ("original", [Some(first), Some(escaped), None, Some("null")]),
        ("missing", [None; 4]),
    ] {
        assert_eq!(
            frame.get_column(name)?.str()?.iter().collect::<Vec<_>>(),
            expected,
            "{name}"
        );
    }
    let nested = frame.get_column("nested")?;
    let values = nested.list()?.get_as_series(0).unwrap();
    assert_eq!(
        values.str()?.iter().collect::<Vec<_>>(),
        [Some("[1,2]"), Some("[]"), None, Some("[3,null]")]
    );
    assert!(nested.list()?.get_as_series(1).unwrap().is_empty());
    assert_eq!(nested.null_count(), 2);
    assert_eq!(runner.trace_row(0)?["text"].bindings.len(), 1);
    let plan = GDSPlan::from_bytes(&base.path().plan().to_bytes()?)?;
    assert!(plan.collect_frame()?.equals(frame));
    Ok(())
}

#[test]
fn flow_to_string_keeps_text_and_formats_numbers_inside_a_list(
) -> Result<(), Box<dyn std::error::Error>> {
    let floats = gql_to_json(
        lit("[1.0,2.5,-0.0,null]"),
        DataType::List(Box::new(DataType::Float64)),
    );
    let query = gql_return!(matching(node("n"),[]);
        numbers=gql_map(floats.clone(),gql_to_string),
        as_json=gql_to_string(floats),
        mixed=gql_to_string(gds::collections::dataframe::record(vec![
            lit("quote \"1.0\" and -0.0").alias("42.0"),
            lit(-10.0f64).alias("amount"),
            lit(0.05f64).alias("fraction"),
        ])),
        text=gql_to_string(lit("42.0")),
        negative_zero=gql_to_string(lit(-0.0f64)),
        flag=gql_to_string(lit(true))
    );
    let mut runner = Runner::new(Statement::new(query, graph()), None);
    runner.run()?;
    let frame = runner.results().unwrap();
    let numbers = frame
        .get_column("numbers")?
        .list()?
        .get_as_series(0)
        .unwrap();
    assert_eq!(
        numbers.str()?.iter().collect::<Vec<_>>(),
        [Some("1"), Some("2.5"), Some("0"), None]
    );
    for (name, expected) in [
        ("text", "42.0"),
        ("negative_zero", "0"),
        ("flag", "true"),
        ("as_json", "[1,2.5,0,null]"),
        (
            "mixed",
            r#"{"42.0":"quote \"1.0\" and -0.0","amount":-10,"fraction":0.05}"#,
        ),
    ] {
        assert_eq!(
            frame.get_column(name)?.str()?.get(0),
            Some(expected),
            "{name}"
        );
    }
    Ok(())
}

#[test]
fn flow_to_string_rejects_binary_inside_a_record() {
    use gds::collections::dataframe::record;
    let binary = lit(b"raw".as_slice()).alias("bytes");
    let query = gql_return!(matching(node("n"),[]); text=gql_to_string(record(vec![binary])));
    let mut runner = Runner::new(Statement::new(query, graph()), None);
    let error = runner.run().err().expect("binary has no JSON encoding");
    assert!(
        error.to_string().contains("toString cannot encode"),
        "{error}"
    );
}
