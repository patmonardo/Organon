//! Persistent single-node CRUD with a GQL MATCH/RETURN read.
//! cargo run -p gds --example dataset_gql_crud
//! An optional path can be supplied after `--`; it must not already exist.
//! Without one, a unique file is created in the system temporary directory.
//! This slice uses typed row writes; it does
//! not implement Cypher CREATE/SET/DELETE or Link mutations.
use gds::collections::dataset::base_frame::{
    graph_source::{GraphSources, LinkSource, NodeSource},
    node_store::NodeStore,
    statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{matching, node};
use gds::{gql_return, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!("organon-gql-crud-{}.parquet", uuid::Uuid::new_v4()))
        });
    let empty = tbl_def!((id: ["a"]), (title: ["first"]))?.slice(0, 0);
    let mut store = NodeStore::create(&path, empty)?;
    store.insert(&tbl_def!((id: ["a"]), (title: ["first"]))?)?;
    assert!(store
        .insert(&tbl_def!((id: ["a"]), (title: ["duplicate"]))?)
        .is_err());
    let read = |store: &NodeStore| -> Result<String, Box<dyn std::error::Error>> {
        let links = tbl_def!((id: ["l"]), (source: ["a"]), (target: ["a"]))?.slice(0, 0);
        let sources = GraphSources::new(
            NodeSource::from_lazy(store.nodes().lazy())?,
            LinkSource::from_lazy(links.lazy())?,
        );
        let query = gql_return!(matching(node("n"), []); n.title as title);
        let result = Statement::new(query, sources).run(None, None)?;
        if result.row_count() == 0 {
            return Ok("<empty>".to_string());
        }
        Ok(result
            .get_column("title")?
            .str()?
            .get(0)
            .unwrap_or("<empty>")
            .to_string())
    };
    assert_eq!(read(&NodeStore::open(&path)?)?, "first");
    println!("CREATE and READ: a = first");
    store.update("a", &tbl_def!((id: ["a"]), (title: ["updated"]))?)?;
    assert_eq!(read(&NodeStore::open(&path)?)?, "updated");
    println!("UPDATE and READ: a = updated");
    store.delete("a")?;
    assert_eq!(read(&NodeStore::open(&path)?)?, "<empty>");
    assert!(store.delete("a").is_err());
    println!("DELETE and READ: no nodes");
    println!("Parquet file: {}", path.display());
    Ok(())
}
