//! Native BaseFrame expressions checked against ref/gql/openCypher9.pdf.
//! Run every successful projection again from the serialized plan.
use gds::collections::dataset::{
    base_frame::{
        compute::{BindingOperation, Runner},
        gql_ir::{AstNode, OrderItem},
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

#[test]
fn boolean_text_and_numeric_scalars_preserve_nulls_and_types() -> Result {
    let query = gql_return!(input();
        flag = cypher::to_boolean(row("text")),
        same = cypher::to_boolean(row("flag")),
        missing = cypher::to_boolean(lit(NULL)),
        magnitude = cypher::abs(row("i")),
        radius = cypher::abs(row("f")),
        up = cypher::ceil(row("f")),
        down = cypher::floor(row("f")),
        integer = cypher::ceil(row("i")),
        absent = cypher::floor(lit(NULL)),
    );
    let runner = run(
        query,
        json!([
            {"text":"TRUE","flag":false,"i":-9007199254740993_i64,"f":-1.25},
            {"text":" FaLsE ","flag":true,"i":0,"f":0.1},
            {"text":"not a boolean","flag":null,"i":i64::MIN,"f":2.0},
            {"text":null,"flag":null,"i":null,"f":null}
        ]),
    )?;
    let frame = runner.results().unwrap();
    for (name, values) in [
        ("flag", [Some(true), Some(false), None, None]),
        ("same", [Some(false), Some(true), None, None]),
    ] {
        assert_eq!(
            frame.get_column(name)?.bool()?.iter().collect::<Vec<_>>(),
            values
        );
    }
    assert_eq!(frame.get_column("missing")?.bool()?.null_count(), 4);
    assert_eq!(frame.get_column("absent")?.f64()?.null_count(), 4);
    assert_eq!(
        frame
            .get_column("magnitude")?
            .i64()?
            .iter()
            .collect::<Vec<_>>(),
        [Some(9007199254740993_i64), Some(0), None, None]
    );
    assert_eq!(frame.get_column("integer")?.f64()?.get(1), Some(0.0));
    for (name, values) in [
        ("up", [Some(-1.0), Some(1.0), Some(2.0), None]),
        ("down", [Some(-2.0), Some(0.0), Some(2.0), None]),
        ("radius", [Some(1.25), Some(0.1), Some(2.0), None]),
    ] {
        assert_eq!(
            frame.get_column(name)?.f64()?.iter().collect::<Vec<_>>(),
            values
        );
    }
    let query = gql_return!(input().where_expr(cypher::to_boolean(row("s"))); s=row("s"));
    assert_eq!(
        run(query, json!([{"s":"true"},{"s":"0"},{"s":"false"}]))?
            .results()
            .unwrap()
            .height(),
        1
    );
    for expr in [
        cypher::to_boolean(lit(1i64)),
        cypher::ceil(lit("2")),
        cypher::floor(lit(false)),
        cypher::abs(lit("abc")),
    ] {
        assert!(execute(gql_return!(input(); bad = expr), json!([{"x":1}])).is_err());
    }
    Ok(())
}

mod statistics {
    use super::*;
    use gds::collections::dataset::base_frame::api::{
        AggregateItem, ExpressionItem, Percentile, Reducer,
    };

    fn measures(value: GDSExpr) -> Result<[AggregateItem; 4]> {
        Ok([
            Reducer::PercentileCont(Percentile::new(0.4)?).of(value.clone(), "p40"),
            Reducer::PercentileDisc(Percentile::new(0.5)?).of(value.clone(), "median"),
            Reducer::StDev.of(value.clone(), "sample"),
            Reducer::StDevP.of(value, "population"),
        ])
    }

    #[test]
    fn ages_match_opencypher_tables_134_to_137() -> Result {
        let query = input().aggregate([], measures(row("age"))?);
        let runner = run(
            query,
            json!([{"age":44},{"age":null},{"age":13},{"age":33}]),
        )?;
        let frame = runner.results().unwrap();
        assert_eq!(frame.get_column("median")?.i64()?.get(0), Some(33));
        for (col, expected) in [
            ("p40", 29.0),
            ("sample", 15.716233645501712),
            ("population", 12.832251036613439),
        ] {
            let actual = frame.get_column(col)?.f64()?.get(0).unwrap();
            assert!((actual - expected).abs() < 1e-12, "{col} = {actual}");
            assert_eq!(runner.trace_row(0)?[col].inputs.unwrap().len(), 4);
        }
        Ok(())
    }

    #[test]
    fn grouped_statistics_keep_exact_discrete_values_and_skip_nulls() -> Result {
        let query =
            input().with_aggregates([ExpressionItem::new(row("key"), "k")], measures(row("x"))?);
        let query = gql_return!(query; median=gql_var("median"), p40=gql_var("p40"),
            sample=gql_var("sample"), population=gql_var("population"));
        let runner = run(
            query,
            json!([
                {"key":"pair","x":20}, {"key":"empty","x":null}, {"key":"pair","x":10},
                {"key":"one","x":9007199254740993_i64},{"key":"pair","x":null}
            ]),
        )?;
        let frame = runner.results().unwrap();
        assert_eq!(
            frame
                .get_column("median")?
                .i64()?
                .iter()
                .collect::<Vec<_>>(),
            [Some(10), None, Some(9007199254740993_i64)]
        );
        assert_eq!(frame.get_column("p40")?.f64()?.get(0), Some(14.0));
        assert_eq!(frame.get_column("p40")?.f64()?.get(1), None);
        for name in ["sample", "population"] {
            assert_eq!(frame.get_column(name)?.f64()?.get(1), Some(0.0));
            assert_eq!(frame.get_column(name)?.f64()?.get(2), Some(0.0));
        }
        Ok(())
    }

    #[test]
    fn endpoints_empty_inputs_and_domain_checks() -> Result {
        let rows = json!([{"x":3.25},{"x":1.5},{"x":3.25}]);
        for p in [-0.1, 1.1, f64::NAN, f64::INFINITY] {
            assert!(Percentile::new(p).is_err());
        }
        for (p, expected) in [(0.0, 1.5), (1.0, 3.25)] {
            let p = Percentile::new(p)?;
            let query = input().aggregate(
                [],
                [
                    Reducer::PercentileCont(p).of(row("x"), "c"),
                    Reducer::PercentileDisc(p).of(row("x"), "d"),
                ],
            );
            let runner = run(query, rows.clone())?;
            for name in ["c", "d"] {
                assert_eq!(
                    runner.results().unwrap().get_column(name)?.f64()?.get(0),
                    Some(expected)
                );
            }
        }
        for query in [
            input()
                .where_expr(lit(false))
                .aggregate([], measures(row("x"))?),
            input().aggregate([], measures(lit(NULL))?),
        ] {
            let runner = run(query, rows.clone())?;
            let frame = runner.results().unwrap();
            assert_eq!(frame.height(), 1);
            for name in ["sample", "population"] {
                assert_eq!(frame.get_column(name)?.f64()?.get(0), Some(0.0));
            }
            for name in ["median", "p40"] {
                assert_eq!(frame.get_column(name)?.null_count(), 1);
            }
        }
        assert!(execute(
            input().aggregate([], measures(row("x"))?),
            json!([{"x":"2"}])
        )
        .is_err());
        Ok(())
    }
}

#[test]
fn projected_with_reads_siblings_together_and_keeps_record_lineage() -> Result {
    use gds::collections::dataset::dsl::functions::graph::gql_case;
    let rows = json!([{"x":2,"keep":true},{"x":7,"keep":false}]);
    let first = gql_with!(input(); discard=lit(99i64), x=row("x"), flag=row("keep"));
    let scoped = gql_with!(first; only x=gql_var("x")+lit(1i64),
        original=gql_var("x"), chosen=gql_case(gql_var("flag"),gql_var("x")).otherwise(lit(0i64)));
    let next = gql_with!(scoped.clone(); only chosen=gql_var("chosen"), old=gql_var("original"), new=gql_var("x"));
    let next = gql_with!(next; total=gql_var("old")+gql_var("new"));
    let query = gql_return!(next; chosen=gql_var("chosen"), old=gql_var("old"), new=gql_var("new"), total=gql_var("total"));
    let runner = run(query, rows.clone())?;
    let frame = runner.results().unwrap();
    for (name, expected) in [
        ("chosen", [2, 0]),
        ("old", [2, 7]),
        ("new", [3, 8]),
        ("total", [5, 15]),
    ] {
        assert_eq!(
            frame
                .get_column(name)?
                .i64()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            expected
        );
    }
    assert_eq!(runner.trace_row(0)?["chosen"].case_path, [Some(true)]);
    assert_eq!(runner.trace_row(1)?["chosen"].case_path, [Some(false)]);
    assert_eq!(
        runner.trace_row(1)?["new"].bindings[0].reference.property,
        "x"
    );
    for bad in [
        gql_return!(scoped.clone(); old=gql_var("discard")),
        gql_return!(scoped.clone(); old=gql_var("flag")),
        gql_return!(scoped; old=row("x")),
    ] {
        assert!(execute(bad, rows.clone()).is_err());
    }
    let kept = gql_with!(input(); only [r], value=row("x"));
    assert_eq!(
        run(gql_return!(kept; x=row("x")), rows)?
            .results()
            .unwrap()
            .height(),
        2
    );
    Ok(())
}

#[test]
fn with_distinct_groups_equal_nulls_without_losing_evidence() -> Result {
    let rows = json!([{"x":1},{"x":null},{"x":null},{"x":1},{"x":2}]);
    let projected = gql_with!(input(); only x=row("x"));
    let query = gql_return!(projected; x=gql_var("x"));
    assert_eq!(run(query, rows.clone())?.results().unwrap().height(), 5);
    let distinct = gql_with!(input(); distinct x=row("x"));
    let runner = run(gql_return!(distinct; x=gql_var("x")), rows)?;
    assert_eq!(
        runner
            .results()
            .unwrap()
            .get_column("x")?
            .i64()?
            .iter()
            .collect::<Vec<_>>(),
        [Some(1), None, Some(2)]
    );
    assert_eq!(runner.provenance()[1].rows().len(), 2);
    Ok(())
}

#[test]
fn order_by_places_nulls_per_key_and_preserves_ties() -> Result {
    let rows = json!([
        {"id":"a","bucket":1,"score":2},
        {"id":"b","bucket":null,"score":1},
        {"id":"c","bucket":1,"score":null},
        {"id":"d","bucket":1,"score":2},
        {"id":"e","bucket":null,"score":null},
        {"id":"f","bucket":1,"score":3}
    ]);
    let query = gql_return!(input(); id=row("id"), bucket=row("bucket"));
    let keys = [
        OrderItem::asc(gql_var("bucket")),
        OrderItem::desc(row("score")),
    ];
    for (query, expected) in [
        (
            query.clone().order_by_cypher(keys.clone()),
            ["c", "f", "a", "d", "e", "b"],
        ),
        (query.order_by(keys), ["b", "e", "f", "a", "d", "c"]),
    ] {
        let runner = run(query, rows.clone())?;
        let frame = runner.results().unwrap();
        assert_eq!(frame.column_names(), ["id", "bucket"]);
        assert_eq!(
            frame
                .get_column("id")?
                .str()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            expected
        );
    }
    Ok(())
}

#[test]
fn order_by_resolves_projected_and_omitted_names_together_once() -> Result {
    let rows = json!([
        {"x":1, "y":5}, {"x":2, "y":4}, {"x":3, "y":5}
    ]);
    let before = gql_with!(input(); prior=row("y"), x=row("x"));
    // The output x reuses the physical slot for prior. Its new value wins
    // over the incoming x, and the omitted prior still orders ties.
    let scoped = gql_with!(before; only x=lit(0i64)-gql_var("x"));
    let sorted = scoped.clone().order_by_cypher([
        OrderItem::desc(gql_var("prior")),
        OrderItem::asc(gql_var("x")),
    ]);
    let runner = run(gql_return!(sorted.clone(); x=gql_var("x")), rows.clone())?;
    assert_eq!(
        runner
            .results()
            .unwrap()
            .get_column("x")?
            .i64()?
            .no_null_iter()
            .collect::<Vec<_>>(),
        [-3, -1, -2]
    );
    assert_eq!(
        runner.trace_row(0)?["x"].bindings[0].reference.property,
        "x"
    );
    for bad in [
        gql_return!(sorted.clone(); stale=gql_var("prior")),
        gql_return!(sorted.order_by_cypher([OrderItem::asc(row("y"))]); x=gql_var("x")),
        gql_return!(scoped.limit(1).order_by_cypher([OrderItem::asc(gql_var("prior"))]); x=gql_var("x")),
        gql_return!(input(); r=row("x")).order_by_cypher([OrderItem::asc(row("y"))]),
        gql_return!(input(); x=row("x")).order_by_cypher([]),
    ] {
        assert!(execute(bad, rows.clone()).is_err());
    }
    Ok(())
}

#[test]
fn order_by_distinct_sees_only_the_key_and_moves_the_whole_group() -> Result {
    let rows = json!([{"x":1,"y":7},{"x":null,"y":8},{"x":2,"y":9},{"x":null,"y":10}]);
    let groups = gql_with!(input(); distinct x=row("x"));
    let ordered = groups
        .clone()
        .order_by_cypher([OrderItem::desc(gql_var("x"))]);
    let runner = run(gql_return!(ordered; x=gql_var("x")), rows.clone())?;
    assert_eq!(
        runner
            .results()
            .unwrap()
            .get_column("x")?
            .i64()?
            .iter()
            .collect::<Vec<_>>(),
        [None, Some(2), Some(1)]
    );
    assert_eq!(runner.provenance()[0].rows().len(), 2);
    let invalid = groups.order_by_cypher([OrderItem::asc(row("y"))]);
    assert!(execute(gql_return!(invalid; x=gql_var("x")), rows).is_err());
    Ok(())
}

mod grouped_expressions {
    use super::*;
    use gds::collections::dataset::{
        base_frame::api::{gql_count, gql_count_rows, ProjectionItem, Reducer},
        dsl::functions::graph::gql_case,
    };

    #[test]
    fn combined_reducers_use_independent_null_rules_and_nested_arithmetic() -> Result {
        let sum = Reducer::Sum.on(row("x"));
        let n = gql_count(row("x"));
        let mean = sum.clone() / n.clone();
        let query = gql_return!(input();
            mean=mean.clone(), avg=Reducer::Avg.on(row("x")),
            twice=sum.clone()+sum.clone(),
            adjusted=(sum.clone()+Reducer::Max.on(row("x"))) * (mean.clone()-lit(1.0f64)),
            guarded=sum.zip(n, |total, count| gql_case(count.clone().gt(lit(0u32)),total.true_div(count)).otherwise(lit(-1.0f64))),
            above=mean.map(|m| m.gt(lit(1.0f64)))
        );
        let runner = run(query.clone(), json!([{"x":1},{"x":null},{"x":2}]))?;
        let frame = runner.results().unwrap();
        for (column, value) in [
            ("mean", 1.5),
            ("avg", 1.0),
            ("adjusted", 2.5),
            ("guarded", 1.5),
        ] {
            assert_eq!(
                frame.get_column(column)?.f64()?.get(0),
                Some(value),
                "{column}"
            );
        }
        assert_eq!(frame.get_column("twice")?.i64()?.get(0), Some(6));
        assert_eq!(frame.get_column("above")?.bool()?.get(0), Some(true));
        assert_eq!(runner.trace_row(0)?["guarded"].case_path, [Some(true)]);
        assert_eq!(
            runner.provenance()[0].inputs["mean#2:Count"].null_count(),
            1
        );
        let runner = run(query, json!([{"x":null}]))?;
        assert_eq!(
            runner
                .results()
                .unwrap()
                .get_column("guarded")?
                .f64()?
                .get(0),
            Some(-1.0)
        );
        assert_eq!(runner.trace_row(0)?["guarded"].case_path, [Some(false)]);
        Ok(())
    }

    #[test]
    fn combined_reducers_respect_dynamic_names_and_each_inputs_lineage() -> Result {
        let rows = json!([{"x":1,"y":4},{"x":3,"y":5}]);
        let query = input().returning_projection([
            ProjectionItem::new(
                Reducer::Max.on(row("y")) - Reducer::Min.on(row("x")),
                "delta",
            ),
            ProjectionItem::new(gql_count_rows(), "delta#1:Max"),
        ]);
        let runner = run(query, rows)?;
        let frame = runner.results().unwrap();
        assert_eq!(frame.column_names(), ["delta", "delta#1:Max"]);
        assert_eq!(frame.get_column("delta")?.i64()?.get(0), Some(4));
        assert_eq!(frame.get_column("delta#1:Max")?.u32()?.get(0), Some(2));
        let trace = runner.trace_row(0)?;
        assert_eq!(trace["delta"].lineage.references.len(), 2);
        assert_eq!(trace["delta"].bindings.len(), 4);
        Ok(())
    }
}

#[test]
fn mixed_membership_keeps_types_unknowns_and_numeric_precision() -> Result {
    // openCypher TCK Comparison1. Converting both sides to f64 loses the
    // difference between the last two integer inputs.
    let rows = json!([
        {"x":1,"numbers":[1.0,2.5],"words":["1"]},
        {"x":2,"numbers":[2.5],"words":["2",null]},
        {"x":3,"numbers":[null,3.0],"words":[]},
        {"x":null,"numbers":[],"words":["x"]},
        {"x":9007199254740992_i64,"numbers":[9007199254740992.0],"words":[]},
        {"x":9007199254740993_i64,"numbers":[9007199254740992.0],"words":[]}
    ]);
    let member = cypher::in_list(row("x"), row("numbers"));
    let query = gql_return!(input();
        numeric=member.clone(),
        text=cypher::in_list(row("x"),row("words")),
        boolean=cypher::equals(row("x"),lit(true)),
        choices=cypher::in_values(row("x"),[lit("1"),lit(2i64),lit(NULL)]),
        empty=cypher::in_values(row("x"),[]),
        exact=cypher::equals(lit(9007199254740992.0f64),row("x")),
    );
    let runner = run(query, rows.clone())?;
    let frame = runner.results().unwrap();
    let (t, f, u) = (Some(true), Some(false), None);
    for (name, want) in [
        ("numeric", [t, f, t, f, t, f]),
        ("text", [f, u, f, u, f, f]),
        ("boolean", [f, f, f, u, f, f]),
        ("choices", [u, t, u, u, u, u]),
        ("empty", [f; 6]),
        ("exact", [f, f, f, u, t, f]),
    ] {
        assert_eq!(
            frame.get_column(name)?.bool()?.iter().collect::<Vec<_>>(),
            want,
            "{name}"
        );
    }
    assert_eq!(runner.trace_row(0)?["numeric"].bindings.len(), 2);
    let filtered = run(gql_return!(input().where_expr(member); x=row("x")), rows)?;
    assert_eq!(
        filtered
            .results()
            .unwrap()
            .get_column("x")?
            .i64()?
            .no_null_iter()
            .collect::<Vec<_>>(),
        [1, 3, 9007199254740992]
    );
    Ok(())
}

#[test]
fn equality_handles_nan_fractional_and_null_list_elements() -> Result {
    let rows = json!([
        {"a":[1,null],"b":[1,null]},
        {"a":[null,1],"b":[null,2]},
        {"a":[1],"b":[1,null]},
        {"a":[],"b":[]},
        {"a":null,"b":[]}
    ]);
    let query = gql_return!(input();
        same=cypher::equals(row("a"),row("b")),
        nan=cypher::equals(lit(f64::NAN),lit(f64::NAN)),
        zero=cypher::equals(lit(-0.0f64),lit(0i64)),
        fractional=cypher::equals(lit(-1i64),lit(-1.5f64)),
        same_text=cypher::equals(lit("1"),lit(1i64)),
        unknown=cypher::equals(lit(NULL),lit(NULL)),
        nested=cypher::in_values(row("a"),[row("b"),lit("unrelated")])
    );
    let frame = run(query, rows)?.results().unwrap().clone();
    for column in ["same", "nested"] {
        assert_eq!(
            frame.get_column(column)?.bool()?.iter().collect::<Vec<_>>(),
            [None, Some(false), Some(false), Some(true), None]
        );
    }
    for (name, want) in [
        ("nan", Some(false)),
        ("zero", Some(true)),
        ("fractional", Some(false)),
        ("same_text", Some(false)),
        ("unknown", None),
    ] {
        assert_eq!(frame.get_column(name)?.bool()?.get(0), want, "{name}");
    }
    Ok(())
}

#[test]
fn entity_keys_keep_present_properties_and_omit_graph_metadata() -> Result {
    use gds::collections::{
        dataframe::{
            pl::{NamedFrom, Series},
            GDSDataFrame,
        },
        dataset::{base_frame::gql_ir::EntityField, dsl::functions::graph::*},
    };
    let nodes = tbl_def!((id:["a","b","c"]), (label:["Item","Item","Item"]),
        (name:["alpha","beta","gamma"]), (keys:["mine","yours","ours"]), (_private:["x","y","z"]))?;
    let mut data = nodes.dataframe().clone();
    data.with_column(Series::new("score".into(), [Some(0i64), None, Some(2)]).into())?;
    let links = tbl_def!((id:["ab","bc"]), (source:["a","b"]), (target:["b","c"]),
        (kind:["USES","USES"]), (weight:i64=>[1,2]))?;
    let graph = KnowledgeGraph::new(GDSDataFrame::new(data), links)?;
    let walk =
        matching(node("n"), []).optional_path("p", node("n"), [outgoing("r", node("b")).fixed()]);
    let query = gql_return!(walk.clone();
        id=gql_id("n"),
        direct=cypher::keys("n"),
        via_record=cypher::keys(cypher::properties("n")),
        raw=gql_col("n","keys"),
        edge=gql_keys("r"),
        mapped=cypher::keys(gql_map_literal([("score",gql_col("n","score"))]))
    )
    .order_by_cypher([OrderItem::asc(gql_var("id"))]);
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run()?;
    let frame = runner.results().unwrap();
    let strings = |key: &str, i: usize| -> Result<Vec<String>> {
        let value = frame.get_column(key)?.list()?.get_as_series(i).unwrap();
        Ok(value.str()?.no_null_iter().map(str::to_owned).collect())
    };
    assert_eq!(strings("direct", 0)?, ["name", "keys", "score"]);
    assert_eq!(strings("direct", 1)?, ["name", "keys"]);
    assert_eq!(strings("mapped", 1)?, ["score"]);
    assert!(frame.column("direct")?.equals(&frame.column("via_record")?));
    assert_eq!(frame.get_column("raw")?.str()?.get(0), Some("mine"));
    assert_eq!(strings("edge", 0)?, ["weight"]);
    assert_eq!(frame.get_column("edge")?.null_count(), 1);
    let trace = runner.trace_row(0)?;
    for (name, kind) in [("direct", "n"), ("edge", "r")] {
        let input = &trace[name].bindings[0];
        assert_eq!(input.reference.entity, Some(EntityField::Keys));
        assert_eq!(input.reference.alias, kind);
        assert!(input.value.equals_missing(&trace[name].value));
    }
    let base = runner.base().unwrap();
    assert!(GDSPlan::from_bytes(&base.path().plan().to_bytes()?)?
        .collect_frame()?
        .equals(frame));

    // WITH has closed the incoming graph scope. Read the projected
    // records without looking up their original Node or Link names.
    let projected = gql_with!(walk.clone(); only id=gql_id("n"),
        props=cypher::properties("n"), edge=cypher::properties("r"));
    let query = gql_return!(projected; id=gql_var("id"),
        direct=cypher::keys(gql_var("props")), edge=cypher::keys(gql_var("edge")))
    .order_by_cypher([OrderItem::asc(gql_var("id"))]);
    let projected = Statement::new(query, graph.sources()).run_base(None, None)?;
    for name in ["direct", "edge"] {
        assert!(projected
            .dataframe()
            .column(name)?
            .equals(&frame.column(name)?));
    }
    assert!(GDSPlan::from_bytes(&projected.path().plan().to_bytes()?)?
        .collect_frame()?
        .equals(projected.dataframe()));
    let query = gql_with!(walk; only names=cypher::keys("n"))
        .where_expr(cypher::in_list(lit("score"), gql_var("names")));
    let frame = Statement::new(gql_return!(query; names=gql_var("names")), graph.sources())
        .run(None, None)?;
    assert_eq!(frame.height(), 2);
    Ok(())
}

#[test]
fn keys_distinguish_bare_entities_and_unbound_or_non_graph_names() -> Result {
    use gds::collections::dataset::dsl::functions::graph::*;
    let nodes = tbl_def!((id:["a","b"]), (label:["Item","Item"]))?;
    let links = tbl_def!((id:["ab"]), (source:["a"]), (target:["b"]), (kind:["USES"]))?;
    let graph = KnowledgeGraph::new(nodes, links)?;
    let walk = matching(node("a"), [outgoing("r", node("b"))]);
    let query = gql_return!(walk.clone(); names=gql_keys("a"), edge=cypher::keys("r"));
    let base = Statement::new(query, graph.sources()).run_base(None, None)?;
    for name in ["names", "edge"] {
        assert!(base
            .dataframe()
            .column(name)?
            .get_list(0)
            .unwrap()
            .is_empty());
    }
    let scoped = gql_with!(walk; only id=gql_id("a"));
    assert!(
        Statement::new(gql_return!(scoped; invalid=gql_keys("a")), graph.sources())
            .run(None, None)
            .is_err()
    );
    assert!(execute(
        gql_return!(input(); invalid=cypher::keys("r")),
        json!([{"id":"n"}])
    )
    .is_err());
    Ok(())
}

#[test]
fn equality_compares_map_keys_before_values_and_keeps_unknowns() -> Result {
    let rows = json!([{"x":1,"y":1},{"x":null,"y":1},{"x":null,"y":null},{"x":2,"y":3}]);
    let left = gql_map_literal([("x", row("x")), ("flag", lit(3i64))]);
    let reordered = gql_map_literal([("flag", lit(3i64)), ("x", row("y"))]);
    let changed = gql_map_literal([("flag", lit(4i64)), ("x", row("y"))]);
    let different_key = gql_map_literal([("y", row("y")), ("flag", lit(3i64))]);
    let query = gql_return!(input();
        same=cypher::equals(left.clone(),reordered),
        mismatch=cypher::equals(left.clone(),changed),
        shifted=cypher::equals(left.clone(),different_key),
        names=cypher::keys(left),
    );
    let runner = run(query, rows)?;
    let frame = runner.results().unwrap();
    assert_eq!(
        frame.get_column("same")?.bool()?.iter().collect::<Vec<_>>(),
        [Some(true), None, None, Some(false)]
    );
    for name in ["mismatch", "shifted"] {
        assert_eq!(
            frame.get_column(name)?.bool()?.iter().collect::<Vec<_>>(),
            [Some(false); 4]
        );
    }
    assert_eq!(frame.column("names")?.get_list(2).unwrap().len(), 2);
    assert_eq!(runner.trace_row(1)?["same"].bindings.len(), 2);
    Ok(())
}

#[test]
fn record_equality_and_keys_preserve_null_records() -> Result {
    let rows = json!([
        {"a":{"x":1,"y":"cat"},"b":{"x":1,"y":"cat"}},
        {"a":{"x":null,"y":"cat"},"b":{"x":1,"y":"cat"}},
        {"a":{"x":null,"y":"cat"},"b":{"x":null,"y":"dog"}},
        {"a":null,"b":null}
    ]);
    let query =
        gql_return!(input(); same=cypher::equals(row("a"),row("b")),names=cypher::keys(row("a")));
    let runner = run(query, rows)?;
    let frame = runner.results().unwrap();
    assert_eq!(
        frame.get_column("same")?.bool()?.iter().collect::<Vec<_>>(),
        [Some(true), None, Some(false), None]
    );
    let names = frame.get_column("names")?;
    assert_eq!(names.list()?.get_as_series(0).unwrap().len(), 2);
    assert_eq!(names.list()?.get_as_series(1).unwrap().len(), 1);
    assert!(names.list()?.get_as_series(3).is_none());
    Ok(())
}

#[test]
fn simple_case_uses_first_equal_value_and_traces_each_comparison() -> Result {
    use gds::collections::dataframe::pl::DataType;
    // openCypher 9 Table 21, plus an omitted ELSE and a duplicate candidate.
    let rows = json!([{"eyes":"brown"},{"eyes":"blue"},{"eyes":"green"},
        {"eyes":"brown"},{"eyes":"blue"},{"eyes":null}]);
    let colors = || {
        cypher::case(row("eyes"))
            .when(lit("blue"), lit(1i64))
            .when(lit("brown"), lit(2i64))
    };
    let query = gql_return!(input();
        result=colors().otherwise(lit(3i64)),
        first=colors().when(lit("blue"),lit(9i64)).when(lit(NULL),lit(4i64)).end()
    );
    let runner = run(query, rows)?;
    let frame = runner.results().unwrap();
    assert_eq!(
        frame
            .get_column("result")?
            .cast(&DataType::Int64)?
            .i64()?
            .no_null_iter()
            .collect::<Vec<_>>(),
        [2, 1, 3, 2, 1, 3]
    );
    assert_eq!(
        frame
            .get_column("first")?
            .cast(&DataType::Int64)?
            .i64()?
            .iter()
            .collect::<Vec<_>>(),
        [Some(2), Some(1), None, Some(2), Some(1), None]
    );
    assert_eq!(
        runner.trace_row(0)?["result"].case_path,
        [Some(false), Some(true)]
    );
    assert_eq!(runner.trace_row(1)?["result"].case_path, [Some(true)]);
    assert_eq!(runner.trace_row(5)?["result"].case_path, [None, None]);
    Ok(())
}

#[test]
fn simple_case_compares_values_while_searched_case_tests_predicates() -> Result {
    // openCypher 9 Tables 23 and 24. Testing a null needs a predicate.
    use gds::collections::dataset::dsl::functions::graph::gql_case;
    let rows = json!([{"age":38},{"age":25},{"age":53},{"age":null},{"age":41}]);
    let age = row("age");
    let earlier = age.clone() - lit(10i64);
    let query = gql_return!(input();
        simple=cypher::case(age.clone()).when(age.clone().is_null(),lit(-1i64)).otherwise(earlier.clone()),
        searched=gql_case(age.clone().is_null(),lit(-1i64)).otherwise(earlier),
        mixed=cypher::case(age).when(lit("25"),lit("text")).when(lit(25.0f64),lit("number")).end()
    );
    let runner = run(query, rows)?;
    let frame = runner.results().unwrap();
    assert_eq!(
        frame
            .get_column("simple")?
            .i64()?
            .iter()
            .collect::<Vec<_>>(),
        [Some(28), Some(15), Some(43), None, Some(31)]
    );
    assert_eq!(
        frame
            .get_column("searched")?
            .i64()?
            .no_null_iter()
            .collect::<Vec<_>>(),
        [28, 15, 43, -1, 31]
    );
    assert_eq!(frame.get_column("mixed")?.str()?.get(1), Some("number"));
    Ok(())
}

#[test]
fn conditional_outputs_keep_one_column_type_and_guard_unused_casts() -> Result {
    use gds::collections::{
        dataframe::coalesce,
        dataset::dsl::functions::graph::{gql_case, gql_to_integer, gql_to_string},
    };
    let x = row("x");
    let pick = cypher::case(x.clone()).when(lit(7i64), x.clone());
    let query = gql_return!(input();
        mixed=pick.otherwise(lit("unknown")),
        searched=gql_case(x.clone().is_null(),lit("unknown")).otherwise(x.clone()),
        fallback=coalesce(&[x.clone(),lit("unknown")]),
        display=coalesce(&[gql_to_string(x.clone()),lit("unknown")]),
        adjusted=coalesce(&[x.clone(),lit(0i64)])+lit(1i64),
        parsed=cypher::case(x.clone()).when(lit(7i64),x).otherwise(gql_to_integer(row("s")))
    );
    let runner = run(query.clone(), json!([{"x":7,"s":"bad"},{"x":null,"s":"8"}]))?;
    let frame = runner.results().unwrap();
    for name in ["mixed", "searched", "fallback", "display"] {
        assert_eq!(
            frame
                .get_column(name)?
                .str()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            ["7", "unknown"]
        );
    }
    assert_eq!(
        frame
            .get_column("adjusted")?
            .i64()?
            .no_null_iter()
            .collect::<Vec<_>>(),
        [8, 1]
    );
    assert_eq!(
        frame
            .get_column("parsed")?
            .i64()?
            .no_null_iter()
            .collect::<Vec<_>>(),
        [7, 8]
    );
    assert!(execute(query, json!([{"x":7,"s":"8"},{"x":null,"s":"bad"}])).is_err());
    Ok(())
}

#[test]
fn cypher_number_conversions_return_null_on_bad_text_and_preserve_integer_precision() -> Result {
    use gds::collections::dataset::dsl::functions::graph::{gql_to_float, gql_to_integer};
    let rows = json!([
        {"s":"42","n":9007199254740993_i64,"f":82.9},
        {"s":"11.5","n":2,"f":-2.9},
        {"s":"not a number","n":null,"f":null},
        {"s":"","n":0,"f":0.0},
        {"s":" -2.9 ","n":1,"f":2.0},
        {"s":null,"n":1,"f":1.0}
    ]);
    let query = gql_return!(input();
        integer=cypher::to_integer(row("s")),
        number=cypher::to_float(row("s")),
        exact=cypher::to_integer(row("n")),
        larger=cypher::to_float(row("n")),
        truncated=cypher::to_integer(row("f")),
        same=cypher::to_float(row("f")),
        absent=cypher::to_integer(lit(NULL)),
        missing=cypher::to_float(lit(NULL))
    );
    let runner = run(query, rows.clone())?;
    let frame = runner.results().unwrap();
    assert_eq!(
        frame
            .get_column("integer")?
            .i64()?
            .iter()
            .collect::<Vec<_>>(),
        [Some(42), Some(11), None, None, Some(-2), None]
    );
    assert_eq!(
        frame
            .get_column("number")?
            .f64()?
            .iter()
            .collect::<Vec<_>>(),
        [Some(42.0), Some(11.5), None, None, Some(-2.9), None]
    );
    assert_eq!(
        frame.get_column("exact")?.i64()?.get(0),
        Some(9007199254740993_i64)
    );
    assert_eq!(frame.get_column("larger")?.f64()?.get(1), Some(2.0));
    assert_eq!(
        frame
            .get_column("truncated")?
            .i64()?
            .iter()
            .collect::<Vec<_>>(),
        [Some(82), Some(-2), None, Some(0), Some(2), Some(1)]
    );
    assert_eq!(frame.get_column("same")?.f64()?.get(0), Some(82.9));
    assert_eq!(frame.get_column("absent")?.i64()?.null_count(), 6);
    assert_eq!(frame.get_column("missing")?.f64()?.null_count(), 6);
    assert_eq!(runner.trace_row(2)?["integer"].bindings.len(), 1);
    for strict in [gql_to_integer(row("s")), gql_to_float(row("s"))] {
        assert!(execute(gql_return!(input();strict=strict), rows.clone()).is_err());
    }
    Ok(())
}

#[test]
fn cypher_number_parsing_inside_lists_and_filters() -> Result {
    use gds::collections::dataset::dsl::functions::graph::gql_map;
    let rows = json!([{"xs":["2","2.9","foo"],"s":"9007199254740993.9"},
        {"xs":["-.5",null,"3e2"],"s":"9223372036854775808"},
        {"xs":[],"s":"invalid"}]);
    let query = gql_return!(input();
        ints=gql_map(row("xs"),cypher::to_integer),
        floats=gql_map(row("xs"),cypher::to_float)
    );
    let runner = run(query, rows.clone())?;
    let frame = runner.results().unwrap();
    let ints = frame.get_column("ints")?;
    for (i, expected) in [[Some(2), Some(2), None], [Some(0), None, Some(300)]]
        .into_iter()
        .enumerate()
    {
        assert_eq!(
            ints.list()?
                .get_as_series(i)
                .unwrap()
                .i64()?
                .iter()
                .collect::<Vec<_>>(),
            expected
        );
    }
    assert_eq!(
        frame
            .get_column("floats")?
            .list()?
            .get_as_series(0)
            .unwrap()
            .f64()?
            .iter()
            .collect::<Vec<_>>(),
        [Some(2.0), Some(2.9), None]
    );
    let number = cypher::to_integer(row("s"));
    let filtered = run(
        gql_return!(input().where_expr(number.clone().is_not_null()); value=number),
        rows.clone(),
    )?;
    assert_eq!(
        filtered
            .results()
            .unwrap()
            .get_column("value")?
            .i64()?
            .no_null_iter()
            .collect::<Vec<_>>(),
        [9007199254740993_i64]
    );
    for bad in [
        cypher::to_integer(row("xs")),
        cypher::to_float(row("xs")),
        cypher::to_integer(lit(true)),
    ] {
        assert!(execute(gql_return!(input();bad=bad), rows.clone()).is_err());
    }
    Ok(())
}

#[test]
fn substring_left_and_right_count_unicode_scalars_and_replay() -> Result {
    // openCypher 9 Table 175 and TCK String1, plus non-BMP and combining text.
    let rows = json!([
        {"s":"hello","i":1,"n":3},
        {"s":"a😀b","i":1,"n":1},
        {"s":"e\u{301}x","i":1,"n":2},
        {"s":"水","i":9,"n":8},
        {"s":"","i":0,"n":1},
        {"s":null,"i":null,"n":-1}
    ]);
    let query = gql_return!(input();
        piece=cypher::substring(row("s"),row("i"),Some(row("n"))),
        rest=cypher::substring(row("s"),lit(2i64),None),
        left=cypher::left(row("s"),row("n")),
        right=cypher::right(row("s"),row("n")),
        empty=cypher::substring(row("s"),lit(0i64),Some(lit(0i64))),
        full=cypher::substring(row("s"),lit(0i64),Some(cypher::string_size(row("s")))),
        tck=cypher::substring(lit("0123456789"),lit(1i64),None)
    );
    let runner = run(query, rows)?;
    let frame = runner.results().unwrap();
    for (name, want) in [
        ("piece", ["ell", "😀", "\u{301}x", "", ""]),
        ("rest", ["llo", "b", "x", "", ""]),
        ("left", ["hel", "a", "e\u{301}", "水", ""]),
        ("right", ["llo", "b", "\u{301}x", "水", ""]),
        ("empty", [""; 5]),
        ("full", ["hello", "a😀b", "e\u{301}x", "水", ""]),
    ] {
        let col = frame.get_column(name)?;
        assert_eq!(
            col.str()?.iter().collect::<Vec<_>>(),
            want.into_iter().map(Some).chain([None]).collect::<Vec<_>>(),
            "{name}"
        );
    }
    assert_eq!(frame.get_column("tck")?.str()?.get(0), Some("123456789"));
    assert_eq!(runner.trace_row(1)?["piece"].bindings.len(), 3);
    Ok(())
}

#[test]
fn cypher_checks_bounds_only_for_present_text() -> Result {
    let query = gql_return!(input();
        missing=cypher::substring(lit(NULL),lit(NULL),Some(lit(NULL))),
        start=cypher::substring(lit(NULL),lit(-1i64),None),
        left=cypher::left(lit(NULL),lit(NULL)),
        right=cypher::right(lit(NULL),lit(-1i64))
    );
    let rows = json!([{"s":"abc"}]);
    let runner = run(query, rows.clone())?;
    for name in ["missing", "start", "left", "right"] {
        assert_eq!(runner.results().unwrap().column(name)?.null_count(), 1);
    }
    for bound in [lit(-1i64), lit(NULL), lit(1.5f64), lit("1"), lit(true)] {
        for expr in [
            cypher::substring(row("s"), bound.clone(), None),
            cypher::substring(row("s"), lit(0i64), Some(bound.clone())),
            cypher::left(row("s"), bound.clone()),
            cypher::right(row("s"), bound.clone()),
        ] {
            assert!(execute(gql_return!(input();bad=expr), rows.clone()).is_err());
        }
    }
    for expr in [
        cypher::left(row("s"), lit(0i64)),
        cypher::right(row("s"), lit(0i64)),
        cypher::substring(lit(1i64), lit(0i64), None),
    ] {
        assert!(execute(gql_return!(input();bad=expr), rows.clone()).is_err());
    }
    Ok(())
}

#[test]
fn flow_substring_uses_signed_utf16_bounds_and_rejects_split_pairs() -> Result {
    use gds::collections::dataset::dsl::functions::graph::{gql_substring, gql_substring_expr};
    let rows = json!([
        {"s":"hello","i":1,"n":3},
        {"s":"a😀b","i":1,"n":2},
        {"s":"birds","i":4,"n":-2},
        {"s":"birds","i":-2,"n":4},
        {"s":"a😀b","i":2,"n":0},
        {"s":null,"i":null,"n":null}
    ]);
    let query = gql_return!(input();
        piece=gql_substring_expr(row("s"),row("i"),Some(row("n"))),
        suffix=gql_substring(row("s"),3,None),
        face=gql_substring(lit("a😀b"),1,Some(2)),
        reversed=gql_substring(lit("a😀b"),3,Some(-2)),
        long=gql_substring(lit("a😀b"),1,Some(i64::MAX))
    );
    let runner = run(query, rows)?;
    let frame = runner.results().unwrap();
    assert_eq!(
        frame.get_column("piece")?.str()?.iter().collect::<Vec<_>>(),
        [
            Some("ell"),
            Some("😀"),
            Some("rd"),
            Some("bi"),
            Some(""),
            None
        ]
    );
    assert_eq!(frame.get_column("suffix")?.str()?.get(1), Some("b"));
    for name in ["face", "reversed"] {
        assert_eq!(frame.get_column(name)?.str()?.get(0), Some("😀"));
    }
    assert_eq!(frame.get_column("long")?.str()?.get(0), Some("😀b"));
    assert_eq!(runner.trace_row(1)?["piece"].bindings.len(), 3);
    for expr in [
        gql_substring(row("s"), 1, Some(1)),
        gql_substring(row("s"), 2, None),
    ] {
        let err = execute(gql_return!(input();bad=expr), json!([{"s":"a😀b"}]))
            .err()
            .unwrap();
        assert!(err.to_string().contains("surrogate"), "{err}");
    }
    for expr in [
        gql_substring_expr(row("s"), lit(NULL), None),
        gql_substring_expr(row("s"), lit(0i64), Some(lit(NULL))),
        gql_substring_expr(row("s"), lit(0.5f64), None),
    ] {
        assert!(execute(gql_return!(input();bad=expr), json!([{"s":"abc"}])).is_err());
    }
    Ok(())
}

#[test]
fn string_bounds_follow_where_with_and_conditional_scope() -> Result {
    use gds::collections::{
        dataframe::coalesce,
        dataset::dsl::functions::graph::{gql_case, gql_substring},
    };
    let rows = json!([{"s":"a😀b","n":-1,"safe":"kept"},{"s":"bird","n":2,"safe":null}]);
    let part = cypher::substring(row("s"), lit(1i64), Some(row("n")));
    let choice = gql_case(row("safe").is_not_null(), row("safe")).otherwise(part.clone());
    let query = gql_with!(input(); only piece=choice, fallback=coalesce(&[row("safe"),part.clone()]),
        flow=gql_case(row("safe").is_not_null(),row("safe")).otherwise(gql_substring(row("s"),1,Some(1))));
    let query =
        gql_return!(query;piece=gql_var("piece"),fallback=gql_var("fallback"),flow=gql_var("flow"));
    let runner = run(query, rows.clone())?;
    for name in ["piece", "fallback", "flow"] {
        let col = runner.results().unwrap().get_column(name)?;
        assert_eq!(col.str()?.get(0), Some("kept"));
        assert_eq!(
            col.str()?.get(1),
            Some(if name == "flow" { "i" } else { "ir" })
        );
    }
    assert_eq!(runner.trace_row(0)?["piece"].case_path, [Some(true)]);
    assert_eq!(runner.trace_row(1)?["piece"].case_path, [Some(false)]);
    let query = gql_return!(input().where_expr(cypher::right(row("s"),lit(1i64)).eq(lit("d")));piece=part.clone());
    let filtered = run(query, rows.clone())?;
    assert_eq!(
        filtered
            .results()
            .unwrap()
            .get_column("piece")?
            .str()?
            .get(0),
        Some("ir")
    );
    assert!(execute(gql_return!(input();bad=part), rows).is_err());
    Ok(())
}

#[test]
fn substring_handles_null_columns_and_nested_when_predicates() -> Result {
    use gds::collections::dataset::dsl::functions::graph::gql_case;
    let rows = json!([{"s":"a","n":-1,"missing":null},{"s":"bird","n":2,"missing":null}]);
    let slice = cypher::substring(row("s"), lit(0i64), Some(row("n")));
    let query = gql_return!(input();
        label=gql_case(row("n").lt(lit(0i64)),lit("skip"))
            .when(slice.clone().eq(lit("bi")),slice).end(),
        missing=cypher::substring(row("missing"),row("n"),None),
        edge=cypher::left(row("missing"),row("n"))
    );
    let runner = run(query, rows)?;
    let frame = runner.results().unwrap();
    assert_eq!(
        frame.get_column("label")?.str()?.iter().collect::<Vec<_>>(),
        [Some("skip"), Some("bi")]
    );
    assert_eq!(runner.trace_row(0)?["label"].case_path, [Some(true)]);
    assert_eq!(
        runner.trace_row(1)?["label"].case_path,
        [Some(false), Some(true)]
    );
    for name in ["missing", "edge"] {
        assert_eq!(frame.column(name)?.null_count(), 2);
    }
    Ok(())
}

#[test]
fn flow_substring_checks_only_reached_predicates_and_coalesce_inputs() -> Result {
    use gds::collections::{
        dataframe::coalesce,
        dataset::dsl::functions::graph::{gql_case, gql_substring},
    };
    let rows = json!([{"s":"a😀b","keep":"ok"},{"s":"bird","keep":null}]);
    let face = gql_substring(row("s"), 1, Some(1));
    let suffix = gql_substring(row("s"), 2, None);
    let query = gql_return!(input();
        choice=gql_case(row("keep").is_not_null(),row("keep"))
            .when(face.clone().eq(lit("i")),suffix.clone()).end(),
        later=coalesce(&[row("keep"),suffix,face])
    );
    let runner = run(query.clone(), rows)?;
    for name in ["choice", "later"] {
        assert_eq!(
            runner
                .results()
                .unwrap()
                .get_column(name)?
                .str()?
                .iter()
                .collect::<Vec<_>>(),
            [Some("ok"), Some("rd")]
        );
    }
    let error = execute(
        query,
        json!([{"s":"a😀b","keep":null},{"s":"bird","keep":"ok"}]),
    )
    .err()
    .unwrap();
    assert!(error.to_string().contains("surrogate"), "{error}");
    Ok(())
}

#[test]
fn substrings_broadcast_scalars_and_keep_list_element_scope() -> Result {
    use gds::collections::dataset::dsl::functions::graph::{gql_map, gql_substring_expr};
    let rows = json!([{"words":["a😀b","bird",null],"i":1},{"words":[],"i":3}]);
    let query = gql_return!(input();
        letters=gql_map(row("words"),|word|cypher::substring(word,lit(1i64),Some(lit(1i64)))),
        scalar=cypher::substring(lit("water"),row("i"),Some(lit(1i64))),
        suffix=gql_substring_expr(lit("a😀b"),row("i"),None)
    );
    let runner = run(query, rows)?;
    let frame = runner.results().unwrap();
    let letters = frame.get_column("letters")?;
    assert_eq!(
        letters
            .list()?
            .get_as_series(0)
            .unwrap()
            .str()?
            .iter()
            .collect::<Vec<_>>(),
        [Some("😀"), Some("i"), None]
    );
    assert_eq!(letters.list()?.get_as_series(1).unwrap().len(), 0);
    assert_eq!(
        frame
            .get_column("scalar")?
            .str()?
            .iter()
            .collect::<Vec<_>>(),
        [Some("a"), Some("e")]
    );
    assert_eq!(
        frame
            .get_column("suffix")?
            .str()?
            .iter()
            .collect::<Vec<_>>(),
        [Some("😀b"), Some("b")]
    );
    Ok(())
}

#[test]
fn string_helpers_preserve_whitespace_direction_case_and_graphemes() -> Result {
    let rows = json!([{"s":" \tHello \n","word":"raksO"},{"s":" É ","word":"e\u{301}😀"},{"s":null,"word":null}]);
    let query = gql_return!(input();
        left=cypher::ltrim(row("s")),
        right=cypher::rtrim(row("s")),
        upper=cypher::to_upper(cypher::trim(row("s"))),
        lower=cypher::to_lower(cypher::trim(row("s"))),
        reversed=cypher::string_reverse(row("word")),
        original=cypher::to_string(row("word")),
        truth=cypher::to_string(lit(true)),
        decimal=cypher::to_string(lit(11.5f64)),
        missing=cypher::string_reverse(lit(NULL))
    );
    let runner = run(query, rows)?;
    let frame = runner.results().unwrap();
    for (name, a, b) in [
        ("left", "Hello \n", "É "),
        ("right", " \tHello", " É"),
        ("upper", "HELLO", "É"),
        ("lower", "hello", "é"),
        ("reversed", "Oskar", "😀e\u{301}"),
        ("original", "raksO", "e\u{301}😀"),
    ] {
        assert_eq!(
            frame.get_column(name)?.str()?.iter().collect::<Vec<_>>(),
            [Some(a), Some(b), None],
            "{name}"
        );
    }
    assert_eq!(frame.get_column("truth")?.str()?.get(0), Some("true"));
    assert_eq!(frame.get_column("decimal")?.str()?.get(0), Some("11.5"));
    assert_eq!(frame.column("missing")?.null_count(), 3);
    Ok(())
}

#[test]
fn cypher_replace_and_split_use_literal_inputs_on_each_row() -> Result {
    use gds::collections::dataset::dsl::functions::graph::gql_replace;
    let rows = json!([
        {"s":"hello","find":"l","sub":"w"},
        {"s":"a.b.c","find":".","sub":"$1"},
        {"s":"one1two","find":"1","sub":" "},
        {"s":"😀a","find":"","sub":"-"},
        {"s":"stay","find":"x","sub":"no"},
        {"s":"null","find":null,"sub":"no"},
        {"s":"null","find":"u","sub":null},
        {"s":null,"find":"x","sub":"y"}
    ]);
    let query = gql_return!(input();
        changed=cypher::replace(row("s"),row("find"),row("sub")),
        parts=cypher::split(row("s"),row("find")),
        fixed=cypher::replace(row("s"),lit("."),lit("X")),
        regex=gql_replace(row("s"),lit("."),lit("X")),
        broadcast=cypher::replace(lit("a.b.c"),row("find"),lit("X")),
        missing=cypher::replace(row("s"),lit(NULL),lit("x")),
        absent=cypher::split(row("s"),lit(NULL))
    );
    let runner = run(query, rows)?;
    let frame = runner.results().unwrap();
    assert_eq!(
        frame
            .get_column("changed")?
            .str()?
            .iter()
            .collect::<Vec<_>>(),
        [
            Some("hewwo"),
            Some("a$1b$1c"),
            Some("one two"),
            Some("-😀-a-"),
            Some("stay"),
            None,
            None,
            None
        ]
    );
    assert_eq!(frame.get_column("fixed")?.str()?.get(1), Some("aXbXc"));
    assert_eq!(frame.get_column("broadcast")?.str()?.get(1), Some("aXbXc"));
    assert_eq!(frame.get_column("regex")?.str()?.get(1), Some("XXXXX"));
    assert_eq!(runner.trace_row(0)?["changed"].bindings.len(), 3);
    let parts = frame.get_column("parts")?;
    for (i, want) in [
        (1, vec!["a", "b", "c"]),
        (2, vec!["one", "two"]),
        (3, vec!["😀", "a"]),
    ] {
        assert_eq!(
            parts
                .list()?
                .get_as_series(i)
                .unwrap()
                .str()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            want
        );
    }
    assert_eq!(parts.null_count(), 2);
    for name in ["missing", "absent"] {
        assert_eq!(frame.column(name)?.null_count(), 8);
    }
    let bad = cypher::replace(row("s"), lit(1i64), lit("x"));
    assert!(execute(gql_return!(input();bad=bad), json!([{"s":"one"}])).is_err());
    Ok(())
}

#[test]
fn flow_formatted_strings_keep_scope_display_rules_and_original_bindings() -> Result {
    use gds::collections::dataset::dsl::functions::graph::{gql_format, gql_range, gql_sum};
    let rows = json!([
        {"word":"bird","n":2.0,"ok":true,"items":[1,2,null,3]},
        {"word":null,"n":1.5,"ok":false,"items":[]},
        {"word":"1.0","n":null,"ok":null,"items":null}
    ]);
    let query =
        gql_with!(input();only word=row("word"), n=row("n"), flag=row("ok"), items=row("items"));
    let label = gql_format("<{word}> {} {}", [gql_var("n"), gql_var("flag")])?;
    let total = gql_sum(gql_range(lit(1i64), lit(3i64)), |item| item);
    let query = gql_return!(query;
        label=label,
        hello=gql_format("hello {}",[total])?,
        escaped=gql_format("hello {{sum(n in numbers | n)}}",[])?,
        repeat=gql_format("🐦 {0} / {0}",[gql_var("word")])?,
        list=gql_format("items={items}",[])?,
        empty=gql_format("({})",[lit(NULL)])?
    );
    let runner = run(query, rows)?;
    let frame = runner.results().unwrap();
    for (name, want) in [
        ("label", ["<bird> 2 true", "<> 1.5 false", "<1.0>  "]),
        ("hello", ["hello 6"; 3]),
        ("escaped", ["hello {sum(n in numbers | n)}"; 3]),
        ("repeat", ["🐦 bird / bird", "🐦  / ", "🐦 1.0 / 1.0"]),
        ("list", ["items=1,2,,3", "items=", "items="]),
        ("empty", ["()"; 3]),
    ] {
        assert_eq!(
            frame
                .get_column(name)?
                .str()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            want,
            "{name}"
        );
    }
    assert_eq!(runner.trace_row(0)?["label"].bindings.len(), 3);
    Ok(())
}

#[test]
fn flow_formatting_rejects_bad_templates_missing_aliases_and_raw_aggregates() -> Result {
    use gds::collections::dataset::dsl::functions::graph::gql_format;
    for bad in ["{", "}", "{} {}", "{n.word}", "{1}"] {
        assert!(gql_format(bad, [lit(1i64)]).is_err(), "{bad}");
    }
    let rows = json!([{"x":1,"obj":{"x":1}}]);
    for expr in [
        gql_format("{x}", [])?,
        gql_format("{}", [row("x").sum()])?,
        gql_format("{}", [row("obj")])?,
    ] {
        assert!(execute(gql_return!(input();bad=expr), rows.clone()).is_err());
    }
    let query = gql_with!(input();only x=row("x"));
    let query = gql_with!(query; only y=gql_var("x"));
    assert!(execute(gql_return!(query;bad=gql_format("{x}",[])?), rows).is_err());
    Ok(())
}

// These constructors follow the local FlowQuery temporal functions.
// They are separate from the openCypher 9 examples above.
mod temporal_components {
    use super::*;
    use gds::collections::{
        dataframe::pl::TimeZone,
        dataset::dsl::functions::graph::{
            gql_case, gql_date, gql_datetime, gql_duration, gql_field, gql_local_datetime,
            gql_local_time, gql_map_from_entries, gql_time,
        },
    };

    fn formatted(expr: GDSExpr) -> GDSExpr {
        gql_field(expr, "formatted")
    }

    #[test]
    fn calendar_maps_follow_aliases_and_project_one_instant_into_two_zones() -> Result {
        let rows = json!([
            {"y":2024,"mo":2,"d":29,"h":23,"mi":45},
            {"y":2024,"mo":12,"d":25,"h":10,"mi":30},
            {"y":2025,"mo":null,"d":null,"h":null,"mi":null}
        ]);
        let parts = gql_map_literal([
            ("year", row("y")),
            ("month", row("mo")),
            ("day", row("d")),
            ("hour", row("h")),
            ("minute", row("mi")),
        ]);
        let zone = TimeZone::opt_try_new(Some("Asia/Tokyo"))?.unwrap();
        let query = gql_with!(input();only parts=parts);
        let query = gql_with!(query;only
            day=gql_date(gql_var("parts")),
            dt=gql_datetime(gql_var("parts")),
            local=gql_local_datetime(gql_var("parts"),zone.clone()),
            clock=gql_time(gql_var("parts")),
            local_clock=gql_local_time(gql_var("parts"),zone)
        );
        let query = gql_return!(query;
            day=formatted(gql_var("day")),
            ordinal=gql_field(gql_var("day"),"dayOfYear").cast(gds::dataframe::prelude::DataType::Int64),
            stamp=formatted(gql_var("dt")),
            local=formatted(gql_var("local")),
            epoch=gql_field(gql_var("dt"),"epochMillis"),
            local_epoch=gql_field(gql_var("local"),"epochMillis"),
            clock=formatted(gql_var("clock")),
            local_clock=formatted(gql_var("local_clock"))
        );
        let runner = run(query, rows)?;
        let frame = runner.results().unwrap();
        for (name, want) in [
            ("day", ["2024-02-29", "2024-12-25", "2025-01-01"]),
            (
                "stamp",
                [
                    "2024-02-29T23:45:00.000Z",
                    "2024-12-25T10:30:00.000Z",
                    "2025-01-01T00:00:00.000Z",
                ],
            ),
            (
                "local",
                [
                    "2024-03-01T08:45:00.000",
                    "2024-12-25T19:30:00.000",
                    "2025-01-01T09:00:00.000",
                ],
            ),
            ("clock", ["23:45:00.000Z", "10:30:00.000Z", "00:00:00.000Z"]),
            (
                "local_clock",
                ["08:45:00.000", "19:30:00.000", "09:00:00.000"],
            ),
        ] {
            assert_eq!(
                frame
                    .get_column(name)?
                    .str()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                want,
                "{name}"
            );
        }
        assert_eq!(
            frame.get_column("epoch")?.i64()?.get(1),
            Some(1735122600000)
        );
        assert!(frame.column("epoch")?.equals(&frame.column("local_epoch")?));
        assert_eq!(frame.get_column("ordinal")?.i64()?.get(0), Some(60));
        assert_eq!(runner.trace_row(0)?["stamp"].bindings.len(), 5);
        Ok(())
    }

    #[test]
    fn records_and_sparse_maps_keep_absence_separate_from_defaults() -> Result {
        use chrono::Datelike;
        let rows = json!([
            {"dt":{"year":2024,"month":2,"day":29},"entries":[{"key":"hour","value":12},{"key":"millisecond","value":4}]},
            {"dt":{"year":2025},"entries":[]},
            {"dt":null,"entries":null}
        ]);
        let year = chrono::Utc::now().year();
        let pre_epoch = gql_map_literal([
            ("year", lit(1969i64)),
            ("month", lit(12i64)),
            ("day", lit(31i64)),
            ("hour", lit(23i64)),
            ("minute", lit(59i64)),
            ("second", lit(59i64)),
            ("millisecond", lit(999i64)),
        ]);
        let query = gql_return!(input();
            date=formatted(gql_date(row("dt"))),
            clock=formatted(gql_time(gql_map_from_entries(row("entries")))),
            default_date=formatted(gql_date(gql_map_literal([("month",lit(3i64))]))),
            before=gql_field(gql_datetime(pre_epoch),"epochSeconds")
        );
        let runner = run(query, rows)?;
        let frame = runner.results().unwrap();
        assert_eq!(
            frame.get_column("date")?.str()?.iter().collect::<Vec<_>>(),
            [Some("2024-02-29"), Some("2025-01-01"), None]
        );
        assert_eq!(
            frame.get_column("clock")?.str()?.iter().collect::<Vec<_>>(),
            [Some("12:00:00.004Z"), Some("00:00:00.000Z"), None]
        );
        assert_eq!(
            frame.get_column("default_date")?.str()?.get(0).unwrap(),
            format!("{year}-03-01")
        );
        assert_eq!(frame.get_column("before")?.i64()?.get(0), Some(-1));
        Ok(())
    }

    #[test]
    fn duration_maps_and_iso_text_share_totals_and_exact_subseconds() -> Result {
        let rows = json!([
            {"duration":{"years":1,"months":2,"weeks":1,"days":2,"hours":3,"minutes":4,"seconds":5.0,"milliseconds":6,"nanoseconds":7},"iso":"P1Y2M1W2DT3H4M5.006000007S"},
            {"duration":{"days":14,"hours":16},"iso":"P14DT16H"},
            {"duration":{"nanoseconds":3},"iso":"PT0.000000003S"},
            {"duration":{"seconds":2.5,"milliseconds":500,"nanoseconds":1},"iso":"PT3.000000001S"},
            {"duration":null,"iso":null}
        ]);
        let query = gql_with!(input(); only span=gql_duration(row("duration")),iso=gql_duration(row("iso")));
        let query = gql_return!(query;
            span=gql_var("span"),iso=gql_var("iso"),
            text=formatted(gql_var("span")),
            months=gql_field(gql_var("span"),"totalMonths"),
            days=gql_field(gql_var("span"),"totalDays"),
            seconds=gql_field(gql_var("span"),"totalSeconds"),
            map=formatted(gql_duration(gql_map_literal([("days",lit(14i64)),("hours",lit(16i64))]))),
            empty=formatted(gql_duration(gql_map_literal([])))
        );
        let runner = run(query, rows)?;
        let frame = runner.results().unwrap();
        assert!(frame.column("span")?.equals(&frame.column("iso")?));
        assert_eq!(
            frame.get_column("text")?.str()?.iter().collect::<Vec<_>>(),
            [
                Some("P1Y2M1W2DT3H4M5.006000007S"),
                Some("P14DT16H"),
                Some("PT0.000000003S"),
                Some("PT3.000000001S"),
                None
            ]
        );
        for (name, want) in [("months", 14), ("days", 9), ("seconds", 11045)] {
            assert_eq!(frame.get_column(name)?.i64()?.get(0), Some(want));
        }
        assert_eq!(frame.get_column("map")?.str()?.get(0), Some("P14DT16H"));
        assert_eq!(frame.get_column("empty")?.str()?.get(0), Some("PT0S"));
        Ok(())
    }

    #[test]
    fn bad_components_fail_on_selected_rows() -> Result {
        for bad in [
            json!({"year":2023,"month":2,"day":29}),
            json!({"hour":24}),
            json!({"minute":-1}),
            json!({"month":1.5}),
            json!({"second":59,"millisecond":1000}),
            json!({"year":"2024"}),
            json!({"year":true}),
            json!({"mnth":1}),
            json!({"year":i64::MAX}),
        ] {
            let query = gql_return!(input();bad=gql_datetime(row("bad")));
            assert!(execute(query, json!([{"bad":bad}])).is_err(), "{bad}");
        }
        for bad in [
            json!({"years":i64::MAX}),
            json!({"weeks":i64::MAX}),
            json!({"hours":i64::MAX}),
            json!({"seconds":i64::MAX,"milliseconds":1000}),
            json!({"days":-0.0000000001}),
            json!({"seconds":0.0000000001}),
            json!({"months":1.5}),
            json!({"other":0}),
        ] {
            let query = gql_return!(input();bad=gql_duration(row("bad")));
            assert!(execute(query, json!([{"bad":bad}])).is_err(), "{bad}");
        }
        let rows =
            json!([{"keep":false,"d":31,"span":-0.0000000001},{"keep":true,"d":29,"span":1}]);
        let date = gql_date(gql_map_literal([
            ("year", lit(2024i64)),
            ("month", lit(2i64)),
            ("day", row("d")),
        ]));
        let duration = gql_duration(gql_map_literal([("days", row("span"))]));
        let query = gql_return!(input();
            date=gql_case(row("keep"),formatted(date.clone())).end(),
            span=gql_case(row("keep"),formatted(duration)).end()
        );
        let runner = run(query, rows.clone())?;
        for (name, want) in [("date", "2024-02-29"), ("span", "P1D")] {
            assert_eq!(
                runner
                    .results()
                    .unwrap()
                    .get_column(name)?
                    .str()?
                    .iter()
                    .collect::<Vec<_>>(),
                [None, Some(want)]
            );
        }
        assert!(execute(gql_return!(input();bad=date), rows).is_err());
        Ok(())
    }

    #[test]
    fn nested_temporal_predicates_and_fallbacks_validate_only_reached_rows() -> Result {
        use gds::collections::dataframe::coalesce;
        let date = formatted(gql_date(row("date")));
        let span = formatted(gql_duration(row("interval")));
        let query = gql_return!(input();
            date = gql_case(row("safe").is_not_null(),row("safe"))
                .when(date.clone().eq(lit("2024-02-29")),date).end(),
            duration = coalesce(&[row("safe"),span.clone(),span])
        );
        let rows = json!([
            {"safe":"skip","date":{"year":2023,"month":2,"day":29},"interval":{"months":-2.5}},
            {"safe":null,"date":{"year":2024,"month":2,"day":29},"interval":{"months":2}}
        ]);
        let runner = run(query.clone(), rows.clone())?;
        for (name, want) in [("date", "2024-02-29"), ("duration", "P2M")] {
            assert_eq!(
                runner
                    .results()
                    .unwrap()
                    .get_column(name)?
                    .str()?
                    .iter()
                    .collect::<Vec<_>>(),
                [Some("skip"), Some(want)]
            );
        }
        assert_eq!(runner.trace_row(0)?["date"].case_path, [Some(true)]);
        assert_eq!(
            runner.trace_row(1)?["date"].case_path,
            [Some(false), Some(true)]
        );
        let mut invalid = rows;
        invalid[0]["safe"] = Value::Null;
        invalid[1]["safe"] = json!("skip");
        assert!(execute(query, invalid).is_err());
        Ok(())
    }
}

#[test]
fn flow_value_types_follow_cells_and_keep_link_like_records_as_objects() -> Result {
    use gds::collections::dataset::dsl::functions::graph::{
        gql_date, gql_duration, gql_value_type,
    };
    let rows = json!([
        {"x":3,"xs":[1,2],"obj":{"type":"USES","startNode":"a","endNode":"b","properties":{"weight":1}}},
        {"x":null,"xs":[],"obj":null},
        {"xs":null,"obj":null}
    ]);
    let query = gql_with!(input();only x=row("x"), items=row("xs"), record=row("obj"),
        day=gql_date(gql_map_literal([("year",lit(2024i64))])),
        span=gql_duration(gql_map_literal([("days",lit(2i64))])),
        attrs=gql_map_literal([("value",row("x"))]));
    let kind = |name| gql_value_type(gql_var(name));
    let query = gql_return!(query;
        x=kind("x"),items=kind("items"),obj=kind("record"),day=kind("day"),span=kind("span"),attrs=kind("attrs"),
        missing=gql_value_type(lit(NULL)),flag=gql_value_type(lit(true)),float=gql_value_type(lit(1.5f64)),text=gql_value_type(lit("null"))
    );
    let runner = run(query, rows.clone())?;
    let frame = runner.results().unwrap();
    for (name, want) in [
        ("x", ["number", "null", "null"]),
        ("items", ["array", "array", "null"]),
        ("obj", ["object", "null", "null"]),
        ("day", ["object"; 3]),
        ("span", ["object"; 3]),
        ("attrs", ["object"; 3]),
        ("missing", ["null"; 3]),
        ("flag", ["boolean"; 3]),
        ("float", ["number"; 3]),
        ("text", ["string"; 3]),
    ] {
        assert_eq!(
            frame
                .get_column(name)?
                .str()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            want,
            "{name}"
        );
    }
    assert_eq!(runner.trace_row(0)?["x"].bindings.len(), 1);
    let filtered = input().where_expr(gql_value_type(row("x")).eq(lit("number")));
    let filtered = run(gql_return!(filtered;x=row("x")), rows)?;
    assert_eq!(filtered.results().unwrap().height(), 1);
    Ok(())
}

mod clock_inputs {
    use super::*;
    use gds::collections::{
        dataframe::{
            coalesce,
            pl::{DataType, TimeUnit, TimeZone},
        },
        dataset::dsl::functions::graph::{
            gql_case, gql_date, gql_datetime, gql_duration, gql_field, gql_local_time, gql_map,
            gql_time,
        },
    };

    fn formatted(expr: GDSExpr) -> GDSExpr {
        gql_field(expr, "formatted")
    }

    #[test]
    fn clock_text_crosses_midnight_and_preserves_nulls_through_with() -> Result {
        let zone = TimeZone::opt_try_new(Some("Asia/Tokyo"))?.unwrap();
        let query =
            gql_with!(input();only t=gql_time(row("s")),local=gql_local_time(row("s"),zone));
        let query = gql_return!(query;
            utc=formatted(gql_var("t")), local=formatted(gql_var("local")),
            ms=gql_field(gql_var("t"),"millisecond").cast(DataType::Int64)
        );
        let runner = run(
            query,
            json!([
                {"s":"12:30"},{"s":"14:30:00"},{"s":"00:15:00+01:00"},{"s":"23:45-02:30"},
                {"s":"23:59:59.987654321Z"},{"s":"00:00:00.9"},{"s":"2024-02-29T00:15:00.999+01:00"},{"s":null}
            ]),
        )?;
        let frame = runner.results().unwrap();
        assert_eq!(
            frame.get_column("utc")?.str()?.iter().collect::<Vec<_>>(),
            [
                Some("12:30:00.000Z"),
                Some("14:30:00.000Z"),
                Some("23:15:00.000Z"),
                Some("02:15:00.000Z"),
                Some("23:59:59.987Z"),
                Some("00:00:00.900Z"),
                Some("23:15:00.999Z"),
                None
            ]
        );
        assert_eq!(
            frame.get_column("local")?.str()?.iter().collect::<Vec<_>>(),
            [
                Some("21:30:00.000"),
                Some("23:30:00.000"),
                Some("08:15:00.000"),
                Some("11:15:00.000"),
                Some("08:59:59.987"),
                Some("09:00:00.900"),
                Some("08:15:00.999"),
                None
            ]
        );
        assert_eq!(
            frame.get_column("ms")?.i64()?.iter().collect::<Vec<_>>(),
            [
                Some(0),
                Some(0),
                Some(0),
                Some(0),
                Some(987),
                Some(900),
                Some(999),
                None
            ]
        );
        assert_eq!(runner.trace_row(0)?["utc"].bindings.len(), 1);
        Ok(())
    }

    #[test]
    fn local_clock_uses_the_calendar_anchor_unless_a_date_is_supplied() -> Result {
        let zone = TimeZone::opt_try_new(Some("America/New_York"))?.unwrap();
        let query = gql_return!(input();local=formatted(gql_local_time(row("s"),zone)));
        let runner = run(query, json!([{"s":"12:30"},{"s":"2024-07-01T12:30:00Z"}]))?;
        assert_eq!(
            runner
                .results()
                .unwrap()
                .get_column("local")?
                .str()?
                .iter()
                .collect::<Vec<_>>(),
            [Some("07:30:00.000"), Some("08:30:00.000")]
        );
        Ok(())
    }

    #[test]
    fn native_polars_time_and_list_clocks_replay() -> Result {
        let native = row("ms")
            .cast(DataType::Datetime(TimeUnit::Milliseconds, None))
            .dt()
            .time();
        let query = gql_return!(input();
            native=formatted(gql_time(native)),
            nanos=formatted(gql_time(row("ns").cast(DataType::Time))),
            clocks=gql_map(row("items"),|s| formatted(gql_time(s)))
        );
        let runner = run(
            query,
            json!([
                {"ms":-1,"ns":86399999999999i64,"items":["23:59:59.999Z",null,"01:15+01:00"]},
                {"ms":0,"ns":0,"items":[]},{"ms":null,"ns":null,"items":null}
            ]),
        )?;
        let frame = runner.results().unwrap();
        assert!(frame.column("native")?.equals(&frame.column("nanos")?));
        assert_eq!(
            frame
                .get_column("native")?
                .str()?
                .iter()
                .collect::<Vec<_>>(),
            [Some("23:59:59.999Z"), Some("00:00:00.000Z"), None]
        );
        let clocks = frame.get_column("clocks")?;
        assert_eq!(
            clocks
                .list()?
                .get_as_series(0)
                .unwrap()
                .str()?
                .iter()
                .collect::<Vec<_>>(),
            [Some("23:59:59.999Z"), None, Some("00:15:00.000Z")]
        );
        assert!(clocks.list()?.get_as_series(1).unwrap().is_empty());
        assert!(clocks.list()?.get_as_series(2).is_none());
        Ok(())
    }

    #[test]
    fn strict_clock_validation_only_reaches_selected_rows() -> Result {
        for text in [
            "24:00",
            "12:60",
            "12:34:60",
            "12:00:00.1234567890",
            "12:00.5",
            "12:00+24:00",
            "12:00+00:60",
            "3:4",
            "12:00Z ",
            "12:00:xx",
        ] {
            let query = gql_return!(input();bad=gql_time(row("s")));
            assert!(execute(query, json!([{"s":text}])).is_err(), "{text}");
        }
        for bad in [gql_date(row("s")), gql_datetime(row("s"))] {
            assert!(execute(gql_return!(input();bad=bad), json!([{"s":"12:30"}])).is_err());
        }
        let t = formatted(gql_time(row("s")));
        let query = gql_return!(input();
            choice=gql_case(row("safe").is_not_null(),row("safe"))
                .when(t.clone().eq(lit("23:15:00.000Z")),t.clone()).end(),
            fallback=coalesce(&[row("safe"),t.clone(),t])
        );
        let mut rows = json!([{"safe":"skip","s":"25:61"},{"safe":null,"s":"00:15+01:00"}]);
        let runner = run(query.clone(), rows.clone())?;
        for name in ["choice", "fallback"] {
            assert_eq!(
                runner
                    .results()
                    .unwrap()
                    .get_column(name)?
                    .str()?
                    .iter()
                    .collect::<Vec<_>>(),
                [Some("skip"), Some("23:15:00.000Z")]
            );
        }
        assert_eq!(
            runner.trace_row(1)?["choice"].case_path,
            [Some(false), Some(true)]
        );
        rows[0]["safe"] = Value::Null;
        assert!(execute(query, rows).is_err());
        Ok(())
    }

    #[test]
    fn fractional_duration_units_agree_across_iso_records_and_maps() -> Result {
        let rows = json!([
            {"iso":"PT1.5H","parts":{"hours":1.5}},
            {"iso":"PT1.25M","parts":{"minutes":1.25}},
            {"iso":"PT1.25H0.5M0.125S","parts":{"hours":1.25,"minutes":0.5,"seconds":0.125}},
            {"iso":"PT0.000000001H0.000000001M0.000000001S","parts":{"hours":1e-9,"minutes":1e-9,"seconds":1e-9}},
            {"iso":"PT90M","parts":{"minutes":90.0}},
            {"iso":null,"parts":null}
        ]);
        let query =
            gql_with!(input();only iso=gql_duration(row("iso")),parts=gql_duration(row("parts")));
        let query = gql_return!(query;
            iso=gql_var("iso"),parts=gql_var("parts"),
            text=formatted(gql_var("iso")),
            seconds=gql_field(gql_var("parts"),"totalSeconds"),
            map=formatted(gql_duration(gql_map_literal([("minutes",lit(1.5f64))])))
        );
        let runner = run(query, rows)?;
        let frame = runner.results().unwrap();
        assert!(frame.column("iso")?.equals(&frame.column("parts")?));
        assert_eq!(
            frame.get_column("text")?.str()?.iter().collect::<Vec<_>>(),
            [
                Some("PT1H30M"),
                Some("PT1M15S"),
                Some("PT1H15M30.125S"),
                Some("PT0.000003661S"),
                Some("PT90M"),
                None
            ]
        );
        assert_eq!(
            frame
                .get_column("seconds")?
                .i64()?
                .iter()
                .collect::<Vec<_>>(),
            [Some(5400), Some(75), Some(4530), Some(0), Some(5400), None]
        );
        assert_eq!(frame.get_column("map")?.str()?.get(0), Some("PT1M30S"));
        Ok(())
    }

    #[test]
    fn fractional_durations_validate_precision_sign_and_totals() {
        for bad in [
            json!("PT.5H"),
            json!("PT1.M"),
            json!("PT1.0000000001M"),
            json!("-PT-0.5H"),
            json!("P1.5M"),
            json!("PT0.5H9223372036854775807M"),
            json!({"minutes":-0.0000000001}),
            json!({"hours":0.0000000001}),
            json!({"minutes":0.5,"seconds":i64::MAX}),
        ] {
            let query = gql_return!(input();span=gql_duration(row("bad")));
            assert!(execute(query, json!([{"bad":bad}])).is_err(), "{bad}");
        }
    }

    #[test]
    fn where_compares_the_utc_hour_after_applying_the_source_offset() -> Result {
        let hour = |s| gql_field(gql_time(s), "hour");
        let query = input().where_expr(hour(row("s")).eq(hour(lit("12:30"))));
        let query = gql_return!(query;
            source=row("s"),
            hour=hour(lit("12:30")).cast(DataType::Int64),
            sample=formatted(gql_time(lit("00:15:00+01:00")))
        );
        let runner = run(
            query,
            json!([{"s":"13:30+01:00"},{"s":"12:30+01:00"},{"s":null}]),
        )?;
        let frame = runner.results().unwrap();
        assert_eq!(frame.height(), 1);
        assert_eq!(
            frame.get_column("source")?.str()?.get(0),
            Some("13:30+01:00")
        );
        assert_eq!(frame.get_column("hour")?.i64()?.get(0), Some(12));
        assert_eq!(
            frame.get_column("sample")?.str()?.get(0),
            Some("23:15:00.000Z")
        );
        Ok(())
    }
}

mod signed_durations {
    use super::*;
    use gds::collections::dataset::dsl::functions::graph::{gql_case, gql_duration, gql_field};

    #[test]
    fn signed_calendar_text_and_records_survive_formatting_and_replay() -> Result {
        let rows = json!([
            {"s":"-P1.5Y0.5W1.25DT0.5M0.125000009S","d":{"years":-1.5,"weeks":-0.5,"days":-1.25,"minutes":-0.5,"seconds":-0.125000009}},
            {"s":"+P0.1Y0.8M","d":{"years":0.1,"months":0.8}},
            {"s":"P0.5W","d":{"weeks":0.5}},
            {"s":"P1.25D","d":{"days":1.25}},
            {"s":"P-2MT-1.5M","d":{"months":-2.0,"minutes":-1.5}},
            {"s":"P2DT-1H","d":{"days":2.0,"hours":-1.0}},
            {"s":"PT-0.25S","d":{"seconds":-0.25}},
            {"s":"P1DT-0.000000001S","d":{"days":1.0,"nanoseconds":-1}},
            {"s":"PT1H-60M","d":{"hours":1.0,"minutes":-60.0}},
            {"s":"-PT0S","d":{"seconds":-0.0}},
            {"s":"PT-0.500000001S","d":{"seconds":-1.0,"milliseconds":500,"nanoseconds":-1}},
            {"s":"-P0.000000001D","d":{"days":-1e-9}},
            {"s":null,"d":null}
        ]);
        let query =
            gql_with!(input();only span=gql_duration(row("s")), parts=gql_duration(row("d")));
        let field = |key| gql_field(gql_var("span"), key);
        let query = gql_return!(query;
            span=gql_var("span"),parts=gql_var("parts"),
            again=gql_duration(field("formatted")),
            text=field("formatted"),months=field("totalMonths"),days=field("totalDays"),
            seconds=field("totalSeconds"),ms=field("milliseconds"),ns=field("nanoseconds")
        );
        let runner = run(query, rows)?;
        let frame = runner.results().unwrap();
        assert!(frame.column("span")?.equals(&frame.column("parts")?));
        assert!(frame.column("span")?.equals(&frame.column("again")?));
        let expected = [
            ("-P1Y6M4DT18H30.125000009S", -18, -4, -64830, -125, -9),
            ("P2M", 2, 0, 0, 0, 0),
            ("P3DT12H", 0, 3, 43200, 0, 0),
            ("P1DT6H", 0, 1, 21600, 0, 0),
            ("-P2MT1M30S", -2, 0, -90, 0, 0),
            ("P2DT-1H", 0, 2, -3600, 0, 0),
            ("-PT0.250S", 0, 0, 0, -250, 0),
            ("P1DT-0.000000001S", 0, 1, 0, 0, -1),
            ("PT1H-60M", 0, 0, 0, 0, 0),
            ("PT0S", 0, 0, 0, 0, 0),
            ("-PT0.500000001S", 0, 0, 0, -500, -1),
            ("-PT0.0000864S", 0, 0, 0, 0, -86400),
        ];
        for (i, (text, months, days, seconds, ms, ns)) in expected.into_iter().enumerate() {
            assert_eq!(frame.get_column("text")?.str()?.get(i), Some(text));
            for (key, n) in [
                ("months", months),
                ("days", days),
                ("seconds", seconds),
                ("ms", ms),
                ("ns", ns),
            ] {
                assert_eq!(
                    frame.get_column(key)?.i64()?.get(i),
                    Some(n),
                    "{key} for {text}"
                );
            }
        }
        assert_eq!(frame.get_column("text")?.str()?.get(expected.len()), None);
        assert_eq!(runner.trace_row(0)?["text"].bindings.len(), 1);
        Ok(())
    }

    #[test]
    fn signed_maps_filter_on_calendar_months_and_skip_an_invalid_fraction() -> Result {
        let rows = json!([
            {"y":-1.5,"m":0.0,"keep":true},
            {"y":1.25,"m":1.0,"keep":true},
            {"y":-1.2,"m":0.0,"keep":false}
        ]);
        let duration = gql_duration(gql_map_literal([("years", row("y")), ("months", row("m"))]));
        let query = gql_with!(input();only d=gql_case(row("keep"),duration.clone()).end());
        let query = query.where_expr(gql_field(gql_var("d"), "totalMonths").lt(lit(0i64)));
        let query = gql_return!(query;text=gql_field(gql_var("d"),"formatted"));
        let runner = run(query, rows.clone())?;
        assert_eq!(
            runner
                .results()
                .unwrap()
                .get_column("text")?
                .str()?
                .iter()
                .collect::<Vec<_>>(),
            [Some("-P1Y6M")]
        );
        assert!(execute(gql_return!(input();bad=duration), rows).is_err());
        Ok(())
    }

    #[test]
    fn duration_limits_and_ambiguous_signs_are_checked() -> Result {
        let query = gql_return!(input();text=gql_field(gql_duration(row("s")),"formatted"));
        let rows = json!([{"s":"-PT9223372036854775808S"},{"s":"P-9223372036854775808M"},{"s":"PT+1H-2M"}]);
        let runner = run(query.clone(), rows)?;
        assert_eq!(
            runner
                .results()
                .unwrap()
                .get_column("text")?
                .str()?
                .iter()
                .collect::<Vec<_>>(),
            [
                Some("-PT9223372036854775808S"),
                Some("-P9223372036854775808M"),
                Some("PT1H-2M")
            ]
        );
        for s in [
            "P",
            "-P",
            "+PT",
            "-P-1D",
            "+P+1M",
            "P--1D",
            "P1D-",
            "PT-S",
            "P.5Y",
            "P1.2Y",
            "-P0.5M",
            "P0.1234567890W",
            "-PT9223372036854775809S",
            "-P9223372036854775808W",
            "-P9223372036854775808DT1H0.1M9223372036854775808S",
        ] {
            assert!(execute(query.clone(), json!([{"s":s}])).is_err(), "{s}");
        }
        for bad in [
            json!({"years":-1.2}),
            json!({"months":-1.5}),
            json!({"milliseconds":-0.5}),
            json!({"seconds":i64::MIN,"nanoseconds":-1000000000}),
            json!({"weeks":i64::MIN}),
        ] {
            assert!(execute(query.clone(), json!([{"s":bad}])).is_err(), "{bad}");
        }
        Ok(())
    }
}

mod function_catalog {
    use super::*;
    use gds::collections::dataset::dsl::functions::graph::{
        gql_field, gql_functions, gql_head, gql_last, gql_size, gql_stringify_with_indent,
    };
    use std::collections::HashSet;

    fn functions(category: Option<&str>) -> AstNode {
        input().unwind(gql_functions(category), "f")
    }

    fn field(name: &str) -> GDSExpr {
        gql_field(gql_var("f"), name)
    }

    #[test]
    fn every_signature_has_a_unique_key_and_readable_metadata() -> Result {
        let query = gql_return!(functions(None);
            entry=gql_stringify_with_indent(gql_var("f"), lit(0i64))
        );
        let runner = run(query, json!([{"row":0}]))?;
        let frame = runner.results().unwrap();
        assert_eq!(frame.height(), 51);
        let mut keys = HashSet::new();
        for text in frame.get_column("entry")?.str()?.no_null_iter() {
            let f: Value = serde_json::from_str(text)?;
            for key in ["name", "category", "builder", "description"] {
                assert!(
                    f[key].as_str().is_some_and(|v| !v.is_empty()),
                    "{key} in {f}"
                );
            }
            assert!(keys.insert((f["category"].clone(), f["name"].clone())));
            let output = &f["output"];
            assert!(output["description"]
                .as_str()
                .is_some_and(|v| !v.is_empty()));
            assert!(output["type"].is_string());
            assert_eq!(
                output["items"]["type"].is_string(),
                output["type"] == "array"
            );
            let mut names = HashSet::new();
            let mut optional = false;
            for p in f["parameters"].as_array().unwrap() {
                for key in ["name", "type", "description"] {
                    assert!(
                        p[key].as_str().is_some_and(|v| !v.is_empty()),
                        "{key} in {p}"
                    );
                }
                assert!(names.insert(&p["name"]));
                let required = p["required"].as_bool().unwrap();
                assert!(
                    !optional || !required,
                    "required parameter after optional in {f}"
                );
                optional = !required;
            }
            let examples = f["examples"].as_array().unwrap();
            assert!(!examples.is_empty());
            assert!(examples
                .iter()
                .all(|q| q.as_str().unwrap().contains("RETURN ")));
        }
        assert_eq!(keys.len(), 51);
        Ok(())
    }

    #[test]
    fn both_sums_expose_ordered_parameters_through_two_unwinds() -> Result {
        let rows = functions(None)
            .where_expr(field("name").eq(lit("sum")))
            .unwind(field("parameters"), "p");
        let query = gql_return!(rows;
            category=field("category"), builder=field("builder"),
            parameter=gql_field(gql_var("p"),"name"),
            kind=gql_field(gql_var("p"),"type"),
            required=gql_field(gql_var("p"),"required"),
            result=gql_field(field("output"),"type")
        );
        let runner = run(query, json!([{"row":0}]))?;
        let frame = runner.results().unwrap();
        assert_eq!(frame.height(), 5);
        for (key, expected) in [
            (
                "category",
                [
                    "predicate",
                    "predicate",
                    "predicate",
                    "predicate",
                    "aggregate",
                ],
            ),
            (
                "builder",
                ["gql_sum", "gql_sum", "gql_sum", "gql_sum", "Reducer::Sum"],
            ),
            (
                "parameter",
                ["variable", "array", "expression", "where", "value"],
            ),
            ("kind", ["string", "array", "any", "boolean", "number"]),
            ("result", ["number"; 5]),
        ] {
            assert_eq!(
                frame
                    .get_column(key)?
                    .str()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                expected
            );
        }
        assert_eq!(
            frame
                .get_column("required")?
                .bool()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            [true, true, true, false, true]
        );
        Ok(())
    }

    #[test]
    fn scalar_signatures_expose_optional_arguments_lists_and_zero_arity() -> Result {
        let query = gql_return!(functions(Some("scalar"));
            name=field("name"),
            arity=gql_size(field("parameters")),
            last=gql_field(gql_last(field("parameters")),"required"),
            item=gql_field(gql_field(field("output"),"items"),"type"),
            example=gql_head(field("examples"))
        );
        let runner = run(query, json!([{"row":0}]))?;
        let frame = runner.results().unwrap();
        assert_eq!(frame.height(), 40);
        let names = frame.get_column("name")?;
        for (name, arity, required, item) in [
            ("timestamp", 0, None, None),
            ("rand", 0, None, None),
            ("join", 2, Some(false), None),
            ("round", 2, Some(false), None),
            ("substring", 3, Some(false), None),
            ("stringify", 2, Some(false), None),
            ("time", 1, Some(false), None),
            ("functions", 1, Some(false), Some("object")),
            ("nodes", 1, Some(true), Some("object")),
            ("relationships", 1, Some(true), Some("object")),
            ("range", 2, Some(true), Some("number")),
            ("split", 2, Some(false), Some("string")),
        ] {
            let i = names.str()?.no_null_iter().position(|s| s == name).unwrap();
            assert_eq!(
                frame.get_column("arity")?.u32()?.get(i),
                Some(arity),
                "{name}"
            );
            assert_eq!(frame.get_column("last")?.bool()?.get(i), required, "{name}");
            assert_eq!(frame.get_column("item")?.str()?.get(i), item, "{name}");
            assert!(frame
                .get_column("example")?
                .str()?
                .get(i)
                .unwrap()
                .contains("RETURN "));
        }
        Ok(())
    }

    #[test]
    fn discover_path_operations_from_their_input() -> Result {
        let rows = functions(Some("scalar"))
            .unwind(field("parameters"), "p")
            .where_expr(gql_field(gql_var("p"), "name").eq(lit("path")));
        let query = gql_return!(rows;
            name=field("name"), builder=field("builder"),
            result=gql_field(field("output"),"type")
        );
        let runner = run(query, json!([{"row":0}]))?;
        let frame = runner.results().unwrap();
        assert_eq!(frame.height(), 3);
        for (key, expected) in [
            ("name", ["length", "nodes", "relationships"]),
            ("builder", ["gql_length", "gql_nodes", "gql_relationships"]),
            ("result", ["number", "array", "array"]),
        ] {
            assert_eq!(
                frame
                    .get_column(key)?
                    .str()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                expected
            );
        }
        Ok(())
    }

    #[test]
    fn unknown_category_retains_the_nested_schema_without_rows() -> Result {
        let query = gql_return!(functions(Some("aggregation"));
            description=field("description"),
            result=gql_field(field("output"),"type"),
            first=gql_field(gql_head(field("parameters")),"name")
        );
        let runner = run(query, json!([{"row":0}]))?;
        let frame = runner.results().unwrap();
        assert_eq!(frame.height(), 0);
        for key in ["description", "result", "first"] {
            frame.get_column(key)?.str()?;
        }
        Ok(())
    }
}

mod flow_numbers {
    use super::*;
    use gds::collections::dataframe::coalesce;
    use gds::collections::dataset::dsl::functions::graph::{
        gql_case, gql_map, gql_to_float, gql_to_integer,
    };

    #[test]
    fn unsigned_prefixes_and_decimal_text_share_the_same_column() -> Result {
        let query = gql_return!(input();
            integer=gql_to_integer(row("s")), number=gql_to_float(row("s")),
            cy_integer=cypher::to_integer(row("s")), cy_number=cypher::to_float(row("s"))
        );
        let rows = json!([
            {"s":"0x10"}, {"s":"0Xff"}, {"s":"0o17"}, {"s":"0O7"}, {"s":"0b11"},
            {"s":"0B10"}, {"s":"\u{feff} 0xF\t"}, {"s":"\u{a0}"}, {"s":"012"},
            {"s":" +1.e1 "}, {"s":"-.5"}, {"s":null}
        ]);
        let runner = run(query, rows)?;
        let frame = runner.results().unwrap();
        let expected = [16., 255., 15., 7., 3., 2., 15., 0., 12., 10., -0.5];
        let numbers = frame.get_column("number")?;
        let integers = frame.get_column("integer")?;
        for (i, value) in expected.into_iter().enumerate() {
            assert_eq!(numbers.f64()?.get(i), Some(value));
            assert_eq!(integers.i64()?.get(i), Some(value as i64));
        }
        assert_eq!(numbers.f64()?.get(11), None);
        assert_eq!(integers.i64()?.get(11), None);
        for name in ["cy_number", "cy_integer"] {
            assert_eq!(frame.get_column(name)?.slice(0, 7).null_count(), 7);
        }
        assert_eq!(runner.trace_row(0)?["integer"].bindings.len(), 1);
        Ok(())
    }

    #[test]
    fn invalid_digits_fail_only_on_reached_rows() -> Result {
        for bad in [
            "0x", "0b", "0o", "-0x1", "+0b1", "0x+1", "0o8", "0b2", "0x1_2", "0x1.2", "0b1e1",
            "0x1p0", "inf", "infinity", "NaN", "1e", "\u{85}1",
        ] {
            for expr in [gql_to_float(row("s")), gql_to_integer(row("s"))] {
                let invalid = gql_return!(input(); x=expr);
                assert!(
                    execute(invalid, json!([{"s":bad}])).is_err(),
                    "accepted {bad:?}"
                );
            }
        }
        let rows = json!([
            {"saved":7,"s":"0xZ","xs":["0xA","skip","0o12"]},
            {"saved":null,"s":"0B11","xs":["0x0",null,"0b1"]}
        ]);
        let number = gql_to_integer(row("s"));
        let query = gql_return!(input();
            fallback=coalesce(&[row("saved"),number.clone()]),
            choice=gql_case(row("saved").is_not_null(),row("saved"))
                .when(number.clone().gt(lit(0i64)),number).end(),
            items=gql_map(row("xs"),|x|gql_case(x.clone().eq(lit("skip")),lit(0i64)).otherwise(gql_to_integer(x)))
        );
        let runner = run(query, rows)?;
        let frame = runner.results().unwrap();
        for name in ["fallback", "choice"] {
            assert_eq!(
                frame.get_column(name)?.i64()?.iter().collect::<Vec<_>>(),
                [Some(7), Some(3)]
            );
        }
        for (i, expected) in [[Some(10), Some(0), Some(10)], [Some(0), None, Some(1)]]
            .into_iter()
            .enumerate()
        {
            let list = frame.get_column("items")?.list()?.get_as_series(i).unwrap();
            assert_eq!(list.i64()?.iter().collect::<Vec<_>>(), expected);
        }
        Ok(())
    }

    #[test]
    fn float_rounding_includes_digits_beyond_the_first_word() -> Result {
        let overflow = format!("0x1{}", "0".repeat(256));
        let rows = json!([
            {"s":"0x20000000000001"}, {"s":"0x20000000000003"},
            {"s":"0x10000000000000800"}, {"s":"0x10000000000000801"},
            {"s":"1e400"}, {"s":"-1e400"}, {"s":"Infinity"}, {"s":"+Infinity"},
            {"s":"-Infinity"}, {"s":"1e-323"}, {"s":"-1e-400"}, {"s":overflow}
        ]);
        let query = gql_return!(input(); x=gql_to_float(row("s")));
        let runner = run(query.clone(), rows)?;
        let xs = runner.results().unwrap().get_column("x")?;
        let base = 2.0f64.powi(64);
        let expected = [
            9007199254740992.,
            9007199254740996.,
            base,
            base + 4096.,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            1e-323,
            -0.0,
            f64::INFINITY,
        ];
        assert_eq!(
            xs.f64()?
                .no_null_iter()
                .map(f64::to_bits)
                .collect::<Vec<_>>(),
            expected.map(f64::to_bits)
        );
        let malformed = format!("{overflow}Z");
        assert!(execute(query, json!([{"s":malformed}])).is_err());
        Ok(())
    }

    #[test]
    fn integer_bounds_preserve_typed_values_and_reject_overflow() -> Result {
        let query =
            gql_return!(input(); exact=gql_to_integer(row("n")), parsed=gql_to_integer(row("s")));
        let runner = run(
            query,
            json!([
                {"n":i64::MAX,"s":"0x7ffffffffffffc00"},
                {"n":i64::MIN,"s":"-9223372036854775808"},
                {"n":9007199254740993i64,"s":"9007199254740993"}
            ]),
        )?;
        let frame = runner.results().unwrap();
        assert_eq!(
            frame
                .get_column("exact")?
                .i64()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            [i64::MAX, i64::MIN, 9007199254740993]
        );
        assert_eq!(
            frame
                .get_column("parsed")?
                .i64()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            [i64::MAX - 1023, i64::MIN, 9007199254740992]
        );
        let strict = gql_return!(input(); x=gql_to_integer(row("s")));
        for bad in [
            "0x8000000000000000",
            "9223372036854775807",
            "-9223372036854777856",
            "1e400",
            "-Infinity",
        ] {
            assert!(
                execute(strict.clone(), json!([{"s":bad}])).is_err(),
                "accepted {bad}"
            );
        }
        Ok(())
    }

    #[test]
    fn number_text_uses_flowquery_exponents_in_scalars_lists_and_templates() -> Result {
        use gds::collections::dataset::dsl::functions::graph::{
            gql_format, gql_stringify_with_indent, gql_to_string,
        };
        let nums = gql_map(row("xs"), gql_to_float);
        let query = gql_return!(input();
            each=gql_map(nums.clone(), gql_to_string),
            whole=gql_to_string(nums.clone()),
            compact=gql_stringify_with_indent(nums.clone(),lit(0i64)),
            label=gql_format("xs={}",[nums])?
        );
        let runner = run(
            query,
            json!([{"xs":[
                "-0","1e-7","1e-6","-1.025e-6","1e16","1e20","1e21",
                "1.0000000000000001e18","5e-324","1.7976931348623157e308",
                "1e400","-1e400",null
            ]}]),
        )?;
        let frame = runner.results().unwrap();
        let each = frame.get_column("each")?.list()?.get_as_series(0).unwrap();
        let finite = [
            "0",
            "1e-7",
            "0.000001",
            "-0.000001025",
            "10000000000000000",
            "100000000000000000000",
            "1e+21",
            "1000000000000000100",
            "5e-324",
            "1.7976931348623157e+308",
        ];
        let mut expected = finite.map(Some).to_vec();
        expected.extend([Some("Infinity"), Some("-Infinity"), None]);
        assert_eq!(each.str()?.iter().collect::<Vec<_>>(), expected);
        let numbers = finite.join(",");
        let json = format!("[{numbers},null,null,null]");
        for field in ["whole", "compact"] {
            assert_eq!(frame.get_column(field)?.str()?.get(0), Some(json.as_str()));
        }
        let label = format!("xs={numbers},Infinity,-Infinity,");
        assert_eq!(
            frame.get_column("label")?.str()?.get(0),
            Some(label.as_str())
        );
        assert_eq!(runner.trace_row(0)?["whole"].bindings.len(), 1);
        Ok(())
    }

    #[test]
    fn pretty_json_keeps_quoted_numbers_and_exact_integers() -> Result {
        use gds::collections::dataframe::record;
        use gds::collections::dataset::dsl::functions::graph::{
            gql_log, gql_stringify_with_indent, gql_to_string,
        };
        let nan = gql_log(lit(-1.0f64));
        let obj = record(vec![
            row("text").alias("1e20"),
            row("n").alias("id"),
            lit(-1.23e18f64).alias("amount"),
            nan.clone().alias("nan"),
            row("flag").alias("flag"),
            row("items").alias("items"),
        ]);
        let query = gql_return!(input();
            scalar=gql_to_string(nan),
            compact=gql_to_string(obj.clone()),
            pretty=gql_stringify_with_indent(obj,lit(2i64))
        );
        let runner = run(
            query,
            json!([
                {"text":"β \"1e-6\", [1.0]","n":i64::MAX,"flag":true,"items":[]},
                {"text":"1.0","n":0,"flag":false,"items":[1,2]}
            ]),
        )?;
        let frame = runner.results().unwrap();
        assert_eq!(frame.get_column("scalar")?.str()?.get(0), Some("NaN"));
        let pretty = r#"{
  "1e20": "β \"1e-6\", [1.0]",
  "id": 9223372036854775807,
  "amount": -1230000000000000000,
  "nan": null,
  "flag": true,
  "items": []
}"#;
        assert_eq!(frame.get_column("pretty")?.str()?.get(0), Some(pretty));
        assert_eq!(
            frame.get_column("compact")?.str()?.get(0),
            Some(
                r#"{"1e20":"β \"1e-6\", [1.0]","id":9223372036854775807,"amount":-1230000000000000000,"nan":null,"flag":true,"items":[]}"#
            )
        );
        Ok(())
    }
}

mod flow_math {
    use super::*;
    use gds::collections::dataframe::coalesce;
    use gds::collections::dataset::dsl::functions::graph::{
        gql_case, gql_log, gql_log10, gql_map, gql_pow, gql_round, gql_round_to, gql_round_to_expr,
        gql_to_float, gql_to_string,
    };

    #[test]
    fn arithmetic_requires_numbers_and_respects_null_order() -> Result {
        for operand in [row("text"), row("flag"), row("items")] {
            for expression in [
                gql_log(operand.clone()),
                gql_log10(operand.clone()),
                gql_pow(operand.clone(), lit(3i64)),
                gql_pow(lit(2i64), operand.clone()),
                gql_round(operand.clone()),
                gql_round_to(operand.clone(), 2),
                gql_round_to_expr(operand.clone(), lit(NULL)),
                gql_round_to_expr(lit(1i64), operand),
            ] {
                let query = gql_return!(input(); result=expression);
                let rows = json!([{"text":"2","flag":true,"items":[2]}]);
                let error = execute(query, rows)
                    .err()
                    .expect("unexpected coercion")
                    .to_string();
                assert!(error.contains("num"), "{error}");
            }
        }
        let query = gql_return!(input();
            parsed=gql_pow(gql_to_float(row("text")),lit(3i64)),
            no_base=gql_pow(lit(NULL),row("text")),
            no_exponent=gql_pow(row("flag"),lit(NULL)),
            no_value=gql_round_to_expr(lit(NULL),row("text")),
            separate=gql_pow(row("x"),row("s"))
        );
        let runner = run(
            query,
            json!([
                {"text":"2","flag":true,"x":1,"s":null},
                {"text":"3","flag":false,"x":null,"s":"2"}
            ]),
        )?;
        let frame = runner.results().unwrap();
        assert_eq!(
            frame
                .get_column("parsed")?
                .f64()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            [8., 27.]
        );
        for name in ["no_base", "no_exponent", "no_value", "separate"] {
            assert_eq!(frame.get_column(name)?.f64()?.null_count(), 2);
        }
        Ok(())
    }

    #[test]
    fn arithmetic_checks_only_selected_rows_and_list_elements() -> Result {
        let rounded = gql_round_to_expr(row("x"), row("p"));
        let query = gql_return!(input();
            fallback=coalesce(&[row("saved"),rounded.clone()]),
            choice=gql_case(row("saved").is_not_null(),row("saved"))
                .when(rounded.clone().gt(lit(0f64)),rounded).end(),
            logs=gql_case(row("skip"),lit(0f64)).otherwise(gql_log(row("text"))),
            power=coalesce(&[row("saved"),gql_pow(row("x"),row("text"))]),
            list=gql_map(row("ps"),|p| gql_case(p.clone().lt(lit(0f64)),lit(0f64))
                .otherwise(gql_round_to_expr(lit(2.55f64),p)))
        );
        let runner = run(
            query.clone(),
            json!([
                {"x":2.5,"p":0.5,"saved":7.0,"skip":true,"text":"2","ps":[-0.5,1.0]},
                {"x":1.25,"p":1.0,"saved":null,"skip":false,"text":null,"ps":[0.0,null]}
            ]),
        )?;
        let frame = runner.results().unwrap();
        for name in ["choice", "fallback"] {
            assert_eq!(
                frame
                    .get_column(name)?
                    .f64()?
                    .no_null_iter()
                    .collect::<Vec<_>>(),
                [7., 1.3]
            );
        }
        for (name, first) in [("logs", 0.), ("power", 7.)] {
            assert_eq!(
                frame.get_column(name)?.f64()?.iter().collect::<Vec<_>>(),
                [Some(first), None]
            );
        }
        let list = frame.get_column("list")?.list()?.get_as_series(0).unwrap();
        assert_eq!(list.f64()?.no_null_iter().collect::<Vec<_>>(), [0., 2.6]);
        assert_eq!(runner.trace_row(0)?["choice"].case_path, [Some(true)]);
        assert_eq!(
            runner.trace_row(1)?["choice"].case_path,
            [Some(false), Some(true)]
        );
        let invalid = json!([{"x":2.5,"p":0.5,"saved":null,"skip":true,"text":null,"ps":[1.0]}]);
        let error = execute(query, invalid)
            .err()
            .expect("selected fractional precision")
            .to_string();
        assert!(error.contains("finite integer"), "{error}");
        Ok(())
    }

    #[test]
    fn missing_value_skips_precision_but_pow_reads_both_operands() -> Result {
        let rows = json!([{"x":null,"p":"bad"},{"x":1.25,"p":"1"}]);
        let precision = gql_to_float(row("p"));
        let query = gql_return!(input(); rounded=gql_round_to_expr(row("x"),precision.clone()));
        let runner = run(query, rows.clone())?;
        let rounded = runner.results().unwrap().get_column("rounded")?;
        assert_eq!(rounded.f64()?.iter().collect::<Vec<_>>(), [None, Some(1.3)]);
        let power = gql_return!(input(); y=gql_pow(row("x"),precision));
        let error = execute(power, rows)
            .err()
            .expect("pow evaluates exponent")
            .to_string();
        assert!(error.contains("bad"), "{error}");
        Ok(())
    }

    #[test]
    fn extreme_precision_agrees_for_fixed_and_per_row_inputs() -> Result {
        for (p, expected) in [(308, "Infinity"), (309, "NaN"), (-323, "0"), (-324, "NaN")] {
            let query = gql_return!(input();
                fixed=gql_to_string(gql_round_to(row("x"),p)),
                dynamic=gql_to_string(gql_round_to_expr(row("x"),row("p")))
            );
            let runner = run(query, json!([{"x":2,"p":p},{"x":null,"p":p}]))?;
            for name in ["fixed", "dynamic"] {
                let column = runner.results().unwrap().get_column(name)?;
                assert_eq!(
                    column.str()?.iter().collect::<Vec<_>>(),
                    [Some(expected), None],
                    "{p}"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn powers_and_logarithms_keep_special_values_distinct_from_null() -> Result {
        let base = gql_to_float(row("b"));
        let exp = gql_to_float(row("e"));
        let query = gql_return!(input();
            power=gql_to_string(gql_pow(base.clone(),exp)),
            root=gql_to_string(gql_pow(base.clone(),lit(0.5f64))),
            log=gql_log(base.clone()), decimal=gql_log10(base.clone()),
            unit_nan=gql_to_string(gql_pow(lit(1i64),gql_log(lit(-1i64)))),
            nan_zero=gql_to_string(gql_pow(gql_log(lit(-1i64)),lit(0i64))),
            nearest=gql_to_string(gql_round(base))
        );
        let runner = run(
            query,
            json!([
                {"b":"1","e":"Infinity"},{"b":"-1","e":"-Infinity"},
                {"b":"-Infinity","e":"0.5"},{"b":"-0","e":"-3"},
                {"b":"10","e":"309"},{"b":"10","e":"-324"},
                {"b":"5e-324","e":"0"},{"b":null,"e":"3"}
            ]),
        )?;
        let frame = runner.results().unwrap();
        let power = frame.get_column("power")?;
        assert_eq!(
            power.str()?.iter().collect::<Vec<_>>(),
            [
                Some("NaN"),
                Some("NaN"),
                Some("Infinity"),
                Some("-Infinity"),
                Some("Infinity"),
                Some("0"),
                Some("1"),
                None
            ]
        );
        for (name, index, expected) in [
            ("root", 2, "Infinity"),
            ("unit_nan", 0, "NaN"),
            ("nan_zero", 0, "1"),
            ("nearest", 2, "-Infinity"),
        ] {
            assert_eq!(
                frame.get_column(name)?.str()?.get(index),
                Some(expected),
                "{name}"
            );
        }
        for (name, expected) in [("log", -744.4400719213812), ("decimal", -323.3062153431158)] {
            let col = frame.get_column(name)?;
            let values = col.f64()?;
            assert!(values.get(1).unwrap().is_nan());
            assert_eq!(values.get(3), Some(f64::NEG_INFINITY));
            assert!((values.get(6).unwrap() - expected).abs() < 1e-12);
            assert_eq!(values.get(7), None);
        }
        Ok(())
    }
}

mod flow_join {
    use super::*;
    use gds::collections::dataframe::{coalesce, concat_list};
    use gds::collections::dataset::dsl::functions::graph::{
        gql_case, gql_join, gql_map, gql_to_float,
    };

    #[test]
    fn delimiters_broadcast_and_preserve_missing_positions() -> Result {
        let rows = json!([
            {"xs":[1,null,2],"sep":"::"},
            {"xs":[],"sep":"🌱"},
            {"xs":[null,null],"sep":"-"},
            {"xs":[-4,0,5],"sep":""},
            {"xs":null,"sep":null}
        ]);
        let query = gql_return!(input();
            joined=gql_join(row("xs"),row("sep")),
            omitted=gql_join(row("xs"),None),
            empty=gql_join(row("xs"),lit("")),
            absent=gql_join(lit(NULL),lit(NULL))
        );
        let runner = run(query, rows)?;
        let frame = runner.results().unwrap();
        let joined = frame.get_column("joined")?;
        assert_eq!(
            joined.str()?.iter().collect::<Vec<_>>(),
            [Some("1::::2"), Some(""), Some("-"), Some("-405"), None]
        );
        for name in ["omitted", "empty"] {
            let text = frame.get_column(name)?;
            assert_eq!(
                text.str()?.iter().collect::<Vec<_>>(),
                [Some("12"), Some(""), Some(""), Some("-405"), None]
            );
        }
        assert_eq!(frame.get_column("absent")?.null_count(), 5);
        let trace = runner.trace_row(0)?;
        let mut inputs = trace["joined"]
            .bindings
            .iter()
            .map(|b| b.reference.property.as_str())
            .collect::<Vec<_>>();
        inputs.sort_unstable();
        assert_eq!(inputs, ["sep", "xs"]);
        Ok(())
    }

    #[test]
    fn constant_list_and_nested_lists_keep_their_own_separators() -> Result {
        let flags = concat_list(&[lit(true), lit(false)])?;
        let query = gql_return!(input();
            flags=gql_join(flags,row("sep")),
            nested=gql_join(row("groups"),row("sep")),
            each=gql_map(row("groups"),|group|gql_join(group,lit("/"))),
            numbers=gql_join(gql_map(row("raw"),gql_to_float),lit("|")),
            records=gql_join(row("objects"),lit(","))
        );
        let runner = run(
            query,
            json!([
                {"groups":[["a",null,"b"],null,[],["c"]],"sep":"::",
                 "raw":["1e-6","1e21","Infinity","-0"],"objects":[{"a":1},null,{"a":2}]},
                {"groups":[["β","δ"],["x"]],"sep":"🌱","raw":["-1.5",null],"objects":[]},
                {"groups":null,"sep":"","raw":null,"objects":null}
            ]),
        )?;
        let frame = runner.results().unwrap();
        for (name, expected) in [
            (
                "flags",
                [Some("true::false"), Some("true🌱false"), Some("truefalse")],
            ),
            ("nested", [Some("a,,b::::::c"), Some("β,δ🌱x"), None]),
            (
                "numbers",
                [Some("0.000001|1e+21|Infinity|0"), Some("-1.5|"), None],
            ),
            (
                "records",
                [Some("[object Object],,[object Object]"), Some(""), None],
            ),
        ] {
            assert_eq!(
                frame.get_column(name)?.str()?.iter().collect::<Vec<_>>(),
                expected,
                "{name}"
            );
        }
        let each = frame.get_column("each")?.list()?.get_as_series(0).unwrap();
        assert_eq!(
            each.str()?.iter().collect::<Vec<_>>(),
            [Some("a//b"), None, Some(""), Some("c")]
        );
        Ok(())
    }

    #[test]
    fn invalid_separators_fail_only_for_selected_present_lists() -> Result {
        let rows = json!([
            {"xs":[],"saved":"ok","sep":null},
            {"xs":["a","b"],"saved":null,"sep":"/"}
        ]);
        let joined = gql_join(row("xs"), row("sep"));
        let query = gql_return!(input();
            fallback=coalesce(&[row("saved"),joined.clone()]),
            choice=gql_case(row("saved").is_not_null(),row("saved"))
                .when(joined.clone().is_not_null(),joined.clone()).end()
        );
        let runner = run(query, rows.clone())?;
        for name in ["fallback", "choice"] {
            assert_eq!(
                runner
                    .results()
                    .unwrap()
                    .get_column(name)?
                    .str()?
                    .iter()
                    .collect::<Vec<_>>(),
                [Some("ok"), Some("a/b")]
            );
        }
        assert_eq!(runner.trace_row(0)?["choice"].case_path, [Some(true)]);
        assert_eq!(
            runner.trace_row(1)?["choice"].case_path,
            [Some(false), Some(true)]
        );
        for bad in [
            joined,
            gql_join(row("xs"), lit(NULL)),
            gql_join(row("xs"), lit(1i64)),
            gql_join(row("xs"), lit(true)),
            gql_join(lit("abc"), None),
        ] {
            let query = gql_return!(input(); result=bad);
            let error = execute(query, rows.clone())
                .err()
                .expect("invalid join accepted")
                .to_string();
            assert!(error.contains("join expects"), "{error}");
        }
        Ok(())
    }
}

mod flow_split {
    use super::*;
    use gds::collections::dataframe::coalesce;
    use gds::collections::dataset::dsl::functions::graph::{
        gql_case, gql_join, gql_map, gql_split, gql_to_string,
    };

    #[test]
    fn omitted_and_empty_separators_preserve_unicode_on_reassembly() -> Result {
        let parts = gql_split(row("s"), None);
        let query = gql_return!(input();
            omitted=parts.clone(),
            empty=gql_split(row("s"), lit("")),
            original=gql_join(parts,None),
            separated=gql_map(row("words"),|word|gql_join(gql_split(word,None),lit("/")))
        );
        let runner = run(
            query,
            json!([
                {"s":"A🌱e\u{301}","words":["β🌱",null,""]},
                {"s":"","words":[]},
                {"s":null,"words":null}
            ]),
        )?;
        let frame = runner.results().unwrap();
        for key in ["omitted", "empty"] {
            let parts = frame.get_column(key)?;
            let values = parts.list()?.get_as_series(0).unwrap();
            assert_eq!(
                values.str()?.no_null_iter().collect::<Vec<_>>(),
                ["A", "🌱", "e", "\u{301}"]
            );
            assert!(parts.list()?.get_as_series(1).unwrap().is_empty());
            assert!(parts.list()?.get_as_series(2).is_none());
        }
        assert_eq!(
            frame
                .get_column("original")?
                .str()?
                .iter()
                .collect::<Vec<_>>(),
            [Some("A🌱e\u{301}"), Some(""), None]
        );
        let separated = frame
            .get_column("separated")?
            .list()?
            .get_as_series(0)
            .unwrap();
        assert_eq!(
            separated.str()?.iter().collect::<Vec<_>>(),
            [Some("β/🌱"), None, Some("")]
        );
        Ok(())
    }

    #[test]
    fn literal_delimiters_keep_empty_fields_and_broadcast_in_both_directions() -> Result {
        let query = gql_return!(input();
            fields=gql_to_string(gql_split(row("s"),row("sep"))),
            constant=gql_to_string(gql_split(lit("a.b"),row("sep"))),
            cy_constant=gql_to_string(cypher::split(lit("a.b"),row("sep"))),
            fixed=gql_to_string(gql_split(row("s"),lit("."))),
            missing=gql_split(lit(NULL),row("sep"))
        );
        let runner = run(
            query,
            json!([
                {"s":".a..b.","sep":"."},
                {"s":"β🌱","sep":""},
                {"s":"aaaaa","sep":"aa"},
                {"s":"a🌱b🌱","sep":"🌱"},
                {"s":"","sep":"."}
            ]),
        )?;
        let frame = runner.results().unwrap();
        let strings = |name| -> Result<Vec<String>> {
            Ok(frame
                .get_column(name)?
                .str()?
                .no_null_iter()
                .map(str::to_owned)
                .collect())
        };
        assert_eq!(
            strings("fields")?,
            [
                r#"["","a","","b",""]"#,
                r#"["β","🌱"]"#,
                r#"["","","a"]"#,
                r#"["a","b",""]"#,
                r#"[""]"#
            ]
        );
        for name in ["constant", "cy_constant"] {
            assert_eq!(
                strings(name)?,
                [
                    r#"["a","b"]"#,
                    r#"["a",".","b"]"#,
                    r#"["a.b"]"#,
                    r#"["a.b"]"#,
                    r#"["a","b"]"#
                ]
            );
        }
        assert_eq!(strings("fixed")?[0], r#"["","a","","b",""]"#);
        assert_eq!(frame.get_column("missing")?.null_count(), 5);
        let trace = runner.trace_row(0)?;
        let mut inputs = trace["fields"]
            .bindings
            .iter()
            .map(|b| b.reference.property.as_str())
            .collect::<Vec<_>>();
        inputs.sort_unstable();
        assert_eq!(inputs, ["s", "sep"]);
        Ok(())
    }

    #[test]
    fn null_delimiter_rules_differ_between_flowquery_and_cypher() -> Result {
        let rows = json!([{"s":"","sep":null},{"s":"abc","sep":"b"}]);
        let query = gql_return!(input();
            cypher_parts=cypher::split(row("s"),row("sep")),
            cypher_null=cypher::split(row("s"),lit(NULL)),
            no_text=gql_split(lit(NULL),lit(NULL)),
            no_source=gql_split(lit(NULL),lit(true))
        );
        let runner = run(query, rows.clone())?;
        let frame = runner.results().unwrap();
        let parts = frame.get_column("cypher_parts")?;
        assert!(parts.list()?.get_as_series(0).is_none());
        assert_eq!(
            parts
                .list()?
                .get_as_series(1)
                .unwrap()
                .str()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            ["a", "c"]
        );
        for name in ["cypher_null", "no_text", "no_source"] {
            assert_eq!(frame.get_column(name)?.list()?.null_count(), 2);
        }
        for bad in [
            gql_split(row("s"), row("sep")),
            gql_split(row("s"), lit(NULL)),
            gql_split(row("s"), lit(1i64)),
            gql_split(row("s"), lit(false)),
            gql_split(lit(true), None),
            gql_split(lit(42i64), None),
        ] {
            let query = gql_return!(input(); invalid=bad);
            let err = execute(query, rows.clone())
                .err()
                .expect("invalid split accepted");
            assert!(err.to_string().contains("split expects"), "{err}");
        }
        Ok(())
    }

    #[test]
    fn null_separator_only_fails_on_reached_rows_with_text() -> Result {
        let parts = gql_split(row("s"), row("sep"));
        let saved = gql_split(row("saved"), None);
        let query = gql_return!(input();
            fallback=gql_join(coalesce(&[saved.clone(),parts.clone()]),lit("/")),
            choice=gql_join(gql_case(saved.clone().is_not_null(),saved)
                .when(parts.clone().is_not_null(),parts).end(),lit("/"))
        );
        let runner = run(
            query.clone(),
            json!([
                {"s":"bad","sep":null,"saved":"ok"},
                {"s":"a.b","sep":".","saved":null},
                {"s":null,"sep":null,"saved":null}
            ]),
        )?;
        for name in ["fallback", "choice"] {
            assert_eq!(
                runner
                    .results()
                    .unwrap()
                    .get_column(name)?
                    .str()?
                    .iter()
                    .collect::<Vec<_>>(),
                [Some("o/k"), Some("a/b"), None]
            );
        }
        let invalid =
            json!([{"s":"bad","sep":null,"saved":null},{"s":"a.b","sep":".","saved":"x"}]);
        let err = execute(query, invalid)
            .err()
            .expect("selected null delimiter");
        assert!(err.to_string().contains("split expects"), "{err}");
        Ok(())
    }
}

mod flow_lists {
    use super::*;
    use gds::collections::dataset::dsl::functions::graph::{
        gql_head, gql_last, gql_size, gql_tail, gql_to_string,
    };

    #[test]
    fn missing_list_literal_column_and_alias_stay_missing() -> Result {
        let rows = json!([{"xs":null},{"xs":null}]);
        for items in [lit(NULL), row("xs"), gql_var("absent")] {
            let source = gql_with!(input(); absent=row("xs"));
            let query = gql_return!(source;
                first=gql_head(items.clone()), last=gql_last(items.clone()),
                rest=gql_tail(items.clone()), n=gql_size(items)
            );
            let runner = run(query, rows.clone())?;
            let frame = runner.results().unwrap();
            assert_eq!(frame.height(), 2);
            for name in ["first", "last", "rest", "n"] {
                assert_eq!(frame.get_column(name)?.null_count(), 2, "{name}");
            }
            assert_eq!(frame.get_column("rest")?.list()?.null_count(), 2);
            assert_eq!(frame.get_column("n")?.u32()?.null_count(), 2);
        }
        Ok(())
    }

    #[test]
    fn positions_keep_null_elements_distinct_from_empty_or_missing_lists() -> Result {
        let query = gql_return!(input();
            first=gql_head(row("xs")), last=gql_last(row("xs")),
            rest=gql_to_string(gql_tail(row("xs"))), n=gql_size(row("xs")),
            cy_n=cypher::list_size(row("xs"))
        );
        let runner = run(
            query,
            json!([
                {"xs":null},{"xs":[]},{"xs":[null]},{"xs":[null,2,null]},
                {"xs":[1,null,3]},{"xs":[4]}
            ]),
        )?;
        let frame = runner.results().unwrap();
        for (name, values) in [
            ("first", [None, None, None, None, Some(1), Some(4)]),
            ("last", [None, None, None, None, Some(3), Some(4)]),
        ] {
            assert_eq!(
                frame.get_column(name)?.i64()?.iter().collect::<Vec<_>>(),
                values
            );
        }
        assert_eq!(
            frame.get_column("rest")?.str()?.iter().collect::<Vec<_>>(),
            [
                None,
                Some("[]"),
                Some("[]"),
                Some("[2,null]"),
                Some("[null,3]"),
                Some("[]")
            ]
        );
        let sizes = [None, Some(0u32), Some(1), Some(3), Some(3), Some(1)];
        assert_eq!(
            frame.get_column("n")?.u32()?.iter().collect::<Vec<_>>(),
            sizes
        );
        assert_eq!(
            frame.get_column("cy_n")?.i64()?.iter().collect::<Vec<_>>(),
            sizes.map(|v| v.map(i64::from))
        );
        for name in ["first", "last", "rest", "n"] {
            assert_eq!(
                runner.trace_row(2)?[name].bindings[0].reference.property,
                "xs"
            );
        }
        Ok(())
    }

    #[test]
    fn nested_lists_keep_empty_and_null_slots_through_map() -> Result {
        use gds::collections::dataset::dsl::functions::graph::{gql_map, gql_to_json};
        let groups = gql_to_json(
            row("raw"),
            DataType::List(Box::new(DataType::List(Box::new(DataType::Int64)))),
        );
        let query = gql_return!(input();
            first=gql_to_string(gql_map(groups.clone(),gql_head)),
            last=gql_to_string(gql_map(groups.clone(),gql_last)),
            tails=gql_to_string(gql_map(groups.clone(),gql_tail)),
            sizes=gql_to_string(gql_map(groups.clone(),gql_size)),
            second=gql_to_string(gql_head(gql_tail(groups)))
        );
        let runner = run(
            query,
            json!([{"raw":"[null,[],[null],[1,null,3]]"},{"raw":"[]"},{"raw":null}]),
        )?;
        let frame = runner.results().unwrap();
        for (key, expected) in [
            ("first", "[null,null,null,1]"),
            ("last", "[null,null,null,3]"),
            ("tails", "[null,[],[],[null,3]]"),
            ("sizes", "[null,0,1,3]"),
        ] {
            assert_eq!(
                frame.get_column(key)?.str()?.iter().collect::<Vec<_>>(),
                [Some(expected), Some("[]"), None],
                "{key}"
            );
        }
        assert_eq!(
            frame
                .get_column("second")?
                .str()?
                .iter()
                .collect::<Vec<_>>(),
            [Some("[]"), None, None]
        );
        Ok(())
    }

    #[test]
    fn non_lists_fail_only_on_selected_rows() -> Result {
        use gds::collections::dataframe::coalesce;
        use gds::collections::dataset::dsl::functions::graph::gql_case;
        let wrong = row("s");
        let rows = json!([{"s":"abc","saved":7},{"s":null,"saved":null}]);
        for expr in [
            gql_head(wrong.clone()),
            gql_last(wrong.clone()),
            gql_tail(wrong.clone()),
            gql_size(wrong.clone()),
        ] {
            let query = gql_return!(input(); x=expr);
            let err = execute(query, rows.clone())
                .err()
                .expect("non-list accepted");
            assert!(err.to_string().contains("expected a list"), "{err}");
        }
        let count = gql_size(wrong.clone()).cast(DataType::Int64);
        let query = gql_return!(input();
            choice=gql_case(row("saved").is_not_null(),row("saved"))
                .when(count.clone().is_not_null(),count.clone()).end(),
            fallback=coalesce(&[row("saved"),count]),
            first=gql_case(row("saved").is_not_null(),row("saved")).otherwise(gql_head(wrong))
        );
        let runner = run(query, rows)?;
        for name in ["choice", "fallback", "first"] {
            assert_eq!(
                runner
                    .results()
                    .unwrap()
                    .get_column(name)?
                    .i64()?
                    .iter()
                    .collect::<Vec<_>>(),
                [Some(7), None]
            );
        }
        assert_eq!(runner.trace_row(0)?["choice"].case_path, [Some(true)]);
        Ok(())
    }
}

mod flow_ranges {
    use super::*;
    use gds::collections::dataframe::coalesce;
    use gds::collections::dataset::dsl::functions::graph::{
        gql_case, gql_map, gql_range, gql_to_integer, gql_to_string,
    };

    #[test]
    fn null_precedes_type_validation_for_each_pair() -> Result {
        let rows = json!([{"a":"1","b":null},{"a":null,"b":true}]);
        let query = gql_return!(input();
            left=gql_range(lit(NULL),lit("3")),
            right=gql_range(lit(true),lit(NULL)),
            pairs=gql_range(row("a"),row("b")),
            mixed=gql_range(row("a"),lit(NULL).cast(DataType::Float64))
        );
        let runner = run(query, rows)?;
        let frame = runner.results().unwrap();
        for key in ["left", "right", "pairs", "mixed"] {
            assert_eq!(frame.get_column(key)?.list()?.null_count(), 2, "{key}");
        }
        assert_eq!(
            frame.get_column("mixed")?.list()?.inner_dtype(),
            &DataType::Float64
        );
        assert_eq!(runner.trace_row(0)?["pairs"].bindings.len(), 2);
        Ok(())
    }

    #[test]
    fn invalid_values_and_failed_endpoint_expressions_stay_distinct() {
        for xs in [
            gql_range(lit("1"), lit(3i64)),
            gql_range(lit(1.5f64), lit(false)),
            gql_range(row("a"), row("b")),
        ] {
            let query = gql_return!(input(); xs=xs);
            let err = execute(query, json!([{"a":null,"b":3},{"a":"1","b":3}]))
                .err()
                .expect("accepted nonnumeric endpoint");
            assert!(
                err.to_string().contains("range expects numeric endpoints"),
                "{err}"
            );
        }
        let query = gql_return!(input(); xs=gql_range(lit(NULL),gql_to_integer(row("s"))));
        let err = execute(query, json!([{"s":"bad"}]))
            .err()
            .expect("both endpoints must be evaluated");
        assert!(err.to_string().contains("bad"), "{err}");
    }

    #[test]
    fn fractional_ranges_follow_rows_and_list_items() -> Result {
        let source = gql_with!(input(); start=row("a"));
        let query = gql_return!(source;
            xs=gql_range(gql_var("start"),row("b")),
            nested=gql_to_string(gql_map(row("ends"),|x|gql_range(lit(1i64),x)))
        );
        let runner = run(
            query,
            json!([
                {"a":-1.5,"b":1,"ends":[0,null,2]},
                {"a":3.5,"b":3,"ends":[]},
                {"a":null,"b":2,"ends":null}
            ]),
        )?;
        let frame = runner.results().unwrap();
        let values = frame.get_column("xs")?;
        let xs = values.list()?;
        assert_eq!(
            xs.get_as_series(0)
                .unwrap()
                .f64()?
                .no_null_iter()
                .collect::<Vec<_>>(),
            [-1.5, -0.5, 0.5]
        );
        assert!(xs.get_as_series(1).unwrap().is_empty());
        assert!(xs.get_as_series(2).is_none());
        assert_eq!(
            frame
                .get_column("nested")?
                .str()?
                .iter()
                .collect::<Vec<_>>(),
            [Some("[[],null,[1,2]]"), Some("[]"), None]
        );
        Ok(())
    }

    #[test]
    fn integer_overflow_is_checked_only_for_present_pairs() -> Result {
        let start = lit("9223372036854775808").cast(DataType::UInt64);
        let query = gql_return!(input(); xs=gql_range(start,row("end").cast(DataType::Int64)));
        let runner = run(query.clone(), json!([{"end":null}]))?;
        assert_eq!(
            runner
                .results()
                .unwrap()
                .get_column("xs")?
                .list()?
                .null_count(),
            1
        );
        let err = execute(query, json!([{"end":1}]))
            .err()
            .expect("accepted out-of-bounds integer");
        assert!(
            err.to_string().contains("range endpoint exceeds Int64"),
            "{err}"
        );
        Ok(())
    }

    #[test]
    fn only_selected_ranges_validate_bounds_and_length() -> Result {
        let invalid = gql_range(row("s"), lit(3i64));
        let wide = gql_range(lit(0i64), row("end"));
        let query = gql_return!(input();
            fallback=coalesce(&[row("saved"), invalid.clone(), wide.clone(), gql_range(lit(9i64),lit(9i64))]),
            choice=gql_case(row("saved").is_not_null(),row("saved"))
                .when(invalid.clone().is_not_null(),invalid)
                .when(wide.clone().is_not_null(),wide)
                .otherwise(gql_range(lit(9i64),lit(9i64)))
        );
        let runner = run(
            query.clone(),
            json!([
                {"saved":[7],"s":"1","end":4294967295i64},
                {"saved":null,"s":null,"end":1},
                {"saved":null,"s":null,"end":null}
            ]),
        )?;
        for key in ["fallback", "choice"] {
            let values = runner.results().unwrap().get_column(key)?;
            let lists = values.list()?;
            for (i, want) in [vec![7], vec![0, 1], vec![9]].into_iter().enumerate() {
                assert_eq!(
                    lists
                        .get_as_series(i)
                        .unwrap()
                        .i64()?
                        .no_null_iter()
                        .collect::<Vec<_>>(),
                    want
                );
            }
        }
        assert_eq!(runner.trace_row(0)?["choice"].case_path, [Some(true)]);
        let err = execute(
            query.clone(),
            json!([{"saved":[7],"s":null,"end":0},{"saved":null,"s":"1","end":1}]),
        )
        .err()
        .expect("accepted selected text endpoint");
        assert!(
            err.to_string().contains("range expects numeric endpoints"),
            "{err}"
        );
        let err = execute(
            query,
            json!([
                {"saved":[7],"s":"1","end":0},
                {"saved":null,"s":null,"end":4294967295i64}
            ]),
        )
        .err()
        .expect("accepted oversized range");
        assert!(
            err.to_string().contains("range exceeds array length"),
            "{err}"
        );
        Ok(())
    }
}

mod flow_lookup {
    use super::*;
    use gds::collections::dataframe::coalesce;
    use gds::collections::dataset::dsl::functions::graph::{
        gql_case, gql_map, gql_range, gql_to_integer, gql_to_string,
    };

    #[test]
    fn decimal_text_must_name_an_array_position() -> Result {
        let rows = json!([
            {"i":"0"},{"i":"1"},{"i":"01"},{"i":"-0"},{"i":"+1"},{"i":"1.0"},
            {"i":" 1"},{"i":"1 "},{"i":"1e0"},{"i":"0x1"},{"i":""},{"i":null},
            {"i":"2"},{"i":"4294967295"},{"i":"9999999999999999999999"},{"i":"length"}
        ]);
        let source = gql_with!(input(); pos=row("i"));
        let query = gql_return!(source;
            value=gql_at(gql_range(lit(10i64),lit(11i64)),gql_var("pos"))
        );
        let runner = run(query, rows)?;
        let values = runner.results().unwrap().get_column("value")?;
        assert_eq!(values.i64()?.get(0), Some(10));
        assert_eq!(values.i64()?.get(1), Some(11));
        assert_eq!(values.null_count(), 14);
        assert_eq!(
            runner.trace_row(1)?["value"].bindings[0].reference.property,
            "i"
        );
        Ok(())
    }

    #[test]
    fn numeric_positions_do_not_truncate_or_wrap() -> Result {
        let query = gql_return!(input();
            item=gql_at(row("xs"),row("i")),
            flag=gql_at(row("xs"),lit(true)),
            huge=gql_at(row("xs"),lit(i64::MAX)),
            nested=gql_to_string(gql_map(row("keys"),|k|gql_at(row("xs"),k)))
        );
        let runner = run(
            query,
            json!([
                {"xs":[10,20],"i":-0.0,"keys":["1","01","0"]},
                {"xs":[10,20],"i":1.0,"keys":[]},
                {"xs":[10,20],"i":1.5,"keys":null},
                {"xs":[10,20],"i":-1.0,"keys":null},
                {"xs":[10,20],"i":1e30,"keys":null},
                {"xs":[10,20],"i":null,"keys":null}
            ]),
        )?;
        let frame = runner.results().unwrap();
        assert_eq!(
            frame.get_column("item")?.i64()?.iter().collect::<Vec<_>>(),
            [Some(10), Some(20), None, None, None, None]
        );
        for key in ["flag", "huge"] {
            assert_eq!(frame.get_column(key)?.null_count(), 6);
        }
        assert_eq!(
            frame.get_column("nested")?.str()?.get(0),
            Some("[20,null,10]")
        );
        Ok(())
    }

    #[test]
    fn missing_lists_skip_the_index_but_empty_lists_evaluate_it() -> Result {
        let index = gql_to_integer(row("s"));
        let query = gql_return!(input();
            literal=gql_at(lit(NULL),index.clone()),
            column=gql_at(row("xs"),index.clone())
        );
        let missing = json!([{"xs":null,"s":"bad"},{"xs":null,"s":"1"}]);
        let runner = run(query.clone(), missing)?;
        for key in ["literal", "column"] {
            assert_eq!(runner.results().unwrap().get_column(key)?.null_count(), 2);
        }
        let runner = run(
            query.clone(),
            json!([{"xs":null,"s":"bad"},{"xs":[10,20],"s":"1"}]),
        )?;
        assert_eq!(
            runner
                .results()
                .unwrap()
                .get_column("column")?
                .i64()?
                .iter()
                .collect::<Vec<_>>(),
            [None, Some(20)]
        );
        let err = execute(query, json!([{"xs":[],"s":"bad"},{"xs":[10],"s":"0"}]))
            .err()
            .expect("an empty list still evaluates its index");
        assert!(err.to_string().contains("bad"), "{err}");
        Ok(())
    }

    #[test]
    fn lookup_respects_enclosing_case_and_coalesce() -> Result {
        let item = gql_at(row("xs"), gql_to_integer(row("s")));
        let query = gql_return!(input();
            choice=gql_case(row("saved").is_not_null(),row("saved"))
                .when(item.clone().is_not_null(),item.clone()).end(),
            fallback=coalesce(&[row("saved"),item])
        );
        let runner = run(
            query,
            json!([
                {"saved":7,"xs":[10],"s":"bad"},
                {"saved":null,"xs":null,"s":"bad"},
                {"saved":null,"xs":[10],"s":"0"}
            ]),
        )?;
        for key in ["choice", "fallback"] {
            assert_eq!(
                runner
                    .results()
                    .unwrap()
                    .get_column(key)?
                    .i64()?
                    .iter()
                    .collect::<Vec<_>>(),
                [Some(7), None, Some(10)]
            );
        }
        assert_eq!(runner.trace_row(0)?["choice"].case_path, [Some(true)]);
        Ok(())
    }

    #[test]
    fn lookup_selects_elements_without_javascript_property_coercion() -> Result {
        let query = gql_return!(input();
            hit=gql_at(row("xs"), lit("1")),
            miss=coalesce(&[gql_at(row("xs"), lit("01")),lit(99i64)]),
            flag=coalesce(&[gql_at(row("xs"), lit(true)),lit(99i64)]),
            length=gql_at(row("xs"),lit("length")),
            array_key=gql_at(row("xs"),row("key")),
            infinity=gql_at(row("xs"),lit(f64::INFINITY)),
            nan=gql_at(row("xs"),lit(f64::NAN))
        );
        let runner = run(query, json!([{"xs":[10,20],"key":[1]}]))?;
        let frame = runner.results().unwrap();
        for (name, expected) in [("hit", 20), ("miss", 99), ("flag", 99)] {
            assert_eq!(frame.get_column(name)?.i64()?.get(0), Some(expected));
        }
        for name in ["length", "array_key", "infinity", "nan"] {
            assert_eq!(frame.get_column(name)?.i64()?.get(0), None, "{name}");
        }
        Ok(())
    }
}

mod flow_slice {
    use super::*;
    use gds::collections::dataset::dsl::functions::graph::{
        gql_case, gql_map, gql_range, gql_slice_expr, gql_to_integer, gql_to_string,
    };

    #[test]
    fn text_bounds_choose_defaults_before_numeric_conversion() -> Result {
        let source = gql_with!(input(); stop=row("b"));
        let query = gql_return!(source;
            part=gql_to_string(gql_slice_expr(row("xs"),Some(row("a")),Some(gql_var("stop"))))
        );
        let runner = run(
            query,
            json!([
                {"xs":[10,20,30,40],"a":"1","b":"0"},
                {"xs":[10,20,30,40],"a":"1","b":""},
                {"xs":[10,20,30,40],"a":"1","b":" "},
                {"xs":[10,20,30,40],"a":"1.9","b":"3.8"},
                {"xs":[10,20,30,40],"a":"0b1","b":"0x3"},
                {"xs":[10,20,30,40],"a":" -2 ","b":"Infinity"},
                {"xs":[10,20,30,40],"a":"bad","b":"bad"},
                {"xs":[10,20,30,40],"a":"bad","b":null},
                {"xs":[],"a":null,"b":"3"},
                {"xs":null,"a":"2","b":"3"}
            ]),
        )?;
        assert_eq!(
            runner
                .results()
                .unwrap()
                .get_column("part")?
                .str()?
                .iter()
                .collect::<Vec<_>>(),
            [
                Some("[]"),
                Some("[20,30,40]"),
                Some("[]"),
                Some("[20,30]"),
                Some("[20,30]"),
                Some("[30,40]"),
                Some("[]"),
                Some("[10,20,30,40]"),
                Some("[]"),
                None
            ]
        );
        let trace = runner.trace_row(3)?;
        let mut inputs = trace["part"]
            .bindings
            .iter()
            .map(|b| b.reference.property.as_str())
            .collect::<Vec<_>>();
        inputs.sort_unstable();
        assert_eq!(inputs, ["a", "b", "xs"]);
        Ok(())
    }

    #[test]
    fn fractions_truncate_before_counting_from_the_end() -> Result {
        let xs = gql_range(lit(1i64), lit(4i64));
        let query = gql_return!(input();
            part=gql_to_string(gql_slice_expr(xs,Some(row("a")),Some(row("b"))))
        );
        let runner = run(
            query,
            json!([
                {"a":-0.9,"b":3.9},{"a":-2.8,"b":4.9},{"a":-2.9,"b":-0.2},
                {"a":1.9,"b":0.0},{"a":1.9,"b":0.9},{"a":1e30,"b":-1e30},
                {"a":-1e30,"b":1e30},{"a":null,"b":null}
            ]),
        )?;
        assert_eq!(
            runner
                .results()
                .unwrap()
                .get_column("part")?
                .str()?
                .iter()
                .collect::<Vec<_>>(),
            [
                Some("[1,2,3]"),
                Some("[3,4]"),
                Some("[]"),
                Some("[2,3,4]"),
                Some("[]"),
                Some("[]"),
                Some("[1,2,3,4]"),
                Some("[1,2,3,4]")
            ]
        );
        Ok(())
    }

    #[test]
    fn missing_lists_and_nonfinite_bounds_keep_their_types() -> Result {
        let part = |end| gql_to_string(gql_slice_expr(row("xs"), Some(lit(1i64)), Some(end)));
        let query = gql_return!(input();
            fixed=gql_slice(lit(NULL),Some(-1),None),
            missing=gql_slice_expr(row("missing"),None,Some(lit("1"))),
            zero=part(lit(0i64)), flag=part(lit(false)), one=part(lit(true)),
            nan=part(lit(f64::NAN)),low=part(lit(f64::NEG_INFINITY)),high=part(lit(f64::INFINITY)),
            extreme=gql_to_string(gql_slice(row("xs"),Some(i64::MIN),Some(i64::MAX)))
        );
        let runner = run(
            query,
            json!([{"xs":[1,null,3],"missing":null},{"xs":[],"missing":null}]),
        )?;
        let frame = runner.results().unwrap();
        for key in ["fixed", "missing"] {
            assert_eq!(frame.get_column(key)?.list()?.null_count(), 2);
        }
        for (key, want) in [
            ("zero", "[null,3]"),
            ("flag", "[null,3]"),
            ("one", "[]"),
            ("nan", "[null,3]"),
            ("low", "[]"),
            ("high", "[null,3]"),
            ("extreme", "[1,null,3]"),
        ] {
            assert_eq!(
                frame.get_column(key)?.str()?.iter().collect::<Vec<_>>(),
                [Some(want), Some("[]")],
                "{key}"
            );
        }
        Ok(())
    }

    #[test]
    fn nested_slices_and_strict_bounds_follow_branch_selection() -> Result {
        let slice = gql_slice_expr(row("xs"), None, Some(gql_to_integer(row("s"))));
        let query = gql_return!(input();
            choice=gql_to_string(gql_case(row("skip"),row("xs")).otherwise(slice)),
            nested=gql_to_string(gql_map(row("bounds"),|end|gql_slice_expr(row("xs"),Some(lit(1i64)),Some(end))))
        );
        let runner = run(
            query.clone(),
            json!([
                {"xs":[10,20,30],"skip":true,"s":"bad","bounds":["0","","2"]},
                {"xs":[10,20,30],"skip":false,"s":"2","bounds":[]}
            ]),
        )?;
        let frame = runner.results().unwrap();
        assert_eq!(
            frame
                .get_column("choice")?
                .str()?
                .iter()
                .collect::<Vec<_>>(),
            [Some("[10,20,30]"), Some("[10,20]")]
        );
        assert_eq!(
            frame.get_column("nested")?.str()?.get(0),
            Some("[[],[20,30],[20]]")
        );
        let err = execute(
            query,
            json!([{"xs":[10,20],"skip":false,"s":"bad","bounds":["0"]}]),
        )
        .err()
        .expect("selected conversion");
        assert!(err.to_string().contains("bad"), "{err}");
        Ok(())
    }

    #[test]
    fn collection_bounds_fail_only_when_selected() -> Result {
        use gds::collections::dataframe::coalesce;
        let slice = gql_slice_expr(row("xs"), None, Some(row("key")));
        let query = gql_return!(input();
            value=gql_to_string(coalesce(&[row("saved"),slice,row("xs")]))
        );
        let runner = run(
            query.clone(),
            json!([
                {"xs":[1,2],"key":[1],"saved":[9]},
                {"xs":[1,2],"key":null,"saved":null}
            ]),
        )?;
        assert_eq!(
            runner
                .results()
                .unwrap()
                .get_column("value")?
                .str()?
                .iter()
                .collect::<Vec<_>>(),
            [Some("[9]"), Some("[1,2]")]
        );
        let err = execute(
            query,
            json!([
                {"xs":[1,2],"key":null,"saved":[9]},
                {"xs":[1,2],"key":[1],"saved":null}
            ]),
        )
        .err()
        .expect("array as a slice bound");
        assert!(err.to_string().contains("slice bounds"), "{err}");
        Ok(())
    }
}

mod flow_sum {
    use super::*;
    use gds::collections::dataframe::coalesce;
    use gds::collections::dataset::dsl::functions::graph::{
        gql_case, gql_map, gql_sum, gql_sum_where, gql_to_integer, gql_to_string,
    };

    #[test]
    fn filter_precedes_strict_projection_and_preserves_occurrences() -> Result {
        let source = gql_with!(input(); skip=row("skip"));
        let query = gql_return!(source;
            total=gql_sum_where(row("xs"), |x|x.neq(gql_var("skip")),gql_to_integer),
            count=gql_sum(row("xs"),|_|lit(1i64))
        );
        let runner = run(
            query.clone(),
            json!([
                {"xs":["2","bad","3","2",null],"skip":"bad"},
                {"xs":["bad"],"skip":"bad"},{"xs":[],"skip":"bad"}
            ]),
        )?;
        let frame = runner.results().unwrap();
        assert_eq!(
            frame.get_column("total")?.i64()?.iter().collect::<Vec<_>>(),
            [Some(7), Some(0), Some(0)]
        );
        let count = frame.get_column("count")?.cast(&DataType::Int64)?;
        assert_eq!(
            count.i64()?.iter().collect::<Vec<_>>(),
            [Some(5), Some(1), Some(0)]
        );
        let trace = runner.trace_row(0)?;
        let mut inputs = trace["total"]
            .bindings
            .iter()
            .map(|b| b.reference.property.as_str())
            .collect::<Vec<_>>();
        inputs.sort_unstable();
        assert_eq!(inputs, ["skip", "xs"]);
        let err = execute(query, json!([{"xs":["bad"],"skip":"keep"}]))
            .err()
            .expect("selected invalid number");
        assert!(err.to_string().contains("bad"), "{err}");
        Ok(())
    }

    #[test]
    fn only_selected_sums_require_a_present_list() -> Result {
        let total = gql_sum(row("xs"), |x| x);
        let query = gql_return!(input();
            choice=gql_case(row("saved").is_not_null(),row("saved"))
                .when(total.clone().gt(lit(0i64)),total.clone()).otherwise(lit(0i64)),
            fallback=coalesce(&[row("saved"),total,lit(-1i64)])
        );
        let runner = run(
            query.clone(),
            json!([
                {"saved":7,"xs":null},{"saved":null,"xs":[1,null,2]},
                {"saved":null,"xs":[]},{"saved":null,"xs":[null,null]}
            ]),
        )?;
        for key in ["choice", "fallback"] {
            assert_eq!(
                runner
                    .results()
                    .unwrap()
                    .get_column(key)?
                    .i64()?
                    .iter()
                    .collect::<Vec<_>>(),
                [Some(7), Some(3), Some(0), Some(0)]
            );
        }
        assert_eq!(runner.trace_row(0)?["choice"].case_path, [Some(true)]);
        let err = execute(
            query,
            json!([{"saved":7,"xs":[1]},{"saved":null,"xs":null}]),
        )
        .err()
        .expect("missing input must fail");
        assert!(
            err.to_string().contains("invalid null list for sum"),
            "{err}"
        );
        Ok(())
    }

    #[test]
    fn untyped_nulls_and_non_lists_are_checked_on_their_branch() -> Result {
        for items in [lit(NULL), row("missing"), row("text")] {
            let sum = gql_sum_where(items, |x| x.is_not_null(), |x| x);
            let query = gql_return!(input(); total=coalesce(&[row("saved"),sum]));
            let runner = run(
                query.clone(),
                json!([{"saved":7,"missing":null,"text":"abc"}]),
            )?;
            assert_eq!(
                runner.results().unwrap().get_column("total")?.i64()?.get(0),
                Some(7)
            );
            assert!(execute(query, json!([{"saved":null,"missing":null,"text":"abc"}])).is_err());
        }
        Ok(())
    }

    #[test]
    fn conditional_sums_inside_list_scopes_preserve_positions() -> Result {
        let query = gql_return!(input();
            totals=gql_to_string(gql_map(row("groups"), |xs|
                gql_case(xs.clone().is_null(),lit(-1i64)).otherwise(gql_sum(xs, |x|x))))
        );
        let runner = run(
            query,
            json!([{"groups":[null,[],[1,null,2],[4,4]]},{"groups":[]}]),
        )?;
        assert_eq!(
            runner
                .results()
                .unwrap()
                .get_column("totals")?
                .str()?
                .iter()
                .collect::<Vec<_>>(),
            [Some("[-1,0,3,8]"), Some("[]")]
        );
        Ok(())
    }

    #[test]
    fn empty_filter_skips_even_a_constant_failed_conversion() -> Result {
        let query = gql_return!(input();
            total=gql_sum_where(row("xs"), |x|x.gt(lit(2i64)), |_|gql_to_integer(lit("bad")))
        );
        let runner = run(query.clone(), json!([{"xs":[1,2]},{"xs":[]}]))?;
        assert_eq!(
            runner
                .results()
                .unwrap()
                .get_column("total")?
                .i64()?
                .iter()
                .collect::<Vec<_>>(),
            [Some(0), Some(0)]
        );
        let err = execute(query, json!([{"xs":[3]}]))
            .err()
            .expect("projection reached");
        assert!(err.to_string().contains("bad"), "{err}");
        Ok(())
    }
}

mod flow_predicates {
    use super::*;
    use gds::collections::dataset::dsl::functions::graph::{
        gql_all, gql_any, gql_case, gql_map, gql_none, gql_single, gql_to_integer, gql_to_string,
    };

    fn positive(x: GDSExpr) -> GDSExpr {
        gql_to_integer(x).gt(lit(0i64))
    }

    #[test]
    fn missing_empty_and_unknown_elements_have_distinct_truth_tables() -> Result {
        for items in [lit(NULL), row("missing"), row("xs")] {
            let query = gql_return!(input();
                some=gql_any(items.clone(),positive),every=gql_all(items.clone(),positive),
                absent=gql_none(items.clone(),positive),one=gql_single(items.clone(),positive)
            );
            let runner = run(
                query,
                json!([{"xs":null,"missing":null},{"xs":[],"missing":null}]),
            )?;
            for (key, value) in [
                ("some", false),
                ("every", true),
                ("absent", true),
                ("one", false),
            ] {
                assert_eq!(
                    runner
                        .results()
                        .unwrap()
                        .get_column(key)?
                        .bool()?
                        .iter()
                        .collect::<Vec<_>>(),
                    [Some(value); 2],
                    "{key}"
                );
            }
        }
        let query = gql_return!(input();
            some=gql_any(row("xs"),positive), every=gql_all(row("xs"),positive),
            absent=gql_none(row("xs"),positive),one=gql_single(row("xs"),positive)
        );
        let runner = run(
            query,
            json!([{"xs":[null]},{"xs":[null,"1"]},{"xs":["1","1"]}]),
        )?;
        for (key, expected) in [
            ("some", [false, true, true]),
            ("every", [false, false, true]),
            ("absent", [true, false, false]),
            ("one", [false, true, false]),
        ] {
            assert_eq!(
                runner
                    .results()
                    .unwrap()
                    .get_column(key)?
                    .bool()?
                    .iter()
                    .collect::<Vec<_>>(),
                expected.map(Some),
                "{key}"
            );
        }
        Ok(())
    }

    #[test]
    fn errors_after_a_decision_are_skipped_in_each_row() -> Result {
        let query = gql_return!(input();
            some=gql_any(row("xs"),positive),every=gql_all(row("xs"),positive),
            absent=gql_none(row("xs"),positive),one=gql_single(row("xs"),positive)
        );
        let runner = run(
            query,
            json!([
                {"xs":["0","1","1","bad"]},{"xs":["1","0","2","bad"]},
                {"xs":["1","2",null,"bad"]},{"xs":["0"]},{"xs":["1"]},{"xs":null}
            ]),
        )?;
        for (key, expected) in [
            ("some", [true, true, true, false, true, false]),
            ("every", [false, false, false, false, true, true]),
            ("absent", [false, false, false, true, false, true]),
            ("one", [false, false, false, false, true, false]),
        ] {
            assert_eq!(
                runner
                    .results()
                    .unwrap()
                    .get_column(key)?
                    .bool()?
                    .iter()
                    .collect::<Vec<_>>(),
                expected.map(Some),
                "{key}"
            );
            assert_eq!(
                runner.trace_row(0)?[key].bindings[0].reference.property,
                "xs"
            );
        }
        Ok(())
    }

    #[test]
    fn reached_conversion_errors_are_never_swallowed() {
        for (expr, xs) in [
            (gql_any(row("xs"), positive), json!(["0", "bad", "1"])),
            (gql_none(row("xs"), positive), json!(["bad", "1"])),
            (gql_all(row("xs"), positive), json!(["1", "bad", "0"])),
            (gql_single(row("xs"), positive), json!(["1", "bad", "1"])),
        ] {
            let err = execute(gql_return!(input(); flag=expr), json!([{"xs":xs}]))
                .err()
                .expect("reached invalid text");
            assert!(err.to_string().contains("bad"), "{err}");
        }
    }

    #[test]
    fn nested_and_correlated_tests_stop_independently() -> Result {
        let source = gql_with!(input(); floor=row("limit"));
        let query = gql_return!(source;
            hits=gql_to_string(gql_map(row("groups"), |xs|gql_any(xs,|x|gql_to_integer(x).gt(gql_var("floor"))))),
            chosen=gql_case(row("skip"),lit(false)).otherwise(gql_any(row("xs"),positive))
        );
        let runner = run(
            query,
            json!([
                {"groups":[["2","bad"],["0"],[],null],"limit":1,"skip":true,"xs":["bad"]},
                {"groups":[["2","3","bad"],["2"]],"limit":2,"skip":false,"xs":["1","bad"]}
            ]),
        )?;
        let frame = runner.results().unwrap();
        assert_eq!(
            frame.get_column("hits")?.str()?.iter().collect::<Vec<_>>(),
            [Some("[true,false,false,false]"), Some("[true,false]")]
        );
        assert_eq!(
            frame
                .get_column("chosen")?
                .bool()?
                .iter()
                .collect::<Vec<_>>(),
            [Some(false), Some(true)]
        );
        Ok(())
    }
}

mod flow_membership {
    use super::*;
    use gds::collections::dataset::dsl::functions::graph::{
        gql_case, gql_in_strict, gql_map, gql_to_integer, gql_to_string,
    };

    #[test]
    fn null_elements_match_but_a_missing_list_stays_unknown() -> Result {
        let member = gql_in(row("x"), row("xs"));
        let query = gql_return!(input();
            present=member.clone(),absent=member.clone().not(),
            has_null=gql_in(lit(NULL),row("xs")),
            missing=gql_in(row("x"),lit(NULL))
        );
        let rows = json!([
            {"x":2,"xs":[1,null]},{"x":2,"xs":[null,2]},
            {"x":null,"xs":[null]},{"x":null,"xs":[1]},
            {"x":null,"xs":[]},{"x":2,"xs":null}
        ]);
        let runner = run(query, rows.clone())?;
        let (t, f) = (Some(true), Some(false));
        let expected = [f, t, t, f, f, None];
        for (name, want) in [
            ("present", expected),
            ("absent", expected.map(|x| x.map(|v| !v))),
            ("has_null", [t, t, t, f, f, None]),
            ("missing", [None; 6]),
        ] {
            assert_eq!(
                runner
                    .results()
                    .unwrap()
                    .get_column(name)?
                    .bool()?
                    .iter()
                    .collect::<Vec<_>>(),
                want,
                "{name}"
            );
        }
        assert_eq!(runner.trace_row(1)?["present"].bindings.len(), 2);
        let filtered = run(
            gql_return!(input().where_expr(member.not()); x=row("x")),
            rows,
        )?;
        assert_eq!(filtered.results().unwrap().height(), 3);
        Ok(())
    }

    #[test]
    fn mixed_membership_compares_numbers_without_coercing_text_or_booleans() -> Result {
        let source = gql_with!(input(); values=row("numbers"));
        let query = gql_return!(source;
            numeric=gql_in(row("x"),gql_var("values")),
            words=gql_in(row("x"),row("words")),
            flag=gql_in(lit(true),row("ints")),
            mixed=gql_to_string(gql_map(row("ints"),|x|gql_in(x,row("words"))))
        );
        let runner = run(
            query,
            json!([
                {"x":1,"numbers":[1.0],"words":["1"],"ints":[1]},
                {"x":2,"numbers":[2.5],"words":["2",null],"ints":[2,null]},
                {"x":null,"numbers":[null],"words":[null],"ints":[]},
                {"x":9007199254740993_i64,"numbers":[9007199254740992.0],"words":[],"ints":[0]}
            ]),
        )?;
        let frame = runner.results().unwrap();
        for (name, want) in [
            ("numeric", [true, false, true, false]),
            ("words", [false, false, true, false]),
            ("flag", [false; 4]),
        ] {
            assert_eq!(
                frame.get_column(name)?.bool()?.iter().collect::<Vec<_>>(),
                want.map(Some),
                "{name}"
            );
        }
        assert_eq!(
            frame.get_column("mixed")?.str()?.iter().collect::<Vec<_>>(),
            [
                Some("[false]"),
                Some("[false,true]"),
                Some("[]"),
                Some("[false]")
            ]
        );
        Ok(())
    }

    #[test]
    fn strict_membership_checks_only_selected_lists() -> Result {
        use gds::collections::dataframe::coalesce;
        let member = gql_in_strict(row("x"), row("xs"));
        let query = gql_return!(input();
            choice=gql_case(row("saved").is_not_null(),row("saved")).otherwise(member.clone()),
            fallback=coalesce(&[row("saved"),member])
        );
        let rows = json!([
            {"saved":true,"x":1,"xs":null},
            {"saved":null,"x":1,"xs":[null,1]},
            {"saved":null,"x":2,"xs":[]}
        ]);
        let runner = run(query.clone(), rows.clone())?;
        for name in ["choice", "fallback"] {
            assert_eq!(
                runner
                    .results()
                    .unwrap()
                    .get_column(name)?
                    .bool()?
                    .iter()
                    .collect::<Vec<_>>(),
                [Some(true), Some(true), Some(false)]
            );
        }
        let mut invalid = rows;
        invalid[0]["saved"] = Value::Null;
        assert!(execute(query, invalid).is_err());
        for items in [lit(NULL), lit("abc")] {
            let missing = gql_in_strict(gql_to_integer(lit("bad")), items).not();
            let query = gql_return!(input(); flag=coalesce(&[row("saved"),missing]));
            run(query.clone(), json!([{"saved":true}]))?;
            let err = execute(query, json!([{"saved":null}]))
                .err()
                .expect("expected an invalid right operand");
            assert!(
                err.to_string()
                    .contains("right operand of IN must be a list"),
                "{err}"
            );
        }
        Ok(())
    }

    #[test]
    fn missing_list_skips_conversion_but_empty_list_evaluates_it() -> Result {
        let query = gql_return!(input(); found=gql_in(gql_to_integer(row("x")),row("xs")));
        let runner = run(
            query.clone(),
            json!([{"x":"bad","xs":null},{"x":"2","xs":[2]}]),
        )?;
        assert_eq!(
            runner
                .results()
                .unwrap()
                .get_column("found")?
                .bool()?
                .iter()
                .collect::<Vec<_>>(),
            [None, Some(true)]
        );
        assert!(execute(query, json!([{"x":"bad","xs":[]}])).is_err());
        assert!(execute(
            gql_return!(input(); found=gql_in(lit(1i64),lit("abc"))),
            json!([{"x":1}])
        )
        .is_err());
        Ok(())
    }

    #[test]
    fn strict_and_nullable_membership_agree_on_present_lists() -> Result {
        let query = gql_return!(input();
            strict = gql_in_strict(row("x"),row("xs")).not(),
            nullable = gql_in(row("x"),row("xs")).not(),
            cypher = cypher::in_list(row("x"),row("xs")).not(),
            nested = gql_in_strict(row("xs"),row("groups"))
        );
        let runner = run(
            query,
            json!([
                {"x":null,"xs":[null],"groups":[[null]]},
                {"x":2,"xs":[1,null],"groups":[[1,null]]},
                {"x":null,"xs":[],"groups":[[1]]}
            ]),
        )?;
        let expected = [Some(false), Some(true), Some(true)];
        for (name, want) in [
            ("strict", expected),
            ("nullable", expected),
            ("cypher", [None, None, Some(true)]),
            ("nested", [Some(true), Some(true), Some(false)]),
        ] {
            assert_eq!(
                runner
                    .results()
                    .unwrap()
                    .get_column(name)?
                    .bool()?
                    .iter()
                    .collect::<Vec<_>>(),
                want,
                "{name}"
            );
        }
        Ok(())
    }

    #[test]
    fn nan_and_both_zeroes_are_members() -> Result {
        use gds::collections::dataframe::concat_list;
        let values = concat_list(&[lit(f64::NAN), lit(-0.0f64)])?;
        let query = gql_return!(input();
            nan=gql_in(lit(f64::NAN),values.clone()),
            zero=gql_in(lit(0.0f64),values.clone()),
            miss=gql_in(lit(1.0f64),values)
        );
        let runner = run(query, json!([{"x":1}]))?;
        for (name, expected) in [("nan", true), ("zero", true), ("miss", false)] {
            assert_eq!(
                runner.results().unwrap().get_column(name)?.bool()?.get(0),
                Some(expected),
                "{name}"
            );
        }
        Ok(())
    }
}

mod flow_comprehension {
    use super::*;
    use gds::collections::dataset::dsl::functions::graph::{
        gql_case, gql_comprehension, gql_filter, gql_map, gql_to_integer, gql_to_string,
    };

    fn assert_lists(runner: &Runner, name: &str, expected: &[Option<&str>]) -> Result {
        assert_eq!(
            runner
                .results()
                .unwrap()
                .get_column(name)?
                .str()?
                .iter()
                .collect::<Vec<_>>(),
            expected,
            "{name}"
        );
        Ok(())
    }

    #[test]
    fn rejected_values_never_reach_the_conversion() -> Result {
        let kept = gql_filter(row("xs"), |x| x.clone().neq(row("skip")).or(x.is_null()));
        let query = gql_return!(input();
            values = gql_to_string(gql_map(kept, gql_to_integer))
        );
        let mut rows = json!([
            {"xs":["1","bad","3"],"skip":"bad"},
            {"xs":["2",null,"bad","2"],"skip":"bad"},
            {"xs":["bad"],"skip":"bad"},{"xs":[],"skip":"bad"},{"xs":null,"skip":"bad"}
        ]);
        let runner = run(query.clone(), rows.clone())?;
        assert_lists(
            &runner,
            "values",
            &[
                Some("[1,3]"),
                Some("[2,null,2]"),
                Some("[]"),
                Some("[]"),
                None,
            ],
        )?;
        assert_eq!(runner.trace_row(0)?["values"].bindings.len(), 2);
        rows[0]["skip"] = json!("3");
        assert!(execute(query, rows).is_err());
        Ok(())
    }

    #[test]
    fn null_sources_and_unused_non_lists_remain_nullable() -> Result {
        let query = gql_return!(input();
            literal=gql_to_string(gql_map(lit(NULL),|x|x)),
            column=gql_to_string(gql_filter(row("xs"),|x|x.is_null())),
            skipped=gql_to_string(gql_case(row("ok"),row("fallback"))
                .otherwise(gql_map(row("text"),gql_to_integer)))
        );
        let rows = json!([{"xs":null,"ok":true,"text":"bad","fallback":[1]}]);
        let runner = run(query, rows)?;
        assert_lists(&runner, "literal", &[None])?;
        assert_lists(&runner, "column", &[None])?;
        assert_lists(&runner, "skipped", &[Some("[1]")])
    }

    #[test]
    fn constants_follow_element_count_and_null_predicates_reject() -> Result {
        let query = gql_return!(input();
            accepted=gql_to_string(gql_map(gql_filter(row("xs"),|_|lit(true)),|_|lit(1i64))),
            unknown=gql_to_string(gql_filter(row("xs"),|_|lit(NULL))),
            missing=gql_to_string(gql_filter(row("xs"),|x|x.is_null()))
        );
        let runner = run(query, json!([{"xs":[null,2,null,4]},{"xs":[]},{"xs":null}]))?;
        assert_lists(&runner, "accepted", &[Some("[1,1,1,1]"), Some("[]"), None])?;
        assert_lists(&runner, "unknown", &[Some("[]"), Some("[]"), None])?;
        assert_lists(&runner, "missing", &[Some("[null,null]"), Some("[]"), None])
    }

    #[test]
    fn no_survivors_skip_a_constant_conversion() -> Result {
        let query = gql_return!(input();
            values=gql_to_string(gql_map(gql_filter(row("xs"),|x|x.gt(lit(0i64))),|_|gql_to_integer(lit("bad"))))
        );
        let runner = run(query.clone(), json!([{"xs":[0,-1]},{"xs":[]}]))?;
        assert_lists(&runner, "values", &[Some("[]"), Some("[]")])?;
        assert!(execute(query, json!([{"xs":[1]}])).is_err());
        Ok(())
    }

    #[test]
    fn strict_comprehension_checks_only_reached_rows() -> Result {
        use gds::collections::dataframe::coalesce;
        let values = gql_comprehension(row("xs"), |x| x.neq(lit("bad")), gql_to_integer);
        let query = gql_return!(input();
            choice=gql_to_string(gql_case(row("saved").is_not_null(),row("saved")).otherwise(values.clone())),
            fallback=gql_to_string(coalesce(&[row("saved"),values]))
        );
        let mut rows = json!([
            {"xs":null,"saved":[0]},
            {"xs":["1","bad","3"],"saved":null},
            {"xs":["bad"],"saved":null},
            {"xs":[],"saved":null}
        ]);
        let runner = run(query.clone(), rows.clone())?;
        for name in ["choice", "fallback"] {
            assert_lists(
                &runner,
                name,
                &[Some("[0]"), Some("[1,3]"), Some("[]"), Some("[]")],
            )?;
        }
        rows[0]["saved"] = Value::Null;
        let error = execute(query, rows)
            .err()
            .expect("expected missing list to fail");
        assert!(
            error
                .to_string()
                .contains("expected a list for comprehension"),
            "{error}"
        );
        for items in [lit(NULL), lit("abc")] {
            let invalid = gql_comprehension(items, |_| lit(true), |x| x);
            let query =
                gql_return!(input(); values=gql_to_string(coalesce(&[row("saved"),invalid])));
            let runner = run(query.clone(), json!([{"saved":[0]}]))?;
            assert_lists(&runner, "values", &[Some("[0]")])?;
            assert!(execute(query, json!([{"saved":null}])).is_err());
        }
        Ok(())
    }

    #[test]
    fn nested_comprehensions_capture_outer_threshold_and_preserve_duplicates() -> Result {
        let query = gql_return!(input();
            groups=gql_to_string(gql_map(row("limits"),|limit|
                gql_comprehension(row("xs"), |x|x.gt(limit.clone()), |x|x-limit.clone())))
        );
        let runner = run(
            query,
            json!([
                {"limits":[0,2,3],"xs":[2,null,3,2]},
                {"limits":[],"xs":null}
            ]),
        )?;
        assert_lists(&runner, "groups", &[Some("[[2,3,2],[1],[]]"), Some("[]")])?;
        assert_eq!(runner.trace_row(0)?["groups"].bindings.len(), 2);
        Ok(())
    }
}

mod string_predicates {
    use super::*;
    use gds::collections::dataframe::coalesce;
    use gds::collections::dataset::dsl::functions::graph::{
        gql_case, gql_comprehension, gql_contains, gql_ends_with, gql_starts_with, gql_to_integer,
        gql_to_string,
    };

    type Predicate = fn(GDSExpr, GDSExpr) -> GDSExpr;
    const OPERATORS: [(&str, Predicate, Predicate); 3] = [
        ("CONTAINS", gql_contains, cypher::contains),
        ("STARTS WITH", gql_starts_with, cypher::starts_with),
        ("ENDS WITH", gql_ends_with, cypher::ends_with),
    ];

    fn check(runner: &Runner, name: &str, expected: &[Option<bool>]) -> Result {
        let values = runner.results().unwrap().get_column(name)?;
        assert_eq!(
            values.bool()?.iter().collect::<Vec<_>>(),
            expected,
            "{name}"
        );
        Ok(())
    }

    #[test]
    fn literal_matches_are_case_sensitive_and_negation_preserves_null() -> Result {
        let rows = json!([
            {"s":"a.b","p":"."},{"s":"abc","p":"."},{"s":"[abc","p":"["},
            {"s":"a😀","p":"😀"},{"s":"Logic","p":"logic"},{"s":"x","p":""},
            {"s":"","p":""},{"s":"","p":"x"},{"s":"e\u{301}","p":"é"},
            {"s":null,"p":""},{"s":"x","p":null},{"s":null,"p":null}
        ]);
        let (t, f, n) = (Some(true), Some(false), None);
        let expected = [
            [t, f, t, t, f, t, t, f, f, n, n, n],
            [f, f, t, f, f, t, t, f, f, n, n, n],
            [f, f, f, t, f, t, t, f, f, n, n, n],
        ];
        for ((_, flow, cypher), want) in OPERATORS.into_iter().zip(expected) {
            let a = flow(row("s"), row("p"));
            let b = cypher(row("s"), row("p"));
            let query = gql_return!(input();
                yes=a.clone(),no=a.not(),c9=b.clone(),inverse=b.not()
            );
            let runner = run(query, rows.clone())?;
            for col in ["yes", "c9"] {
                check(&runner, col, &want)?;
            }
            for col in ["no", "inverse"] {
                check(&runner, col, &want.map(|v| v.map(|b| !b)))?;
            }
            assert_eq!(runner.trace_row(0)?["yes"].bindings.len(), 2);
        }
        Ok(())
    }

    #[test]
    fn scalar_text_and_row_terms_broadcast_in_both_directions() -> Result {
        let named = gql_with!(input(); name=row("name"),term=row("term"));
        let query = gql_return!(named;
            infix=gql_contains(lit("a.b"),gql_var("term")),
            prefix=gql_starts_with(lit("a.b"),gql_var("term")),
            suffix=gql_ends_with(lit("a.b"),gql_var("term")),
            dot=gql_contains(gql_var("name"),lit(".")),
            bracket=gql_contains(gql_var("name"),lit("[")),
            empty=gql_ends_with(gql_var("name"),lit(""))
        );
        let runner = run(
            query,
            json!([
                {"name":"abc","term":"a"},{"name":"a.b","term":"."},
                {"name":"[b","term":"b"},{"name":null,"term":null}
            ]),
        )?;
        let (t, f, n) = (Some(true), Some(false), None);
        for (col, want) in [
            ("infix", [t, t, t, n]),
            ("prefix", [t, f, f, n]),
            ("suffix", [f, f, t, n]),
            ("dot", [f, t, f, n]),
            ("bracket", [f, f, t, n]),
            ("empty", [t, t, t, n]),
        ] {
            check(&runner, col, &want)?;
        }
        Ok(())
    }

    #[test]
    fn null_precedes_type_checks_and_only_flow_rejects_present_non_strings() -> Result {
        for (op, flow, cypher) in OPERATORS {
            let query = gql_return!(input();
                missing=flow(lit(NULL),lit(42i64)),
                unknown=flow(lit(false),row("missing")).not(),
                mixed=flow(row("number"),row("text")),
                left=cypher(lit(42i64),lit("42")),
                right=cypher(lit("true"),lit(true)).not()
            );
            let runner = run(
                query,
                json!([
                    {"missing":null,"number":1,"text":null},
                    {"missing":null,"number":null,"text":"1"}
                ]),
            )?;
            for col in ["missing", "unknown", "mixed", "left", "right"] {
                check(&runner, col, &[None, None])?;
            }
            for expr in [
                flow(lit(42i64), lit("42")),
                flow(lit("true"), lit(true)).not(),
            ] {
                let err = execute(gql_return!(input(); bad=expr), json!([{"id":1}]))
                    .err()
                    .expect("invalid operand");
                assert!(
                    err.to_string()
                        .contains(&format!("{op} requires string operands")),
                    "{err}"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn case_and_coalesce_guard_type_checks_but_selected_inputs_both_run() -> Result {
        for (_, flow, _) in OPERATORS {
            let invalid = flow(row("s"), row("number"));
            let query = gql_return!(input();
                choice=gql_case(row("saved").is_not_null(),row("saved")).otherwise(invalid.clone()),
                fallback=coalesce(&[row("saved"),invalid,lit(false)])
            );
            let mut rows = json!([
                {"s":"x","number":1,"saved":true},{"s":null,"number":2,"saved":null}
            ]);
            let runner = run(query.clone(), rows.clone())?;
            check(&runner, "choice", &[Some(true), None])?;
            check(&runner, "fallback", &[Some(true), Some(false)])?;
            rows[1]["s"] = json!("y");
            assert!(execute(query, rows).is_err());
            let both = gql_return!(input(); test=flow(lit(NULL),gql_to_integer(row("bad"))));
            assert!(execute(both, json!([{"bad":"oops"}])).is_err());
        }
        Ok(())
    }

    #[test]
    fn where_and_comprehensions_share_literal_search_and_row_scope() -> Result {
        let keep =
            gql_starts_with(row("name"), lit("Jo")).and(gql_ends_with(row("name"), lit("s")).not());
        let query = gql_return!(input().where_expr(keep);
            name=row("name"),
            hits=gql_to_string(gql_comprehension(row("words"),|x|gql_contains(x,row("term")), |x|x))
        );
        let runner = run(
            query,
            json!([
                {"name":"John","words":["abc","a.b",null,"c."],"term":"."},
                {"name":"Mark","words":[],"term":"x"},
                {"name":"Jonathan","words":["[a]","a","[a]"],"term":"["},
                {"name":"Jones","words":[],"term":""},
                {"name":null,"words":[],"term":""}
            ]),
        )?;
        let frame = runner.results().unwrap();
        assert_eq!(
            frame.get_column("name")?.str()?.iter().collect::<Vec<_>>(),
            [Some("John"), Some("Jonathan")]
        );
        assert_eq!(
            frame.get_column("hits")?.str()?.iter().collect::<Vec<_>>(),
            [Some(r#"["a.b","c."]"#), Some(r#"["[a]","[a]"]"#)]
        );
        assert_eq!(runner.trace_row(1)?["hits"].bindings.len(), 2);
        Ok(())
    }
}

#[path = "gql_opencypher/operators.rs"]
mod operator_review;
