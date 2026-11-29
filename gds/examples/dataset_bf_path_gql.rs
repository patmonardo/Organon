//! Walk through a Path's owned definitions, GQL inspection, matching and restore.
//! cargo run -p gds --example dataset_bf_path_gql
use gds::collections::dataframe::{lit, pl::DataFrame, GDSDataFrame};
use gds::collections::dataset::{
    base_frame::{
        graph_source::{GraphSources, LinkSource, NodeSource},
        BaseFrame,
    },
    core::frame::ConceptDriver,
    dsl::functions::graph::{matching, node, outgoing},
    link::component::Link,
    node::component::Node,
    path::{
        component::Path,
        pattern::{Pattern, PatternItem},
    },
};
use gds::{gql_return, tbl_def};

fn node_definition(name: &str, identity: Option<&str>) -> Node {
    let mut node = BaseFrame::of(GDSDataFrame::new(DataFrame::empty()))
        .node()
        .clone();
    node.set_identifier(name);
    node.set_label("Activity");
    if let Some(id) = identity {
        node.set_identity(Some(lit(id.to_owned())));
    }
    node
}

fn dependency_definition(name: &str) -> Link {
    let mut link = BaseFrame::of(GDSDataFrame::new(DataFrame::empty()))
        .link()
        .clone();
    link.set_identifier(name);
    link.set_type("DEPENDS_ON");
    link
}

fn show_matches(path: &mut Path) -> Result<(), Box<dyn std::error::Error>> {
    while path.next_match()? {
        for value in path.pattern_values() {
            let mut parts = Vec::new();
            for element in value.elements {
                parts.push(match element {
                    PatternItem::Node(node) => format!("({})", node.id().unwrap_or("?")),
                    PatternItem::Link(link) => format!("-[{}]->", link.record.id()),
                });
            }
            println!("  {}", parts.join(" "));
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("1. Start with a tiny data graph of activities and their dependencies.");
    let nodes = tbl_def!((id: ["explain", "reason", "observe"]),
        (label: ["Activity", "Activity", "Activity"]))?;
    let links = tbl_def!((id: ["explain-reason", "reason-observe"]),
        (source: ["explain", "reason"]), (target: ["reason", "observe"]),
        (kind: ["DEPENDS_ON", "DEPENDS_ON"]))?;
    println!("{}", links.dataframe());
    let sources = GraphSources::new(
        NodeSource::from_lazy(nodes.lazy())?,
        LinkSource::from_lazy(links.lazy())?,
    );

    println!("\n2. Give Path a Pattern: five ordered Node/Link definitions.");
    println!("(result:Activity)-[:DEPENDS_ON]->(step:Activity)-[:DEPENDS_ON]->(base:Activity)");
    println!("result is constrained to the identity 'explain'. Nothing has traversed yet.");
    let mut pattern = Pattern::new();
    pattern.set_identifier(Some("explanation-dependencies".into()));
    pattern.add_element(node_definition("result", Some("explain")))?;
    pattern.add_element(dependency_definition("first"))?;
    pattern.add_element(node_definition("step", None))?;
    pattern.add_element(dependency_definition("second"))?;
    pattern.add_element(node_definition("base", None))?;
    let mut path = Path::from_graph(sources);
    path.add_pattern(pattern);

    println!("\n3. Ask Path's adapter for its Object Frames and query their definition view.");
    let frames = path.frames()?;
    println!(
        "Path holds {} named Object Frames, including its lowered plan and graph-source plans.",
        frames.names().count()
    );
    println!("The definition view describes Path, Pattern and each element occurrence as Nodes.");
    println!("HAS_PATTERN/HAS_ELEMENT express ownership. NEXT expresses chain order.");
    println!("Labels, link types and property-constraint names are Objects too.");
    println!("The lowered plan and constraint expressions remain executable definitions in the original Frames;");
    println!("this view does not expand their expression/optimizer trees or execute them.\n");

    println!("MATCH (p:Pattern)-[:HAS_ELEMENT]->(e) RETURN p.name, e.position, e.label, e.name\n");
    let query = gql_return!(matching(node("p").with_label("Pattern"), [
        outgoing("r", node("e")).with_type("HAS_ELEMENT"),
    ]); p.name as pattern, e.position as position, e.label as element_kind, e.name as identifier);
    println!(
        "{}",
        frames
            .query::<Path>("definition", query, None)?
            .dataframe()
            .dataframe()
    );

    println!("\nMATCH (a)-[:NEXT]->(b) RETURN a.name, b.name\n");
    let query = gql_return!(matching(node("a"), [outgoing("r", node("b")).with_type("NEXT")]);
        a.name as before, b.name as after);
    println!(
        "{}",
        frames
            .query::<Path>("definition", query, None)?
            .dataframe()
            .dataframe()
    );

    println!(
        "\nMATCH (e:LinkPattern)-[:HAS_TYPE]->(t:LinkType) RETURN e.name, t.name, e.direction\n"
    );
    let query = gql_return!(matching(node("e").with_label("LinkPattern"), [
        outgoing("r", node("t").with_label("LinkType")).with_type("HAS_TYPE"),
    ]); e.name as identifier, t.name as link_type, e.direction as direction);
    println!(
        "{}",
        frames
            .query::<Path>("definition", query, None)?
            .dataframe()
            .dataframe()
    );

    println!("\n4. Now execute the Pattern against the data graph with next_match().");
    println!("The previous queries described the Pattern; this traversal finds actual records:");
    show_matches(&mut path)?;

    println!("\n5. Reconstruct Path from its Object Frames and traverse again.");
    let mut restored = Path::from_frames(&frames)?;
    show_matches(&mut restored)?;
    println!("Definitions survive reconstruction; active cursors and bindings start fresh.");
    println!(
        "No folder was opened and no files were saved. The existing folder format is unchanged."
    );
    Ok(())
}
