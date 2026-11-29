//! Persistent single-node CRUD with a GQL MATCH/RETURN read.
//!
//! Question: What does an analytical write leave on disk?
//! A typed Node write saves the current Node table to Parquet. After each write,
//! compare a GQL read from the in-memory store with a read from the reopened file.
//!
//! Layer: Kernel. Target: empirical adequacy and conceptual validity.
//! cargo run -p gds --example dataset_bf_node_gql_crud
//! An optional path can be supplied after `--`; it must not already exist.
//! Without one, a unique file is created in the system temporary directory.
//! This slice uses typed row writes, not GQL write clauses or Link mutations.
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
    // tbl_def! builds an in-memory DataFrame. The empty slice supplies the
    // schema for a new Parquet-backed NodeStore; create refuses an existing path.
    let empty = tbl_def!((id: ["a"]), (title: ["first"]))?.slice(0, 0);
    let mut store = NodeStore::create(&path, empty)?;
    println!("1. Create an empty Node store on disk: {}", path.display());
    // GQL reads the current Node table. This Node-only question needs no Links;
    // the empty Link DataFrame supplies the graph source's required shape.
    let read = |store: &NodeStore| -> Result<GDSDataFrame, Box<dyn std::error::Error>> {
        let links = tbl_def!((id: ["l"]), (source: ["a"]), (target: ["a"]))?.slice(0, 0);
        let sources = GraphSources::new(
            NodeSource::from_lazy(store.nodes().lazy())?,
            LinkSource::from_lazy(links.lazy())?,
        );
        let query = gql_return!(matching(node("n"), []); n.title as title);
        Ok(Statement::new(query, sources).run(None, None)?)
    };
    let show = |label: &str, store: &NodeStore| -> Result<(), Box<dyn std::error::Error>> {
        let memory = read(store)?;
        let reopened = read(&NodeStore::open(&path)?)?;
        assert!(memory.dataframe().equals(reopened.dataframe()));
        println!("\n{label}\n   MATCH (n) RETURN n.title");
        println!(
            "   In memory and after reopening:\n{}",
            reopened.dataframe()
        );
        Ok(())
    };

    // Each typed mutation saves the entire current table; the query is a read.
    store.insert(&tbl_def!((id: ["a"]), (title: ["first"]))?)?;
    show("2. Insert Node a with title 'first'.", &store)?;
    store.update("a", &tbl_def!((id: ["a"]), (title: ["updated"]))?)?;
    show(
        "3. Replace Node a's row, keeping its identity and updating its title.",
        &store,
    )?;
    store.delete("a")?;
    show("4. Delete Node a; the query now returns no rows.", &store)?;
    println!("\nThe file holds the final empty table; earlier states appear in the output.");
    Ok(())
}
