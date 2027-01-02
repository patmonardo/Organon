//! One native projection for each concrete operator in FlowQuery's operator.ts.
//! Keep operators separate from the entries published by functions().
use super::*;

pub(super) fn native() -> Result<Vec<Value>> {
    let sources = graph()?;
    let bad = || gql_to_integer(lit("bad")).gt(lit(0i64));
    let list = || concat_list(&[lit(1i64), lit(NULL)]);
    let examples = [
        (
            "Add",
            "[1, null] + [3]",
            gql_concat_lists(list()?, concat_list(&[lit(3i64)])?),
            json!([1, null, 3]),
        ),
        ("Subtract", "7 - 2", lit(7i64) - lit(2i64), json!(5)),
        ("Multiply", "7 * 2", lit(7i64) * lit(2i64), json!(14)),
        (
            "Divide",
            "7 / 2",
            gql_divide(lit(7i64), lit(2i64)),
            json!(3.5),
        ),
        (
            "Modulo",
            "-7 % 2",
            gql_modulo(lit(-7i64), lit(2i64)),
            json!(-1),
        ),
        ("Power", "2 ^ 3", gql_pow(lit(2i64), lit(3i64)), json!(8)),
        ("Negate", "-(-2)", -lit(-2i64), json!(2)),
        (
            "Equals",
            "[1,null] = [1,null]",
            gql_equals(list()?, list()?),
            json!(true),
        ),
        (
            "NotEquals",
            "1 <> '1'",
            gql_equals(lit(1i64), lit("1")).not(),
            json!(true),
        ),
        (
            "GreaterThan",
            "2 > 2.5",
            cypher::gt(lit(2i64), lit(2.5f64)),
            json!(false),
        ),
        (
            "LessThan",
            "1 < 2.5",
            cypher::lt(lit(1i64), lit(2.5f64)),
            json!(true),
        ),
        (
            "GreaterThanOrEqual",
            "3 >= 3",
            cypher::gte(lit(3i64), lit(3i64)),
            json!(true),
        ),
        (
            "LessThanOrEqual",
            "2 <= 2",
            cypher::lte(lit(2i64), lit(2i64)),
            json!(true),
        ),
        (
            "And",
            "false AND (toInteger('bad') > 0)",
            gql_and(lit(false), bad()),
            json!(false),
        ),
        (
            "Or",
            "true OR (toInteger('bad') > 0)",
            gql_or(lit(true), bad()),
            json!(true),
        ),
        ("Not", "NOT null", gql_not(lit(NULL)), json!(true)),
        ("Is", "null IS NULL", lit(NULL).is_null(), json!(true)),
        (
            "IsNot",
            "1 IS NOT NULL",
            lit(1i64).is_not_null(),
            json!(true),
        ),
        (
            "In",
            "null IN [1,null]",
            gql_in_strict(lit(NULL), list()?),
            json!(true),
        ),
        (
            "NotIn",
            "2 NOT IN [1,null]",
            gql_in_strict(lit(2i64), list()?).not(),
            json!(true),
        ),
        (
            "Contains",
            "'abc' CONTAINS '.'",
            gql_contains(lit("abc"), lit(".")),
            json!(false),
        ),
        (
            "NotContains",
            "'abc' NOT CONTAINS '['",
            gql_contains(lit("abc"), lit("[")).not(),
            json!(true),
        ),
        (
            "StartsWith",
            "'Logic' STARTS WITH 'L'",
            gql_starts_with(lit("Logic"), lit("L")),
            json!(true),
        ),
        (
            "NotStartsWith",
            "'Logic' NOT STARTS WITH 'l'",
            gql_starts_with(lit("Logic"), lit("l")).not(),
            json!(true),
        ),
        (
            "EndsWith",
            "'Logic' ENDS WITH ''",
            gql_ends_with(lit("Logic"), lit("")),
            json!(true),
        ),
        (
            "NotEndsWith",
            "'Logic' NOT ENDS WITH 'ic'",
            gql_ends_with(lit("Logic"), lit("ic")).not(),
            json!(false),
        ),
    ];
    let mut cases = Vec::new();
    for (name, expression, operand, expected) in examples {
        let results =
            values(gql_with!(one();value=operand), &sources).map_err(|e| format!("{name}: {e}"))?;
        assert_eq!(results, [expected], "{name}");
        cases.push(json!({"name":name,"expression":expression,"value":results[0]}));
    }
    Ok(cases)
}

#[test]
fn operator_review_examples_replay() -> Result {
    let cases = native()?;
    let names = cases
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(names.len(), 26);
    assert_eq!(cases.len(), names.len());
    Ok(())
}
