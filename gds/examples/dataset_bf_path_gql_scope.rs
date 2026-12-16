//! Which possible actions of a shared subject occur in this sentence?
//! cargo run -p gds --example dataset_bf_path_gql_scope
//! Append -- --record to refresh the sentence study in Doctrine 036.
#[path = "support/doctrine_fixture.rs"]
mod fixture;

use gds::collections::dataframe::lit;
use gds::collections::dataset::base_frame::{
    compute::Runner, gql_ir::AstNode, kg::KnowledgeGraph, statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{
    gql_col, gql_in, gql_replace, gql_split, gql_to_lower, gql_var, matching, node, outgoing,
};
use gds::{gql_return, gql_with, tbl_def};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let nodes = tbl_def!(
        (id: ["s1", "s2", "w", "v1", "v2"]),
        (label: ["Sentence", "Sentence", "Word", "Verb", "Verb"]),
        (text: ["Birds sing.", "Birds fly.", "birds", "sing", "fly"]),
    )?;
    let links = tbl_def!(
        (id: ["p1", "p2", "a1", "a2", "r1", "r2"]),
        (source: ["s1", "s2", "w", "w", "s1", "s2"]),
        (target: ["w", "w", "v1", "v2", "v1", "v2"]),
        (kind: ["SUBJECT", "SUBJECT", "ACTION", "ACTION", "VERB", "VERB"]),
    )?;
    let graph = KnowledgeGraph::new(nodes, links)?;
    let sentences = matching(
        node("s").with_label("Sentence"),
        [outgoing("p", node("w")).with_type("SUBJECT")],
    );
    let actions = matching(node("w"), [outgoing("a", node("v")).with_type("ACTION")]);
    // s comes from the sentence scope and v comes from the action scope.
    let attested = matching(node("s"), [outgoing("r", node("v")).with_type("VERB")]);
    let input = sentences
        .clone()
        .with_collect(actions.clone(), gql_col("v", "text"), "possible")
        .with_collect(
            actions.clone().where_exists(attested),
            gql_col("v", "text"),
            "observed",
        );
    let query = gql_return!(input;
        sentence = gql_col("s","text"),
        subject = gql_col("w","text"),
        possible = gql_var("possible"),
        observed = gql_var("observed"),
    );
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run()?;
    let result = runner.results().unwrap().dataframe();
    println!("{result}");
    // Keep the IDs of the witnesses alongside the projected words. Both
    // sentences must share the same subject and candidate actions.
    let mut subjects = Vec::new();
    let mut readings = Vec::new();
    for (i, row) in runner.provenance().iter().enumerate() {
        let possible = result.column("possible")?.list()?.get_as_series(i).unwrap();
        let candidates = &row.subqueries[0].witnesses;
        assert_eq!(possible.len(), candidates.len());
        let mut actions = Vec::new();
        for (j, candidate) in candidates.iter().enumerate() {
            actions.push(json!({
                "id": candidate.binding("v").unwrap().id,
                "text": possible.str()?.get(j),
                "link": candidate.binding("a").unwrap().id,
            }));
        }
        subjects.push(json!({
            "id": row.binding("w").unwrap().id,
            "text": result.column("subject")?.str()?.get(i),
            "actions": actions,
        }));
        let observed = &row.subqueries[1].witnesses;
        assert_eq!(observed.len(), 1);
        let evidence = &observed[0].subqueries[0].witnesses[0];
        assert_eq!(
            evidence.binding("s").unwrap().id,
            row.binding("s").unwrap().id
        );
        println!("Attested by {:?}", evidence.binding("r").unwrap().path);
        let verb = evidence.binding("v").unwrap();
        assert_eq!(verb.id, observed[0].binding("v").unwrap().id);
        let words = result.column("observed")?.list()?.get_as_series(i).unwrap();
        assert_eq!(words.len(), 1);
        readings.push(json!({
            "id": row.binding("s").unwrap().id,
            "text": result.column("sentence")?.str()?.get(i),
            "subjectLink": row.binding("p").unwrap().id,
            "verbLink": evidence.binding("r").unwrap().id,
            "verbId": verb.id,
            "verb": words.str()?.get(0),
        }));
    }
    assert_eq!(subjects.len(), 2);
    assert_eq!(subjects[0], subjects[1]);
    // Compute a list from each sentence and a scalar search term. The
    // inner predicate can now read both without repeating the tokenizer.
    let input = gql_with!(sentences.clone();
        words = gql_split(gql_replace(gql_col("s","text"), lit("[.]"), lit("")), lit(" ")),
        target = lit("sing"),
    );
    // Each candidate has its own normalized form and tests. Keep both
    // decisions in the trace even though the final projection is just a verb.
    let candidates = gql_with!(actions.clone();
        form = gql_to_lower(gql_col("v", "text")), terms = gql_var("words"));
    let decisions = gql_with!(candidates;
        form = gql_var("form"),
        present = gql_in(gql_var("form"), gql_var("terms")),
        wanted = gql_var("form").eq(gql_var("target")));
    let selected = decisions.where_expr(gql_var("present").and(gql_var("wanted")));
    let input = input.with_collect(selected, gql_var("form"), "selected");
    let query = gql_return!(input;
        sentence = gql_col("s","text"), words = gql_var("words"),
        target = gql_var("target"), selected = gql_var("selected"),
    );
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run()?;
    println!("{}", runner.results().unwrap().dataframe());
    for (i, expected) in [1, 0].into_iter().enumerate() {
        assert_eq!(
            runner.provenance()[i].subqueries[0].witnesses.len(),
            expected
        );
        for witness in &runner.provenance()[i].subqueries[0].witnesses {
            let normalized = &witness.local_with[0];
            let decisions = &witness.local_with[1];
            println!(
                "Local form {:?}, present {:?}, wanted {:?}",
                normalized["form"].str()?.get(0),
                decisions["present"].bool()?.get(0),
                decisions["wanted"].bool()?.get(0)
            );
        }
        let trace = runner.trace_row(i)?;
        assert!(trace["selected"]
            .bindings
            .iter()
            .any(|b| b.reference.property == "text" && b.reference.alias == "s"));
    }
    // Traverse from a word occurrence to a graph witness, and from a
    // graph witness to the letters of its verb.
    let input = gql_with!(sentences;
        words = gql_split(gql_replace(gql_col("s","text"), lit("[.]"), lit("")), lit(" ")));
    let words = AstNode::OuterRow.unwind(gql_var("words"), "word");
    let verbs = words.where_exists(actions.where_expr(gql_col("v", "text").eq(gql_var("word"))));
    let letters = matching(node("s"), [outgoing("r", node("v")).with_type("VERB")])
        .unwind(gql_split(gql_col("v", "text"), lit("")), "letter");
    let input = input
        .with_collect(verbs, gql_var("word"), "actions")
        .with_collect(letters, gql_var("letter"), "letters");
    let query = gql_return!(input; sentence = gql_col("s","text"),
        actions = gql_var("actions"), letters = gql_var("letters"));
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run()?;
    println!("Local UNWIND\n{}", runner.results().unwrap().dataframe());
    let result = runner.results().unwrap().dataframe();
    assert_eq!(result.height(), 2);
    for (i, expected) in ["sing", "fly"].into_iter().enumerate() {
        let row = &runner.provenance()[i];
        let actions = result.column("actions")?.list()?.get_as_series(i).unwrap();
        let letters = result.column("letters")?.list()?.get_as_series(i).unwrap();
        assert_eq!(
            actions.str()?.into_no_null_iter().collect::<Vec<_>>(),
            [expected]
        );
        assert_eq!(
            letters.str()?.into_no_null_iter().collect::<String>(),
            expected
        );
        assert_eq!(row.subqueries[0].witnesses.len(), 1);
        let word = &row.subqueries[0].witnesses[0];
        let occurrence = &word.occurrences[0];
        let action = word.subqueries[0].witnesses[0].binding("a").unwrap();
        assert_eq!(occurrence.index, 1);
        println!(
            "Word {} at index {} follows {:?}",
            occurrence.value.str()?.get(0).unwrap(),
            occurrence.index,
            action.path
        );
    }
    fixture::record(json!({ "subject": subjects[0], "sentences": readings }))
}
