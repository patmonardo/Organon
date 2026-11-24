//! Lesson 1: graph sources, Node constraints, and returned properties.
//!
//! Layer: Kernel. Target: empirical adequacy and conceptual validity.
//! Expected values make the behavior testable; commentary distinguishes the
//! source columns, query constraints, and resulting appearance.
//!
//! cargo run -p gds --example dataset_gql_nodes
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
    assert_eq!(base.row_count(), 2);
    let titles = base.node().property("title")?;
    let mut titles: Vec<_> = titles.str()?.into_no_null_iter().collect();
    titles.sort_unstable();
    assert_eq!(titles, ["Concurrency", "Pregel"]);
    // The projected Node has only the requested properties, not every source column.
    assert!(!base.node().has_property("status"));

    println!("\n3. Internal NodePattern::with_identity selects the source id 'c'.");
    let query = matching(node("d").with_identity(lit("c")), []);
    let query = gql_return!(query; d.title as title, d.status as status);
    let result = Statement::new(query, sources).run(None, None)?;
    println!("{}", result.dataframe());
    assert_eq!(result.row_count(), 1);
    assert_eq!(result.get_column("status")?.str()?.get(0), Some("draft"));
    println!("Constraints select source rows; RETURN defines the result Node's appearance.");
    Ok(())
}
