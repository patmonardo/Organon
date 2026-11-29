//! Persistent Link CRUD and GQL traversal between two stored Nodes.
//!
//! Question: What gives a saved relationship its standing?
//! Both endpoint identities must exist. Reopening the Link table lets us follow the relationship after each write.
//! cargo run -p gds --example dataset_bf_link_gql_crud
use gds::collections::dataframe::{lit, GDSDataFrame};
use gds::collections::dataset::base_frame::{
    graph_source::{GraphSources, LinkSource, NodeSource},
    link_store::LinkStore,
    node_store::NodeStore,
    statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{matching, node, outgoing};
use gds::{gql_return, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("What gives a saved relationship its standing?\n");

    let dir = std::env::temp_dir().join(format!("organon-link-crud-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&dir)?;
    let node_path = dir.join("nodes.parquet");
    let link_path = dir.join("links.parquet");
    let node_row = tbl_def!((id: ["a"]), (title: ["Model"]))?;
    let mut nodes = NodeStore::create(&node_path, node_row.slice(0, 0))?;
    nodes.insert(&node_row)?;
    nodes.insert(&tbl_def!((id: ["b"]), (title: ["Feature"]))?)?;

    let first = tbl_def!((id: ["ab"]), (source: ["a"]), (target: ["b"]), (kind: ["USES"]), (note: ["initial"]))?;
    let mut links = LinkStore::create(&link_path, first.slice(0, 0), nodes.nodes())?;
    links.insert(&first, nodes.nodes())?;

    let read = || -> Result<GDSDataFrame, Box<dyn std::error::Error>> {
        let nodes = NodeStore::open(&node_path)?;
        let links = LinkStore::open(&link_path, nodes.nodes())?;
        let sources = GraphSources::new(
            NodeSource::from_lazy(nodes.nodes().lazy())?,
            LinkSource::from_lazy(links.links().lazy())?,
        );
        let query = matching(
            node("a").with_identity(lit("a")),
            [outgoing("r", node("b")).with_type("USES")],
        );
        let query = gql_return!(query; a.title as origin, r.note as note, b.title as destination);
        Ok(Statement::new(query, sources).run(None, None)?)
    };

    println!(
        "1. CREATE the USES Link, then traverse it:\n{}",
        read()?.dataframe()
    );
    let changed = tbl_def!((id: ["ab"]), (source: ["a"]), (target: ["b"]), (kind: ["USES"]), (note: ["revised"]))?;
    links.update("ab", &changed, nodes.nodes())?;
    println!(
        "2. UPDATE its note. Endpoints and identity stay the same:\n{}",
        read()?.dataframe()
    );
    let invalid = tbl_def!((id: ["bad"]), (source: ["a"]), (target: ["missing"]), (kind: ["USES"]), (note: ["bad"]))?;
    match links.insert(&invalid, nodes.nodes()) {
        Err(error) => println!("A Link to a missing Node is refused: {error}"),
        Ok(()) => return Err("expected the missing endpoint to be refused".into()),
    }
    links.delete("ab", nodes.nodes())?;
    println!(
        "3. DELETE the Link, then reopen and traverse:\n{}",
        read()?.dataframe()
    );
    println!("The empty result means no matching relationship. The endpoint Nodes remain in their own file.");
    println!("Stored in {}", dir.display());
    Ok(())
}
