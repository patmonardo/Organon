//! Check operators independently of the function catalog. run() also reloads each plan.
use super::*;
use gds::collections::dataset::dsl::functions::graph::{
    gql_and, gql_any, gql_case, gql_map, gql_not, gql_or, gql_to_integer, gql_to_json,
    gql_to_string, gql_truthy,
};

fn flags(runner: &Runner, name: &str, expected: &[Option<bool>]) -> Result {
    let col = runner.results().unwrap().get_column(name)?;
    assert_eq!(col.bool()?.iter().collect::<Vec<_>>(), expected, "{name}");
    Ok(())
}

#[test]
fn truth_tables_and_where_keep_the_dialects_distinct() -> Result {
    let (t, f, n) = (Some(true), Some(false), None);
    let rows = Value::Array(
        [t, f, n]
            .into_iter()
            .flat_map(|a| [t, f, n].map(|b| json!({"a":a,"b":b})))
            .collect(),
    );
    let query = gql_return!(input();
        both=gql_and(row("a"),row("b")),either=gql_or(row("a"),row("b")),inverse=gql_not(row("a")),
        c_and=cypher::and(row("a"),row("b")),c_or=cypher::or(row("a"),row("b")),
        c_xor=cypher::xor(row("a"),row("b")),c_not=cypher::not(row("a"))
    );
    let runner = run(query, rows.clone())?;
    for (name, want) in [
        ("both", [t, f, f, f, f, f, f, f, f]),
        ("either", [t, t, t, t, f, f, t, f, f]),
        ("inverse", [f, f, f, t, t, t, t, t, t]),
        ("c_and", [t, f, n, f, f, f, n, f, n]),
        ("c_or", [t, t, t, t, f, n, t, n, n]),
        ("c_xor", [f, t, n, t, f, n, n, n, n]),
        ("c_not", [f, f, f, t, t, t, n, n, n]),
    ] {
        flags(&runner, name, &want)?;
    }
    assert_eq!(runner.trace_row(2)?["both"].bindings.len(), 2);
    for (predicate, count) in [(gql_not(row("a")), 6), (cypher::not(row("a")), 3)] {
        let selected = run(
            gql_return!(input().where_expr(predicate); a=row("a")),
            rows.clone(),
        )?;
        assert_eq!(selected.results().unwrap().height(), count);
    }
    Ok(())
}

#[test]
fn flow_truthiness_is_explicit_and_cypher_checks_boolean_operands() -> Result {
    let query = gql_return!(input();
        number=gql_truthy(row("num")),word=gql_truthy(row("word")),array=gql_truthy(row("xs")),
        nan=gql_not(lit(f64::NAN)),missing=gql_not(lit(NULL)),unknown=cypher::not(lit(NULL))
    );
    let runner = run(
        query,
        json!([{"num":0,"word":"","xs":[]},{"num":-1,"word":"false","xs":[1]},{"num":null,"word":null,"xs":null}]),
    )?;
    for name in ["number", "word"] {
        flags(&runner, name, &[Some(false), Some(true), Some(false)])?;
    }
    flags(&runner, "array", &[Some(true), Some(true), Some(false)])?;
    for name in ["nan", "missing"] {
        flags(&runner, name, &[Some(true); 3])?;
    }
    flags(&runner, "unknown", &[None; 3])?;
    assert!(execute(
        gql_return!(input(); invalid=cypher::not(row("x"))),
        json!([{"x":1}])
    )
    .is_err());
    Ok(())
}

