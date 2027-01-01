//! Native BaseFrame expressions checked against ref/gql/openCypher9.pdf.
//! Run every successful projection again from the serialized plan.
use gds::collections::dataset::{
    base_frame::{
        compute::{BindingOperation, Runner},
        gql_ir::AstNode,
        kg::KnowledgeGraph,
        statement::Statement,
    },
    dsl::functions::graph::{
        cypher, gql_at, gql_col, gql_in, gql_load, gql_map_literal, gql_slice, gql_var,
    },
};
use gds::dataframe::prelude::*;
use gds::{gql_return, gql_with};
use serde_json::{json, Value};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn execute(query: AstNode, rows: Value) -> Result<Runner> {
    let mut runner = Runner::program(
        [BindingOperation::json("rows", rows)],
        Statement::new(query, KnowledgeGraph::empty()?.sources()),
        None,
    )
    .with_provenance();
    runner.run()?;
    Ok(runner)
}

fn run(query: AstNode, rows: Value) -> Result<Runner> {
    let runner = execute(query, rows)?;
    let base = runner.base().unwrap();
    let reopened = GDSPlan::from_bytes(&base.path().plan().to_bytes()?)?.collect_frame()?;
    assert!(reopened.equals(base.dataframe()));
    Ok(runner)
}

fn row(name: &str) -> GDSExpr {
    gql_col("r", name)
}

fn input() -> AstNode {
    gql_load("rows", "r")
}

#[test]
fn in_matches_all_eight_rows_of_the_null_table() -> Result {
    // Page 23. A missing list is an additional control.
    let rows = json!([
        {"x":2, "xs":[1,2,3]}, {"x":2, "xs":[1,null,3]},
        {"x":2, "xs":[1,2,null]}, {"x":2, "xs":[1]},
        {"x":2, "xs":[]}, {"x":null, "xs":[1,2,3]},
        {"x":null, "xs":[1,null,3]}, {"x":null, "xs":[]},
        {"x":2, "xs":null}
    ]);
    let member = cypher::in_list(row("x"), row("xs"));
    let query = gql_return!(input();
        member = member.clone(),
        absent = member.clone().not(),
        flow = gql_in(row("x"),row("xs")),
    );
    let runner = run(query, rows.clone())?;
    let frame = runner.results().unwrap();
    let (t, f, u) = (Some(true), Some(false), None);
    let expected = [t, u, t, f, f, u, u, f, u];
    for (name, values) in [
        ("member", expected),
        ("absent", expected.map(|v| v.map(|b| !b))),
    ] {
        assert_eq!(
            frame.get_column(name)?.bool()?.iter().collect::<Vec<_>>(),
            values
        );
    }
    assert_eq!(frame.get_column("flow")?.bool()?.get(6), Some(true));
    assert_eq!(runner.trace_row(1)?["member"].bindings.len(), 2);
    let query = gql_return!(input().where_expr(member.not()); xs = row("xs"));
    let filtered = run(query, rows)?;
    assert_eq!(filtered.results().unwrap().height(), 3);
    Ok(())
}

#[test]
fn list_predicates_preserve_unknowns_until_a_decisive_match() -> Result {
    let query = gql_return!(input();
        some = cypher::any(row("xs"), |x| x.gt(lit(1i64))),
        every = cypher::all(row("xs"), |x| x.gt(lit(1i64))),
        none = cypher::none(row("xs"), |x| x.gt(lit(1i64))),
        one = cypher::single(row("xs"), |x| x.gt(lit(1i64))),
    );
    let runner = run(
        query,
        json!([
            {"xs":[2,null]}, {"xs":[1,null]}, {"xs":[2,2,null]},
            {"xs":[]}, {"xs":null}, {"xs":[1,2]}, {"xs":[2]}
        ]),
    )?;
    let (t, f, u) = (Some(true), Some(false), None);
    for (name, expected) in [
        ("some", [t, u, t, f, u, t, t]),
        ("every", [u, f, u, t, u, f, t]),
        ("none", [f, u, f, t, u, f, f]),
        ("one", [u, u, f, f, u, t, t]),
    ] {
        assert_eq!(
            runner
                .results()
                .unwrap()
                .get_column(name)?
                .bool()?
                .iter()
                .collect::<Vec<_>>(),
            expected,
            "{name}"
        );
    }
    Ok(())
}

