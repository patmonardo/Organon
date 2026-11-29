//! Lesson 1: graph sources, Node constraints, and returned properties.
//!
//! Question: What makes a row a match?
//! A query binds a source object, then RETURN chooses what the reader sees.
//!
//! Layer: Kernel. Target: empirical adequacy and conceptual validity.
//! Follow the source, the pattern, and the resulting appearance in order.
//!
//! cargo run -p gds --example dataset_bf_node_gql
//!
//! Queries are authored through the internal AST. The printed Cypher-like text
//! is explanatory, not input to a parser or a claim of language conformance.
#[path = "support/gql_fixture.rs"]
mod fixture;

use gds::collections::dataframe::lit;
use gds::collections::dataset::base_frame::statement::Statement;
use gds::collections::dataset::dsl::functions::graph::{matching, node};
use gds::gql_return;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("What makes a row a match?\n");

    let sources = fixture::sources()?;
    println!("1. Source: three Document rows, with id / label / title / status.");
    println!("   NodeSource holds a lazy plan; declaring a source does not execute a query.");

    println!("\n2. MATCH (d:Document {{status: 'published'}}) RETURN d.id, d.title");
    let pattern = node("d")
        .with_label("Document")
        .with_property("status", lit("published"));
    let query = matching(pattern, []);
    let query = gql_return!(query; d.id as id, d.title as title);
    let base = Statement::new(query, sources.clone()).run_base(None, None)?;
    println!("{}", base.node().dataframe().dataframe());
    println!("Concurrency and Pregel match. RETURN leaves status off the result.");

    println!("\n3. Internal NodePattern::with_identity selects the source id 'c'.");
    let query = matching(node("d").with_identity(lit("c")), []);
    let query = gql_return!(query; d.title as title, d.status as status);
    let result = Statement::new(query, sources).run(None, None)?;
    println!("{}", result.dataframe());
    println!("Constraints select source rows; RETURN defines the result Node's appearance.");
    Ok(())
}
