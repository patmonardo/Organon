//! An inline graph match shares DataFrame inputs and results. Only the
//! bounded pattern below can reach the BaseFrame runner.
use super::dataframe::{identifier, inline_frame, table, InputColumn};
use crate::applications::response::{err, ok};
use crate::collections::dataframe::{lit, GDSDataFrame};
use crate::collections::dataset::{
    base_frame::{
        compute::Runner,
        gql_ir::{BindingKind, NodePattern, Property},
        kg::KnowledgeGraph,
        statement::Statement,
    },
    dsl::functions::graph::{incoming, matching, node, outgoing},
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{collections::HashMap, error::Error};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Program {
    nodes: Vec<InputColumn>,
    links: Vec<InputColumn>,
    path: Path,
    returns: Vec<Projection>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Path {
    start: Node,
    links: Vec<Hop>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Node {
    variable: String,
    label: Option<String>,
    identity: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Direction {
    Incoming,
    Outgoing,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Hop {
    variable: String,
    direction: Direction,
    kind: Option<String>,
    target: Node,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Projection {
    variable: String,
    property: String,
    alias: String,
}

impl Node {
    fn lower(self) -> Result<NodePattern> {
        if !identifier(&self.variable) {
            return Err("Invalid Node variable".into());
        }
        let mut pattern = node(self.variable);
        if let Some(label) = self.label {
            if !identifier(&label) {
                return Err("Invalid Node label".into());
            }
            pattern = pattern.with_label(label);
        }
        if let Some(id) = self.identity {
            if id.is_empty() || id.encode_utf16().count() > 256 {
                return Err("Invalid Node identity".into());
            }
            pattern = pattern.with_identity(lit(id));
        }
        Ok(pattern)
    }
}

fn required(frame: &GDSDataFrame, names: &[&str]) -> Result<()> {
    for name in names {
        let column = frame.get_column(name)?;
        if column.str()?.iter().any(|v| v.is_none_or(str::is_empty)) {
            return Err(format!("Expected nonempty strings in {name}").into());
        }
    }
    Ok(())
}

fn collect(program: Program) -> Result<Value> {
    let Program {
        nodes,
        links,
        path,
        returns,
    } = program;
    if path.links.len() > 2 || !(1..=32).contains(&returns.len()) {
        return Err("Expected at most two hops and 1–32 projected fields".into());
    }
    let nodes = inline_frame(nodes)?;
    let links = if links.is_empty() {
        KnowledgeGraph::empty()?.links().clone()
    } else {
        inline_frame(links)?
    };
    // A two-hop self-join can otherwise square the input size.
    if (!path.links.is_empty() && links.row_count() == 0)
        || (path.links.len() == 2 && links.row_count() > 31)
    {
        return Err("A walk needs Links, at most 31 for two hops".into());
    }
    required(&nodes, &["id", "label"])?;
    required(&links, &["id", "source", "target", "kind"])?;
    let graph = KnowledgeGraph::new(nodes, links)?;
    let mut variables = HashMap::from([(path.start.variable.clone(), BindingKind::Node)]);
    let mut hops = Vec::new();
    for hop in path.links {
        if !identifier(&hop.variable)
            || variables
                .insert(hop.variable.clone(), BindingKind::Link)
                .is_some()
        {
            return Err("Expected a fresh Link variable".into());
        }
        if let Some(BindingKind::Link) =
            variables.insert(hop.target.variable.clone(), BindingKind::Node)
        {
            return Err("Node and Link variables cannot overlap".into());
        }
        let target = hop.target.lower()?;
        let mut pattern = match hop.direction {
            Direction::Incoming => incoming(hop.variable, target),
            Direction::Outgoing => outgoing(hop.variable, target),
        };
        if let Some(kind) = hop.kind {
            if !identifier(&kind) {
                return Err("Invalid Link type".into());
            }
            pattern = pattern.with_type(kind);
        }
        hops.push(pattern);
    }
    let mut aliases = std::collections::HashSet::new();
    let mut fields = Vec::new();
    for item in returns {
        let source = match variables.get(&item.variable) {
            Some(BindingKind::Node) => graph.nodes(),
            Some(BindingKind::Link) => graph.links(),
            _ => return Err("Unknown graph variable".into()),
        };
        if !identifier(&item.property)
            || !identifier(&item.alias)
            || !aliases.insert(item.alias.clone())
        {
            return Err("Invalid property or duplicate output alias".into());
        }
        let _ = source.get_column(&item.property)?;
        fields.push(Property::new(item.variable, item.property).alias(item.alias));
    }
    let query = matching(path.start.lower()?, hops).returning(fields);
    let mut runner = Runner::new(Statement::new(query, graph.sources()), None).with_provenance();
    runner.run()?;
    let base = runner.base().ok_or("Missing BaseFrame")?;
    if base.row_count() > 1000 || runner.provenance().len() != base.row_count() {
        return Err("Unexpected BaseFrame cardinality".into());
    }
    let mut bindings = Vec::new();
    for group in runner.provenance() {
        let mut row = serde_json::Map::new();
        for variable in variables.keys() {
            let id = group
                .binding(variable)
                .and_then(|binding| binding.id.as_ref())
                .ok_or("Missing graph identity")?;
            row.insert(variable.clone(), json!(id));
        }
        bindings.push(row);
    }
    let frame = table(
        base.dataframe(),
        base.plan().explain(false)?,
        base.plan().explain(true)?,
    )?;
    Ok(json!({"table":frame, "bindings":bindings}))
}

pub(super) fn handle(request: &Value, op: &str) -> Value {
    let result = serde_json::from_value::<Program>(request["program"].clone())
        .map_err(Into::into)
        .and_then(collect);
    match result {
        Ok(data) => ok(op, data),
        Err(error) => err(op, "INVALID_BASEFRAME", error.to_string()),
    }
}
