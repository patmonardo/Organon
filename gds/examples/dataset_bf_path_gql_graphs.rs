//! Resolve a token pattern against two graphs that reuse the same local IDs.
//! cargo run -p gds --example dataset_bf_path_gql_graphs
use gds::collections::dataframe::{
    pl::{DataFrame, NamedFrom, Series},
    GDSDataFrame,
};
use gds::collections::dataset::{
    base_frame::{
        data_resolver::DataResolver, database::Database, default_graph::DefaultGraph,
        kg::KnowledgeGraph, BaseFrame,
    },
    path::pattern::Pattern,
};
use gds::tbl_def;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut database = Database::default();
    for (name, verb) in [("default", "sing"), ("observations", "fly")] {
        let nodes = tbl_def!(
            (id: ["t1","t2"]),
            (label: ["Token","Token"]),
        )?;
        let nodes = nodes.hstack(&[Series::new("word".into(), ["birds", verb])])?;
        let links = tbl_def!(
            (id: ["e1"]), (source: ["t1"]), (target: ["t2"]), (kind: ["NEXT"]),
        )?;
        let graph = KnowledgeGraph::new(nodes, links)?;
        database.bind_graph(name, Some(DefaultGraph::new(name, graph.sources())?))?;
    }

    let blank = BaseFrame::of(GDSDataFrame::new(DataFrame::empty()));
    let mut resolver = DataResolver::from_database(&database);
    for (source, target, expected) in [
        ("default", "default", 1),
        ("observations", "observations", 1),
        ("default", "observations", 0),
    ] {
        let mut first = blank.node().clone();
        first.set_identifier("a");
        first.set_label("Token");
        first.set_graph(Some(source.into()));
        let mut next = blank.link().clone();
        next.set_type("NEXT");
        next.set_graph(Some(source.into()));
        let mut last = first.clone();
        last.set_identifier("b");
        last.set_graph(Some(target.into()));
        let mut pattern = Pattern::new();
        pattern.add_element(first)?;
        pattern.add_element(next)?;
        pattern.add_element(last)?;
        pattern.fetch_data_with(&mut resolver)?;
        let mut count = 0;
        while pattern.next()? {
            let row = pattern.bindings();
            println!(
                "{source}  {} {}",
                row["a"].property("word")?,
                row["b"].property("word")?
            );
            count += 1;
        }
        if count == 0 {
            println!("{source} -> {target}  no match");
        }
        assert_eq!(count, expected);
    }
    let scans = resolver.source_context().stats().scans;
    println!("{scans} source scans");
    assert_eq!(scans, 4);
    resolver.close()?;
    Ok(())
}
