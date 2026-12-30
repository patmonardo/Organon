//! cargo run --locked -p gds --example dataset_concept_graph
//! Pass a Dataset folder and stage number to inspect its saved evidence.
use gds::collections::dataframe::{col, lit};
use gds::collections::dataset::{
    base_frame::api::{gql_return, matching, node, outgoing, KnowledgeGraph, Statement},
    core::{idea::OCULUS, FrameFolder, Rows},
    meta_frame::MetaFrame,
    Feature, JudgmentInput, ModelSpec, Plan, RationalMediatingFrame, Table,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

// In the Concept slice each Component occurs once. Read adjacent pairs so
// a saved stage ending at MetaFrame can still show its two available terms.
fn neighbors(graph: &KnowledgeGraph, axis: &str) -> Result<Vec<(String, String)>> {
    let path = matching(
        node("a")
            .with_label("Moment")
            .with_property("name", lit("Concept")),
        [outgoing("r", node("b").with_label("Moment")).with_type(axis)],
    );
    let query = gql_return!(path; a.component as first, b.component as second);
    let result = Statement::new(query, graph.sources()).run(None, None)?;
    Ok(Rows::of("Oculus", "neighbors", &result).text_pairs("first", "second")?)
}

fn line(pairs: &[(String, String)], focus: &str) -> String {
    let mut terms = vec![focus];
    for _ in 0..2 {
        if let Some((left, _)) = pairs.iter().find(|(_, right)| right == terms[0]) {
            terms.insert(0, left.as_str());
        }
        if let Some((_, right)) = pairs
            .iter()
            .find(|(left, _)| left == terms[terms.len() - 1])
        {
            terms.push(right.as_str());
        }
    }
    terms.join(" · ")
}

fn questions(graph: &KnowledgeGraph) -> Result<()> {
    let frames = neighbors(graph, "FRAME_AXIS")?;
    let components = neighbors(graph, "COMPONENT_AXIS")?;
    let path = matching(
        node("a").with_label("Moment"),
        [
            outgoing("left", node("u").with_label("Moment")).with_type("MOMENT_AXIS"),
            outgoing("right", node("m").with_label("Moment")).with_type("MOMENT_AXIS"),
        ],
    );
    let query = gql_return!(path; a.component as component,
        a.coordinate as first, u.coordinate as middle, m.coordinate as last,
        a.question as concept, u.question as judgment, m.question as syllogism);
    let result = Statement::new(query, graph.sources()).run(None, None)?;
    let rows = Rows::of("Oculus", "cells", &result);
    let names = rows.text("component")?;
    let concepts = rows.text_pairs("first", "concept")?;
    let judgments = rows.text_pairs("middle", "judgment")?;
    let syllogisms = rows.text_pairs("last", "syllogism")?;
    let mut order = (0..rows.len()).collect::<Vec<_>>();
    order.sort_by_key(|&i| {
        concepts[i]
            .0
            .bytes()
            .map(|c| match c {
                b'A' => 0,
                b'U' => 1,
                _ => 2,
            })
            .collect::<Vec<_>>()
    });
    for i in order {
        let name = &names[i];
        println!("\n{name}");
        println!("  {}", line(&frames, name));
        println!("  {}", line(&components, name));
        for (moment, (point, question)) in [
            ("Concept", &concepts[i]),
            ("Judgment", &judgments[i]),
            ("Syllogism", &syllogisms[i]),
        ] {
            println!("  {point}  {moment:<10} {question}");
        }
    }

    let path = matching(
        node("m")
            .with_label("Moment")
            .with_property("coordinate", lit("UUU")),
        [outgoing("r", node("t").with_label("ObjectFrame")).with_type("CONSULTS")],
    );
    let query = gql_return!(path; m.id as moment_id, m.question as question, t.name as table_name);
    let result = Statement::new(query, graph.sources()).run(None, None)?;
    let rows = Rows::of("Oculus", "center", &result);
    assert_eq!(rows.len(), 3);
    assert!(rows
        .text("moment_id")?
        .iter()
        .all(|id| id == "mf/feature/moment/Judgment"));
    println!("\nUUU  Feature Judgment");
    println!("  {}", rows.text("question")?[0]);
    println!("  {}", rows.text("table_name")?.join(", "));
    Ok(())
}

fn mediation(report: &RationalMediatingFrame) -> Result<()> {
    let path = matching(node("s"), [outgoing("r", node("t"))]);
    let query = gql_return!(path; s.name as source, r.kind as relation, t.name as target);
    let result = Statement::new(query, report.binding_sources()?).run(None, None)?;
    let rows = Rows::of("Oculus", "mediation", &result);
    println!("\nStage mediation");
    for ((source, target), relation) in rows
        .text_pairs("source", "target")?
        .into_iter()
        .zip(rows.text("relation")?)
    {
        println!("  {source}  --{relation}-->  {target}");
    }
    Ok(())
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    if let Some(path) = args.next() {
        let stage = args.next().map(|v| v.parse()).transpose()?.unwrap_or(0);
        let folder = FrameFolder::open_existing(path)?;
        folder.verify()?;
        questions(&folder.concept_graph(stage)?)?;
        return mediation(&folder.read_mediation(stage)?);
    }
    questions(&OCULUS.concept_graph()?)?;

    // We have grammatical tags for “Rose picked a rose.” Syntactic roles
    // would require another annotation, absent from these rows.
    let tokens = Table::new("tokens")
        .text("word", ["Rose", "picked", "a", "rose"])
        .text("tag", ["ProperNoun", "Verb", "Determiner", "CommonNoun"])
        .build_base()?;
    let test = |name, column, value| {
        JudgmentInput::contingent(Feature::additive(name, col(column).eq(lit(value)))).of_each_row()
    };
    let frame = MetaFrame::build(
        ModelSpec::features("grammar"),
        None,
        vec![
            test("is_proper", "tag", "ProperNoun"),
            test("is_subject", "role", "Subject"),
        ],
        Plan::from_var("tokens").named("classify"),
    )?;
    let stage = frame.process(&tokens)?;
    assert!(stage.admission().is_admitted("is_proper"));
    assert_eq!(stage.admission().refused()[0].feature, "is_subject");
    mediation(&stage.mediation())
}