#[test]
fn lists_follow_the_reference_indices_slices_and_stepped_range() -> Result {
    // Lists, tables 3–9. List functions, table 142.
    let query = gql_with!(input(); xs = cypher::range(lit(0i64),lit(10i64),None));
    let xs = gql_var("xs");
    let query = gql_return!(query;
        fourth = cypher::at(xs.clone(),lit(3i64)),
        back = cypher::at(xs.clone(),lit(-3i64)),
        outside = cypher::at(xs.clone(),lit(15i64)),
        first = cypher::slice(xs.clone(),Some(lit(0i64)),Some(lit(3i64))),
        middle = cypher::slice(xs.clone(),Some(lit(0i64)),Some(lit(-5i64))),
        suffix = cypher::slice(xs.clone(),Some(lit(-5i64)),None),
        prefix = cypher::slice(xs.clone(),None,Some(lit(4i64))),
        stepped = cypher::range(lit(2i64),lit(18i64),Some(lit(3i64))),
        before_zero = cypher::slice(xs.clone(),None,Some(lit(0i64))),
        fq_back = gql_at(xs.clone(),lit(-3i64)),
        fq_zero = gql_slice(xs,None,Some(0)),
    );
    let runner = run(query, json!([{"id":1}]))?;
    let f = runner.results().unwrap();
    for (name, expected) in [
        ("fourth", Some(3)),
        ("back", Some(8)),
        ("outside", None),
        ("fq_back", None),
    ] {
        assert_eq!(f.get_column(name)?.i64()?.get(0), expected, "{name}");
    }
    for (name, expected) in [
        ("first", vec![0, 1, 2]),
        ("middle", vec![0, 1, 2, 3, 4, 5]),
        ("suffix", vec![6, 7, 8, 9, 10]),
        ("prefix", vec![0, 1, 2, 3]),
        ("stepped", vec![2, 5, 8, 11, 14, 17]),
        ("before_zero", vec![]),
        ("fq_zero", (0..=10).collect()),
    ] {
        assert!(
            f.column(name)?
                .equals(&GDSSeries::from_list_i64(name, &[expected])),
            "{name}"
        );
    }
    Ok(())
}

#[test]
fn dynamic_bounds_preserve_nulls_empty_lists_and_order() -> Result {
    let query = gql_return!(input();
        item = cypher::at(row("xs"),row("i")),
        suffix = cypher::slice(row("xs"),Some(row("i")),None),
        prefix = cypher::slice(row("xs"),None,Some(row("i"))),
        reversed = cypher::reverse(row("xs")),
        n = cypher::list_size(row("xs")),
        letters = cypher::string_size(row("text")),
    );
    let runner = run(
        query,
        json!([
            {"xs":[1,null,3],"i":-1,"text":"é😀"},
            {"xs":[1,2,3],"i":-9,"text":""},
            {"xs":[1,2,3],"i":8},
            {"xs":[1,2,3],"i":null},
            {"xs":[],"i":0}, {"xs":null,"i":1}
        ]),
    )?;
    let f = runner.results().unwrap();
    for (name, expected) in [
        ("item", [Some(3), None, None, None, None, None]),
        ("n", [Some(3), Some(3), Some(3), Some(3), Some(0), None]),
        ("letters", [Some(2), Some(0), None, None, None, None]),
    ] {
        assert_eq!(
            f.get_column(name)?.i64()?.iter().collect::<Vec<_>>(),
            expected,
            "{name}"
        );
    }
    let list = |name: &str, i| -> Result<Option<Vec<Option<i64>>>> {
        Ok(f.column(name)?
            .get_list(i)
            .map(|s| s.series().i64().unwrap().iter().collect()))
    };
    assert_eq!(list("reversed", 0)?, Some(vec![Some(3), None, Some(1)]));
    assert_eq!(list("prefix", 0)?, Some(vec![Some(1), None]));
    assert_eq!(list("suffix", 0)?, Some(vec![Some(3)]));
    for name in ["prefix", "suffix"] {
        assert_eq!(list(name, 3)?, None);
        assert_eq!(list(name, 4)?, Some(vec![]));
        assert_eq!(list(name, 5)?, None);
    }
    assert_eq!(list("prefix", 1)?, Some(vec![]));
    assert_eq!(list("suffix", 2)?, Some(vec![]));
    assert_eq!(list("prefix", 2)?, list("suffix", 1)?);
    Ok(())
}

