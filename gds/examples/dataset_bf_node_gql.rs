//! Lesson 1: graph sources, Node constraints, and returned properties.
//!
//! Question: What makes a row a match?
//! The source is an in-memory graph. MATCH selects Nodes; RETURN chooses the
//! columns of the resulting appearance. Nothing in this lesson saves to disk.
//!
//! Layer: Kernel. Target: empirical adequacy and conceptual validity.
//! Follow the source, the pattern, and the resulting appearance in order.
//!
//! cargo run -p gds --example dataset_bf_node_gql
//!
//! The printed MATCH text describes the question; the Rust DSL builds the query.
#[path = "support/gql_fixture.rs"]
mod fixture;

use gds::collections::dataframe::lit;
use gds::collections::dataset::base_frame::statement::Statement;
use gds::collections::dataset::dsl::functions::graph::{matching, node};
use gds::gql_return;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("What makes a row a match?\n");

    let sources = fixture::sources()?;
    println!("1. The in-memory source contains three Documents:");
    println!("   a: Concurrency (published)");
    println!("   b: Pregel      (published)");
    println!("   c: Scratch     (draft)");
    println!(
        "   The fixture builds DataFrames, then gives GraphSources lazy Node and Link sources."
    );
    println!("   This question matches Nodes only; it does not follow the source Links.");

    println!("\n2. Which Documents are published? Return their id and title.");
    println!("   MATCH (d:Document {{status: 'published'}}) RETURN d.id, d.title");
    // `d` names each matched source Node; the constraints apply before RETURN.
    let pattern = node("d")
        .with_label("Document")
        .with_property("status", lit("published"));
    let query = matching(pattern, []);
    let query = gql_return!(query; d.id as id, d.title as title);
    let base = Statement::new(query, sources.clone()).run_base(None, None)?;
    println!("{}", base.node().dataframe().dataframe());
    println!("   Two source Nodes match: a and b. RETURN omits label and status.");
    println!("   The result is the BaseFrame's Node appearance, not a change to the source.");

    println!("\n3. What are the title and status of the Node with id 'c'?");
    println!("   Identity selects c even though its status is draft.");
    let query = matching(node("d").with_identity(lit("c")), []);
    let query = gql_return!(query; d.title as title, d.status as status);
    let result = Statement::new(query, sources).run(None, None)?;
    println!("{}", result.dataframe());
    println!("   This time run() returns the result DataFrame directly.");
    println!("   Constraints select source rows; RETURN defines the result columns.");
    Ok(())
}