#[test]
fn only_decisive_left_operands_skip_the_right_conversion() -> Result {
    let positive = || gql_to_integer(row("text")).gt(lit(0i64));
    let query = gql_return!(input();
        both=gql_and(row("go"),positive()),either=gql_or(gql_not(row("go")),positive()),
        case_value=gql_case(row("go"),cypher::and(row("go"),positive())).otherwise(lit(false))
    );
    let rows = json!([{"go":false,"text":"bad"},{"go":true,"text":"1"},{"go":null,"text":"bad"}]);
    let runner = run(query.clone(), rows.clone())?;
    flags(&runner, "both", &[Some(false), Some(true), Some(false)])?;
    flags(&runner, "either", &[Some(true); 3])?;
    let selected = run(
        gql_return!(input().where_expr(gql_and(row("go"),positive())); value=row("text")),
        rows,
    )?;
    assert_eq!(selected.results().unwrap().height(), 1);
    assert!(execute(query, json!([{"go":true,"text":"bad"}])).is_err());
    let query = gql_return!(input(); conjunction=cypher::and(row("go"),positive()),
        disjunction=cypher::or(cypher::not(row("go")),positive()));
    let runner = run(
        query.clone(),
        json!([{"go":false,"text":"bad"},{"go":null,"text":"0"},{"go":null,"text":"1"}]),
    )?;
    flags(&runner, "conjunction", &[Some(false), Some(false), None])?;
    flags(&runner, "disjunction", &[Some(true), None, Some(true)])?;
    assert!(execute(query, json!([{"go":null,"text":"bad"}])).is_err());
    Ok(())
}

#[test]
fn nested_list_and_json_probes_only_suppress_unreached_errors() -> Result {
    let values = gql_map(row("xs"), |x| {
        gql_and(x.clone().neq(lit("bad")), gql_to_integer(x).gt(lit(0i64)))
    });
    let decoded = gql_any(row("docs"), |x| {
        gql_to_json(x, DataType::Int64).gt(lit(0i64))
    });
    let query = gql_return!(input(); values=gql_to_string(values),found=decoded);
    let rows = json!([{"xs":["bad","1","-2"],"docs":["1","bad"]},{"xs":[],"docs":["0","2"]}]);
    let runner = run(query.clone(), rows)?;
    flags(&runner, "found", &[Some(true), Some(true)])?;
    assert_eq!(
        runner
            .results()
            .unwrap()
            .get_column("values")?
            .str()?
            .get(0),
        Some("[false,true,false]")
    );
    assert!(execute(query, json!([{"xs":["1"],"docs":["bad","1"]}])).is_err());
    Ok(())
}

#[test]
fn arithmetic_uses_the_declared_operator_and_replays() -> Result {
    use gds::collections::dataset::dsl::functions::graph::{
        gql_concat_lists, gql_divide, gql_modulo, gql_pow,
    };
    let query = gql_return!(input();
        add=row("x")+row("y"),sub=row("x")-row("y"),product=row("x")*row("y"),negated=-row("x"),
        ratio=gql_divide(row("x"),row("y")),rem=gql_modulo(row("x"),row("y")),
        power=gql_pow(row("y"),lit(3i64)),
        text=row("s")+row("t"),xs=gql_to_string(gql_concat_lists(row("first"),row("second")))
    );
    let runner = run(
        query,
        json!([
            {"x":7,"y":2,"s":"Pure ","t":"Reason","first":[1,2],"second":[3]},
            {"x":-7,"y":2,"s":"a","t":"b","first":[],"second":[1,1]},
            {"x":7,"y":-2,"s":"","t":"","first":[1,null],"second":[]},
            {"x":1,"y":0},{"x":0,"y":0},{"x":null,"y":2}
        ]),
    )?;
    let frame = runner.results().unwrap();
    for (name, want) in [("add", 9), ("sub", 5), ("product", 14), ("negated", -7)] {
        assert_eq!(frame.get_column(name)?.i64()?.get(0), Some(want), "{name}");
        assert_eq!(frame.get_column(name)?.i64()?.get(5), None);
    }
    assert_eq!(frame.get_column("power")?.f64()?.get(0), Some(8.0));
    assert_eq!(frame.get_column("text")?.str()?.get(0), Some("Pure Reason"));
    assert_eq!(
        frame
            .get_column("xs")?
            .str()?
            .iter()
            .take(3)
            .collect::<Vec<_>>(),
        [Some("[1,2,3]"), Some("[1,1]"), Some("[1,null]")]
    );
    let ratio = frame.get_column("ratio")?;
    let ratio = ratio.f64()?;
    assert_eq!(ratio.get(0), Some(3.5));
    assert_eq!(ratio.get(3), Some(f64::INFINITY));
    assert!(ratio.get(4).unwrap().is_nan());
    assert_eq!(ratio.get(5), None);
    let rem = frame.get_column("rem")?;
    let rem = rem.f64()?;
    assert_eq!(
        rem.iter().take(3).collect::<Vec<_>>(),
        [Some(1.), Some(-1.), Some(1.)]
    );
    assert!(rem.get(3).unwrap().is_nan());
    assert_eq!(rem.get(5), None);
    Ok(())
}

