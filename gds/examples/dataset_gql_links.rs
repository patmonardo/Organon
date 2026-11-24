//! Lesson 2: directed and typed Links, two-hop patterns, and executable Paths.
//!
//! Layer: Kernel. Target: empirical adequacy and conceptual validity.
//! Result assertions and plan replay check the examples' claims. Stored graph
//! data and query direction remain distinct throughout the explanation.
//!
//! cargo run -p gds --example dataset_gql_links
//! Uses the internal AST directly; no MetaFrame, Corpus, or text parser.
#[path = "support/gql_fixture.rs"]
mod fixture;

use gds::collections::dataframe::lit;
use gds::collections::dataset::base_frame::statement::Statement;
use gds::collections::dataset::dsl::functions::graph::{incoming, matching, node, outgoing};
use gds::gql_return;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sources = fixture::sources()?;
    println!("Graph: a -REFERENCES-> b -REFERENCES-> c; a -MENTIONS-> c.");
    println!("\n1. Outgoing typed Link: from a, follow REFERENCES to b.");
    let query = matching(
        node("a").with_identity(lit("a")),
        [outgoing("r", node("b")).with_type("REFERENCES")],
    );
    let query = gql_return!(query; a.title as origin, r.id as link, b.title as destination);
    let base = Statement::new(query, sources.clone()).run_base(None, None)?;
    println!("{}", base.dataframe().dataframe());
    assert_eq!(base.row_count(), 1);
    assert_eq!(base.node().property("link")?.str()?.get(0), Some("ab"));

    println!("\n2. Incoming traversal: from b, follow the same stored Link back to a.");
    let query = matching(
        node("b").with_identity(lit("b")),
        [incoming("r", node("a")).with_type("REFERENCES")],
    );
    let query = gql_return!(query; a.title as predecessor, r.id as link);
    let result = Statement::new(query, sources.clone()).run(None, None)?;
    println!("{}", result.dataframe());
    assert_eq!(result.row_count(), 1);
    assert_eq!(result.get_column("link")?.str()?.get(0), Some("ab"));

    println!("\n3. Two fixed hops: a -> b -> c, both REFERENCES.");
    let query = matching(
        node("a").with_identity(lit("a")),
        [
            outgoing("first", node("b")).with_type("REFERENCES"),
            outgoing("second", node("c")).with_type("REFERENCES"),
        ],
    );
    let query = gql_return!(query; a.title as origin, b.title as via, c.title as destination);
    let base = Statement::new(query, sources).run_base(None, None)?;
    println!("{}", base.dataframe().dataframe());
    assert_eq!(base.row_count(), 1);
    assert_eq!(
        base.node().property("destination")?.str()?.get(0),
        Some("Scratch")
    );

    println!("\n4. BaseFrame retains the result Node, deferred Link, and executable Path.");
    println!("Path operations: {:?}", base.path().plan().kinds());
    let replayed = base.path().collect()?;
    assert_eq!(replayed.fingerprint(), base.node().fingerprint());
    println!("Re-executing the Path reproduces the Node appearance.");
    println!("The Path Component holds execution state; this RETURN produces columns, not a path-valued result.");
    Ok(())
}
