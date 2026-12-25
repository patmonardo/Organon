//! Count contributions to BIBFRAME Hubs by Agent with native GQL.
//! cargo run -p gds --example dataset_bf_rdf
//! Append -- - to read a bounded N-Triples sample from standard input.
//! Use --record to convert the local Hubs sample or --parquet to query the saved tables.
//! Use --studio for the same Parquet query with machine-readable path evidence.

#[path = "support/bibframe.rs"]
mod bibframe;

use gds::collections::dataframe::{lit, pl::DataType};
use gds::collections::dataset::base_frame::{
    api::{AstNode, BaseFrame},
    compute::Runner,
    gql_ir::{ExpressionItem, Reducer},
    kg::KnowledgeGraph,
    statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{
    gql_col, gql_var, incoming, matching, node, outgoing,
};
use gds::collections::io::parquet;
use gds::gql_return;
use std::{fs::File, io::BufReader, path::Path};

const EXAMPLE: &str = r#"
@prefix bf: <http://id.loc.gov/ontologies/bibframe/> .
@prefix ex: <https://example.org/> .
ex:first a bf:Hub ; bf:contribution [ bf:agent ex:pat ], [ bf:agent ex:astra ] .
ex:second a bf:Hub ; bf:contribution [ bf:agent ex:pat ] .
ex:other a bf:Work ; bf:contribution [ bf:agent ex:astra ] .
"#;

fn hubs(record: bool) -> Result<KnowledgeGraph, Box<dyn std::error::Error>> {
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/collections/dataset/baseframe");
    let nodes = fixtures.join("hubs.nodes.parquet");
    let links = fixtures.join("hubs.links.parquet");
    let load = || KnowledgeGraph::new(parquet::read_table(&nodes)?, parquet::read_table(&links)?);
    if !record {
        return Ok(load()?);
    }

    let source = File::open(fixtures.join("hubs-sample.nt"))?;
    let graph = KnowledgeGraph::from_ntriples(BufReader::new(source))?;
    parquet::write_table(&nodes, graph.nodes())?;
    parquet::write_table(&links, graph.links())?;
    let saved = load()?;
    assert!(graph.nodes().equals(saved.nodes()));
    assert!(graph.links().equals(saved.links()));
    println!("Verified both Parquet tables against the RDF import.");
    Ok(saved)
}

// Count each (Agent, Hub) pair once, regardless of how many Contributions connect it.
fn distinct_hubs(
    path: AstNode,
    graph: &KnowledgeGraph,
) -> Result<BaseFrame, Box<dyn std::error::Error>> {
    let pairs = path.with_distinct([
        ExpressionItem::new(gql_col("agent", "id"), "id"),
        ExpressionItem::new(gql_col("hub", "id"), "hub"),
    ]);
    let query = pairs.aggregate(
        [ExpressionItem::new(gql_var("id"), "id")],
        [Reducer::Count.of(gql_var("hub"), "hubs")],
    );
    Ok(BaseFrame::gql(
        &Statement::new(query, graph.sources()),
        None,
        None,
    )?)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let mode = args.next();
    let studio = mode.as_deref() == Some("--studio");
    let graph = match (mode.as_deref(), args.next()) {
        (None, None) => KnowledgeGraph::from_turtle(EXAMPLE.as_bytes())?,
        (Some("-"), None) => KnowledgeGraph::from_ntriples(std::io::stdin().lock())?,
        (Some("--record"), None) => hubs(true)?,
        (Some("--parquet" | "--studio"), None) => hubs(false)?,
        _ => return Err("Usage: dataset_bf_rdf [- | --record | --parquet | --studio]".into()),
    };

    // Follow rdf:type backwards. A Work with the same contributor is outside this study.
    let bf = |name: &str| format!("http://id.loc.gov/ontologies/bibframe/{name}");
    let path = matching(
        node("class")
            .with_label("Iri")
            .with_property("value", lit(bf("Hub"))),
        [
            incoming("t", node("hub")).with_type("http://www.w3.org/1999/02/22-rdf-syntax-ns#type"),
            outgoing("r", node("contribution")).with_type(bf("contribution")),
            outgoing("s", node("agent")).with_type(bf("agent")),
        ],
    );
    let counts = path.clone().with_aggregates(
        [
            ExpressionItem::new(gql_col("agent", "id"), "id"),
            ExpressionItem::new(gql_col("agent", "value"), "agent"),
        ],
        [Reducer::Count.of(gql_col("contribution", "id"), "contributions")],
    );
    let query = gql_return!(counts;
        id = gql_var("id"), agent = gql_var("agent"), contributions = gql_var("contributions"),
    );
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run()?;
    let base = runner.base().unwrap();
    let table = base.dataframe().dataframe();
    let counts = table.column("contributions")?.cast(&DataType::UInt64)?;
    let counts = counts.u64()?;
    assert_eq!(runner.provenance().len(), base.row_count());
    let mut paths = 0;
    for (i, group) in runner.provenance().iter().enumerate() {
        let id = table.column("id")?.str()?.get(i);
        assert_eq!(counts.get(i), Some(group.rows().len() as u64));
        for row in group.rows() {
            assert_eq!(row.binding("agent").unwrap().id.as_deref(), id);
            paths += 1;
        }
    }
    let distinct = distinct_hubs(path, &graph)?;
    let by_agent = bibframe::check_hubs(&runner, &distinct)?;
    let observations = [bibframe::inspect(base)?, bibframe::inspect(&distinct)?];
    if studio {
        return bibframe::write(&graph, &runner, paths, &by_agent, observations);
    }
    println!(
        "{} distinct Agent–Hub pairs",
        by_agent.values().sum::<usize>()
    );
    println!(
        "{} Nodes, {} Links",
        graph.nodes().row_count(),
        graph.links().row_count()
    );
    println!("{table}");
    println!(
        "{} Agents, {paths} contributing paths. Counts and Path replay agree.",
        base.row_count()
    );
    Ok(())
}
