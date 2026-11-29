//! Persistent single-node CRUD with a GQL MATCH/RETURN read.
//!
//! Question: What does an analytical write leave on disk?
//! A typed Node write replaces a Parquet table. Each MATCH reads a freshly reopened file.
//! cargo run -p gds --example dataset_bf_node_gql_crud
//! An optional path can be supplied after `--`; it must not already exist.
//! Without one, a unique file is created in the system temporary directory.
//! This slice uses typed row writes; it does
//! not implement Cypher CREATE/SET/DELETE or Link mutations.
use gds::collections::dataframe::GDSDataFrame;
use gds::collections::dataset::base_frame::{
    graph_source::{GraphSources, LinkSource, NodeSource},
    node_store::NodeStore,
    statement::Statement,
};
use gds::collections::dataset::dsl::functions::graph::{matching, node};
use gds::{gql_return, tbl_def};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("What does an analytical write leave on disk?\n");

    let path = std::env::args_os()
        .nth(1)
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!("organon-gql-crud-{}.parquet", uuid::Uuid::new_v4()))
        });
    let empty = tbl_def!((id: ["a"]), (title: ["first"]))?.slice(0, 0);
    let mut store = NodeStore::create(&path, empty)?;
    store.insert(&tbl_def!((id: ["a"]), (title: ["first"]))?)?;
    let read = |store: &NodeStore| -> Result<GDSDataFrame, Box<dyn std::error::Error>> {
        let links = tbl_def!((id: ["l"]), (source: ["a"]), (target: ["a"]))?.slice(0, 0);
        let sources = GraphSources::new(
            NodeSource::from_lazy(store.nodes().lazy())?,
            LinkSource::from_lazy(links.lazy())?,
        );
        let query = gql_return!(matching(node("n"), []); n.title as title);
        Ok(Statement::new(query, sources).run(None, None)?)
    };
    println!(
        "1. CREATE a, then MATCH its title after reopening:\n{}",
        read(&NodeStore::open(&path)?)?.dataframe()
    );
    store.update("a", &tbl_def!((id: ["a"]), (title: ["updated"]))?)?;
    println!(
        "2. UPDATE the title at the same identity:\n{}",
        read(&NodeStore::open(&path)?)?.dataframe()
    );
    store.delete("a")?;
    println!(
        "3. DELETE a, then MATCH after reopening:\n{}",
        read(&NodeStore::open(&path)?)?.dataframe()
    );
    println!(
        "Each write saves the current table. The snapshot sequence lives in the lesson output."
    );
    println!("Parquet file: {}", path.display());
    Ok(())
}
