//! Persistent Link CRUD and GQL traversal between two stored Nodes.
//! cargo run -p gds --example dataset_gql_link_crud
use gds::collections::dataframe::lit;
use gds::collections::dataset::base_frame::{
    graph_source::{GraphSources, LinkSource, NodeSource},
    link_store::LinkStore,
    node_store::NodeStore,
    statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{matching, node, outgoing};
use gds::{gql_return, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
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

    let read = || -> Result<Option<String>, Box<dyn std::error::Error>> {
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
        let result = Statement::new(query, sources).run(None, None)?;
        if result.row_count() == 0 {
            return Ok(None);
        }
        Ok(Some(format!(
            "{} -USES({})-> {}",
            result.get_column("origin")?.str()?.get(0).unwrap(),
            result.get_column("note")?.str()?.get(0).unwrap(),
            result.get_column("destination")?.str()?.get(0).unwrap()
        )))
    };

    assert_eq!(read()?.as_deref(), Some("Model -USES(initial)-> Feature"));
    println!("CREATE / MATCH: {}", read()?.unwrap());
    let changed = tbl_def!((id: ["ab"]), (source: ["a"]), (target: ["b"]), (kind: ["USES"]), (note: ["revised"]))?;
    links.update("ab", &changed, nodes.nodes())?;
    assert_eq!(read()?.as_deref(), Some("Model -USES(revised)-> Feature"));
    println!("UPDATE / MATCH: {}", read()?.unwrap());
    let invalid = tbl_def!((id: ["bad"]), (source: ["a"]), (target: ["missing"]), (kind: ["USES"]), (note: ["bad"]))?;
    assert!(links.insert(&invalid, nodes.nodes()).is_err());
    assert!(links.insert(&changed, nodes.nodes()).is_err());
    links.delete("ab", nodes.nodes())?;
    assert!(read()?.is_none());
    println!("DELETE / MATCH: no links");
    println!("Stored in {}", dir.display());
    Ok(())
}