#[test]
fn deep_equality_and_null_tests_preserve_each_dialect() -> Result {
    use gds::collections::dataset::dsl::functions::graph::gql_equals;
    let query = gql_return!(input();
        same=gql_equals(row("a"),row("b")),different=gql_equals(row("a"),row("b")).not(),
        kleene=cypher::equals(row("a"),row("b")),missing=row("a").is_null(),known=row("b").is_not_null(),
        numeric=gql_equals(row("x"),row("y")),typed=gql_equals(row("x"),lit("1")),
        record=gql_equals(row("r"),row("s"))
    );
    let runner = run(
        query,
        json!([
           {"a":[1,null],"b":[1,null],"x":1,"y":1.0,"r":{"k":null},"s":{"k":null}},
           {"a":[1,null],"b":[2,null],"x":9007199254740993_i64,"y":9007199254740992.0,"r":{"k":1},"s":{"k":2}},
           {"a":null,"b":null,"x":null,"y":null,"r":{"k":3},"s":{"k":3}},
           {"a":[],"b":null,"x":null,"y":0.0,"r":{"k":null},"s":{"k":1}}
        ]),
    )?;
    let (t, f, n) = (Some(true), Some(false), None);
    for (name, want) in [
        ("same", [t, f, t, f]),
        ("different", [f, t, f, t]),
        ("kleene", [n, f, n, n]),
        ("missing", [f, f, t, f]),
        ("known", [t, t, f, f]),
        ("numeric", [t, f, t, f]),
        ("typed", [f; 4]),
        ("record", [t, f, t, f]),
    ] {
        flags(&runner, name, &want)?;
    }
    Ok(())
}

#[test]
fn ordered_comparisons_keep_integer_boundaries_and_incomparability() -> Result {
    let a = || row("a");
    let b = || row("b");
    let query = gql_return!(input();
        less=cypher::lt(a(),b()),le=cypher::lte(a(),b()),greater=cypher::gt(a(),b()),ge=cypher::gte(a(),b()),
        reversed=cypher::lt(b(),a()),text=cypher::lt(lit("a"),lit("b")),
        incompatible=cypher::lt(a(),lit("2"))
    );
    let runner = run(
        query,
        json!([
            {"a":1,"b":1.5},{"a":2,"b":2.0},
            {"a":9007199254740993_i64,"b":9007199254740992.0},
            {"a":-9007199254740993_i64,"b":-9007199254740992.0},
            {"a":null,"b":0.0},{"a":0,"b":null}
        ]),
    )?;
    let (t, f, n) = (Some(true), Some(false), None);
    for (name, want) in [
        ("less", [t, f, f, t, n, n]),
        ("le", [t, t, f, t, n, n]),
        ("greater", [f, f, t, f, n, n]),
        ("ge", [f, t, t, f, n, n]),
        ("reversed", [f, f, t, f, n, n]),
        ("text", [t; 6]),
        ("incompatible", [n; 6]),
    ] {
        flags(&runner, name, &want)?;
    }
    Ok(())
}

#[test]
fn numeric_promotion_and_fixed_width_limits_are_explicit() -> Result {
    let query = gql_return!(input();
        widened=row("x").cast(DataType::Int128)+lit(1i64).cast(DataType::Int128),
        fixed=row("x")+lit(1i64),
        mixed=row("x")+lit(0.5f64)
    );
    let runner = run(
        query,
        json!([{"x":9223372036854775807_i64},{"x":2},{"x":null}]),
    )?;
    let frame = runner.results().unwrap();
    assert_eq!(
        frame.get_column("widened")?.get(0)?.to_string(),
        "9223372036854775808"
    );
    assert_eq!(frame.get_column("fixed")?.i64()?.get(0), Some(i64::MIN));
    assert_eq!(frame.get_column("mixed")?.f64()?.get(1), Some(2.5));
    for name in ["mixed", "widened", "fixed"] {
        assert_eq!(frame.get_column(name)?.null_count(), 1);
    }
    Ok(())
}
