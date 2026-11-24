//! Shared graph data for the BaseFrame GQL lessons. No Model or Corpus is needed.
use gds::collections::dataset::base_frame::graph_source::{GraphSources, LinkSource, NodeSource};
use gds::tbl_def;

pub fn sources() -> Result<GraphSources, Box<dyn std::error::Error>> {
    // Identity and labels are metadata columns; title and status are user data.
    let nodes = tbl_def!(
        (id: ["a", "b", "c"]),
        (label: ["Document", "Document", "Document"]),
        (title: ["Concurrency", "Pregel", "Scratch"]),
        (status: ["published", "published", "draft"]),
    )?;
    // Stored endpoints never change when a query traverses in reverse.
    let links = tbl_def!(
        (id: ["ab", "bc", "ac"]),
        (source: ["a", "b", "a"]),
        (target: ["b", "c", "c"]),
        (kind: ["REFERENCES", "REFERENCES", "MENTIONS"]),
    )?;
    Ok(GraphSources::new(
        NodeSource::from_lazy(nodes.lazy())?,
        LinkSource::from_lazy(links.lazy())?,
    ))
}