#[test]
fn ranges_keep_exact_endpoints_and_reject_invalid_positions() -> Result {
    let query = gql_return!(input();
        down = cypher::range(lit(5i64),lit(-1i64),Some(row("step"))),
        max = cypher::range(lit(i64::MAX-1),lit(i64::MAX),None),
        min = cypher::range(lit(0i64),lit(i64::MIN),Some(lit(i64::MIN))),
    );
    let runner = run(
        query,
        json!([{"step":-2},{"step":-4},{"step":1},{"step":null}]),
    )?;
    let f = runner.results().unwrap();
    assert!(f.column("down")?.get_list(3).is_none());
    assert!(f.head(3).column("down")?.equals(&GDSSeries::from_list_i64(
        "xs",
        &[vec![5, 3, 1, -1], vec![5, 1], vec![]]
    )));
    for (name, expected) in [("max", [i64::MAX - 1, i64::MAX]), ("min", [0, i64::MIN])] {
        assert!(f
            .column(name)?
            .get_list(0)
            .unwrap()
            .equals(&GDSSeries::from("xs", &expected[..])));
    }
    for invalid in [
        cypher::range(lit(1i64), lit(3i64), Some(lit(0i64))),
        cypher::range(lit(i64::MIN), lit(i64::MAX), None),
        cypher::range(lit(1.5f64), lit(3i64), None),
        cypher::at(row("xs"), lit(1.5f64)),
        cypher::slice(row("xs"), None, Some(lit("1"))),
        row("xs").reverse(),
    ] {
        let query = gql_return!(input(); invalid = invalid);
        assert!(execute(query, json!([{"xs":[1,2,3]}])).is_err());
    }
    Ok(())
}

#[test]
fn properties_of_a_map_keep_keys_and_support_dynamic_lookup() -> Result {
    let properties = gql_map_literal([("lemma", lit("run")), ("tag", lit("verb"))]);
    let query = gql_with!(input(); m = properties);
    let query = gql_return!(query;
        original = gql_var("m"),
        copy = cypher::properties(gql_var("m")),
        names = cypher::keys(gql_var("m")),
        selected = cypher::property(gql_var("m"),row("pick")),
        missing = cypher::property(gql_var("m"),lit("absent")),
    );
    let runner = run(
        query,
        json!([{"pick":"lemma"},{"pick":"tag"},{"pick":"unknown"}]),
    )?;
    let f = runner.results().unwrap();
    assert!(f.column("copy")?.equals(&f.column("original")?));
    assert_eq!(f.column("missing")?.null_count(), 3);
    assert_eq!(
        f.get_column("selected")?.str()?.iter().collect::<Vec<_>>(),
        [Some("run"), Some("verb"), None]
    );
    assert!(f
        .column("names")?
        .get_list(0)
        .unwrap()
        .equals(&GDSSeries::from("names", &["lemma", "tag"][..])));
    Ok(())
}

#[test]
fn null_arguments_are_distinct_from_omitted_bounds_and_empty_lists() -> Result {
    let xs = cypher::range(lit(1i64), lit(3i64), None);
    let query = gql_return!(input();
        h = cypher::head(lit(NULL)), t = cypher::tail(lit(NULL)), l = cypher::last(lit(NULL)),
        n = cypher::list_size(lit(NULL)), chars = cypher::string_size(lit(NULL)),
        k = cypher::keys(lit(NULL)), props = cypher::properties(lit(NULL)),
        at = cypher::at(xs.clone(),lit(NULL)),
        start = cypher::slice(xs.clone(),Some(lit(NULL)),None),
        end = cypher::slice(xs.clone(),None,Some(lit(NULL))),
        haystack = cypher::in_list(lit(2i64),lit(NULL)),
        needle = cypher::in_list(lit(NULL),xs.clone()),
        empty = cypher::in_list(lit(NULL),cypher::range(lit(2i64),lit(1i64),None)),
        full = cypher::slice(xs,Some(lit(0i64)),None),
    );
    let runner = run(query, json!([{"id":1}]))?;
    let f = runner.results().unwrap();
    for name in [
        "h", "t", "l", "n", "chars", "k", "props", "at", "start", "end", "haystack", "needle",
    ] {
        assert_eq!(f.column(name)?.null_count(), 1, "{name}");
    }
    assert_eq!(f.get_column("empty")?.bool()?.get(0), Some(false));
    assert_eq!(f.column("full")?.get_list(0).unwrap().len(), 3);
    Ok(())
}
