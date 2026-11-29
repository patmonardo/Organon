//! What does a BaseFrame retain when a graph question is answered?
//!
//! Layer: Kernel. Target: conceptual validity and empirical adequacy.
//! Node holds the appearance, Link the deferred computation, and Path the plan.
//! The graph's source Nodes and Links are distinct from these result Components.
//!
//! cargo run -p gds --example dataset_base_frame

use gds::collections::dataframe::{lit, GDSDataFrame};
use gds::collections::dataset::base_frame::{
    graph_source::{GraphSources, LinkSource, NodeSource},
    statement::Statement,
    BaseFrame,
};
use gds::collections::dataset::dsl::functions::graph::{matching, node, outgoing};
use gds::{gql_return, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("What does a BaseFrame retain when a graph question is answered?\n");

    // A Base without earlier computation starts with a scan of its appearance.
    let readings = tbl_def!(
        (id: ["list", "a", "b", "c"]),
        (label: ["ReadingList", "Document", "Document", "Document"]),
        (title: ["Study", "Node", "Link", "Path"]),
    )?;
    let initial = BaseFrame::of(readings.clone());
    println!(
        "1. A BaseFrame begins with a Node appearance:\n{}",
        initial.node().dataframe().dataframe()
    );
    assert!(initial
        .path()
        .collect()?
        .dataframe()
        .equals(initial.dataframe()));
    println!("Its Path replays a scan of that appearance.");

    // A graph question uses source Node and Link tables to produce another BaseFrame.
    let relationships = tbl_def!(
        (id: ["r1", "r2", "r3"]),
        (source: ["list", "list", "list"]),
        (target: ["a", "b", "c"]),
        (kind: ["READS", "READS", "MENTIONS"]),
    )?;
    println!(
        "\n2. Which documents does the reading list READ?\nSource Links:\n{}",
        relationships.dataframe()
    );
    let sources = GraphSources::new(
        NodeSource::from_lazy(readings.lazy())?,
        LinkSource::from_lazy(relationships.lazy())?,
    );
    let pattern = matching(
        node("list").with_identity(lit("list")),
        [outgoing("r", node("document")).with_type("READS")],
    );
    let query = gql_return!(pattern; document.id as id, document.title as title);
    let base = Statement::new(query, sources).run_base(None, None)?;

    println!("\n3. Node: the collected appearance.");
    let appearance = base.node().dataframe().sort(&["id"], Default::default())?;
    println!("{}", appearance.dataframe());
    let ids = appearance.dataframe().column("id")?.str()?;
    assert_eq!(ids.into_iter().collect::<Vec<_>>(), [Some("a"), Some("b")]);

    println!("\n4. Link: the deferred computation that can produce the appearance.");
    let linked = GDSDataFrame::new(base.link().lazyframe().clone().collect()?)
        .sort(&["id"], Default::default())?;
    assert!(linked.dataframe().equals(appearance.dataframe()));
    println!("Collecting Link reproduces the two selected documents.");

    println!("\n5. Path: the lowered plan and its replay.");
    println!("Operations: {:?}", base.path().plan().kinds());
    let replay = base
        .path()
        .collect()?
        .dataframe()
        .sort(&["id"], Default::default())?;
    assert!(replay.dataframe().equals(appearance.dataframe()));
    println!("Path replay reproduces Node:\n{}", replay.dataframe());
    Ok(())
}
