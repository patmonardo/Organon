//! Candidate selection for eager Path traversal. Corresponds to FlowQuery
//! graph/data_resolver.ts and namespaces.ts. MIT notice in ../../node/FLOWQUERY-LICENSE.
use super::super::{default_graph::DefaultGraph, gql_ir::Direction, source_access};
use super::*;
use crate::collections::dataframe::pl::{DataFrame, DataType, Series};
use std::collections::BTreeMap;

fn error(message: impl Into<String>) -> PolarsError {
    PolarsError::ComputeError(message.into().into())
}

fn graph<'a>(db: &'a Database, name: &str) -> PolarsResult<&'a DefaultGraph> {
    db.get_graph(name)
        .ok_or_else(|| error(format!("Graph {name} is not bound")))
}

/// Match the union of sparse properties by name. Never stringify incompatible
/// columns or collapse two occurrences with equal graph-local IDs.
fn union(mut frames: Vec<ResolvedFrame>, required: &[&str]) -> PolarsResult<ResolvedFrame> {
    if frames.len() == 1 {
        return Ok(frames.pop().unwrap());
    }
    let traced = frames.iter().any(|frame| !frame.sources.is_empty());
    let mut sources = Vec::new();
    let mut records = Vec::with_capacity(frames.len());
    for frame in frames {
        if traced && frame.sources.is_empty() {
            sources.resize(sources.len() + frame.records.row_count(), None);
        } else {
            sources.extend(frame.sources);
        }
        records.push(frame.records);
    }
    Ok(ResolvedFrame {
        records: union_records(records, required)?,
        sources,
    })
}

pub(in crate::collections::dataset::base_frame) fn union_records(
    frames: Vec<GDSDataFrame>,
    required: &[&str],
) -> PolarsResult<GDSDataFrame> {
    if frames.is_empty() {
        let columns = required
            .iter()
            .map(|name| Series::new_empty((*name).into(), &DataType::String).into())
            .collect();
        return Ok(DataFrame::new(0, columns)?.into());
    }
    let mut schema = BTreeMap::new();
    for frame in &frames {
        for column in frame.dataframe().columns() {
            let dtype = schema
                .entry(column.name().clone())
                .or_insert(DataType::Null);
            if *dtype == DataType::Null {
                *dtype = column.dtype().clone();
            } else if column.dtype() != &DataType::Null && dtype != column.dtype() {
                return Err(error(format!(
                    "incompatible catalog property {}: {} and {}",
                    column.name(),
                    dtype,
                    column.dtype()
                )));
            }
        }
    }
    let mut output: Option<GDSDataFrame> = None;
    for frame in frames {
        let columns = schema
            .iter()
            .map(
                |(name, dtype)| match frame.dataframe().column(name.as_str()) {
                    Ok(column) if column.dtype() == dtype => column.clone(),
                    _ => Series::full_null(name.clone(), frame.row_count(), dtype).into(),
                },
            )
            .collect();
        let aligned = GDSDataFrame::new(DataFrame::new(frame.row_count(), columns)?);
        if let Some(out) = &mut output {
            out.vstack_in_place(&aligned)?;
        } else {
            output = Some(aligned);
        }
    }
    Ok(output.unwrap())
}

pub(super) fn nodes(
    db: &Database,
    node: Option<&Node>,
    args: Option<&SourceArguments>,
    context: &mut SourceContext,
    cache: &mut DataCache,
) -> PolarsResult<ResolvedFrame> {
    let labels = node.map(Node::labels).unwrap_or_default();
    let all = node.is_some_and(Node::all_labels);
    let mut definitions = Vec::new();
    let mut graphs = Vec::new();
    if let Some(name) = node.and_then(Node::graph) {
        let bound = graph(db, name)?;
        if all || labels.is_empty() {
            graphs.push((bound, labels));
        } else {
            graphs.extend(
                labels
                    .iter()
                    .map(|label| (bound, std::slice::from_ref(label))),
            );
        }
    } else if all {
        let Some(bound) = db
            .default_graph()
            .filter(|_| labels.iter().all(|l| !db.nodes().contains_key(l)))
        else {
            return Err(error(
                "all-label MATCH requires a default graph without shadowing definitions",
            ));
        };
        graphs.push((bound, labels));
    } else if labels.is_empty() {
        definitions.extend(db.nodes().iter());
        graphs.extend(db.graphs().values().map(|bound| (bound, labels)));
    } else {
        for label in labels {
            if let Some(definition) = db.nodes().get(label) {
                definitions.push((label, definition));
            } else if let Some(bound) = db.default_graph() {
                graphs.push((bound, std::slice::from_ref(label)));
            } else if labels.len() == 1 {
                return Err(error(format!("Physical node not found for label {label}")));
            }
        }
    }
    let mut frames = Vec::new();
    // Unlabelled nodes scan definitions without supplying pattern properties.
    let derived = if !definitions.is_empty() && !labels.is_empty() {
        arguments::extract(node.map(Node::properties), args)?
    } else {
        None
    };
    for (name, definition) in definitions {
        frames.push(read_node(
            &NodeInput::Definition(definition.clone()),
            &format!("node:{name}"),
            derived.as_ref().or(args),
            context,
            cache,
        )?);
    }
    for (bound, wanted) in graphs {
        let access =
            NodeSourceAccess::new(bound.node_provider()).map_err(SourceError::into_polars)?;
        let mut frame = read_node(
            &NodeInput::Provider(access),
            &format!("graph:nodes:{}", bound.graph_name()),
            args,
            context,
            cache,
        )?;
        let request = NodeScanRequest {
            labels: wanted.to_vec(),
            ..Default::default()
        };
        frame.records = source_access::node_labels(frame.records, &request)
            .map_err(SourceError::into_polars)?;
        frames.push(frame);
    }
    union(frames, &["id"])
}

fn matches_endpoint(pattern: Option<&Node>, declared: Option<&Node>) -> bool {
    let labels = pattern.map(Node::labels).unwrap_or_default();
    labels.is_empty()
        || declared
            .and_then(Node::label)
            .is_some_and(|label| labels.iter().any(|l| l == label))
}

fn endpoint_namespace<'a>(db: &'a Database, endpoint: Option<&'a Node>) -> Option<&'a str> {
    let node = endpoint?;
    if let Some(name) = node.graph() {
        return Some(name);
    }
    if db.nodes().contains_key(node.label()?) {
        return None;
    }
    db.default_graph().map(DefaultGraph::graph_name)
}

pub(super) fn links(
    db: &Database,
    link: Option<&Link>,
    left: Option<&Node>,
    right: Option<&Node>,
    args: Option<&SourceArguments>,
    context: &mut SourceContext,
    cache: &mut DataCache,
) -> PolarsResult<ResolvedFrame> {
    let types = link.map(Link::types).unwrap_or_default();
    let (source, target) = if link.is_some_and(|l| l.direction() == Direction::Incoming) {
        (right, left)
    } else {
        (left, right)
    };
    let mut frames = Vec::new();
    let mut graphs = Vec::new();
    if let Some(name) = link.and_then(Link::graph) {
        let bound = graph(db, name)?;
        if types.is_empty() {
            graphs.push((bound, None));
        } else {
            graphs.extend(types.iter().map(|kind| (bound, Some(kind))));
        }
    } else {
        let kinds: Vec<_> = if types.is_empty() {
            db.links().keys().collect()
        } else {
            types.iter().collect()
        };
        let mut derived = None;
        for kind in kinds {
            let Some(entries) = db.links().get(kind) else {
                if let Some(default) = db.default_graph() {
                    graphs.push((default, Some(kind)));
                }
                continue;
            };
            for (endpoints, definition) in entries {
                let declared = definition.link();
                if !matches_endpoint(source, declared.source())
                    || !matches_endpoint(target, declared.target())
                {
                    continue;
                }
                if frames.is_empty() {
                    derived = arguments::extract(link.map(Link::properties), args)?;
                }
                let key = format!("link:{:?}", (kind, endpoints));
                let mut frame = read_link(
                    &LinkInput::Definition(definition.clone()),
                    &key,
                    derived.as_ref().or(args),
                    context,
                    cache,
                )?;
                let mut columns = Vec::new();
                for (name, endpoint) in [
                    ("_leftGraph", declared.source()),
                    ("_rightGraph", declared.target()),
                ] {
                    if let Some(namespace) = endpoint_namespace(db, endpoint) {
                        columns.push(lit(namespace.to_owned()).alias(name));
                    }
                }
                if !columns.is_empty() {
                    frame.records = frame
                        .records
                        .lazy()
                        .with_columns_exprs(columns)
                        .collect()?
                        .into();
                }
                frames.push(frame);
            }
        }
        if types.is_empty() {
            graphs.extend(db.graphs().values().map(|g| (g, None)));
        } else if frames.is_empty() && db.default_graph().is_none() {
            return Err(error(format!(
                "No physical relationships found for type {}",
                types.join(", ")
            )));
        }
    }
    for (bound, kind) in graphs {
        let access =
            LinkSourceAccess::new(bound.link_provider()).map_err(SourceError::into_polars)?;
        let mut frame = read_link(
            &LinkInput::Provider(access),
            &format!("graph:links:{}", bound.graph_name()),
            args,
            context,
            cache,
        )?;
        let request = LinkScanRequest {
            kind: kind.cloned(),
            ..Default::default()
        };
        frame.records = source_access::link_kind(frame.records.lazy(), &request)
            .map_err(SourceError::into_polars)?
            .collect()?
            .into();
        frames.push(frame);
    }
    union(frames, &["id", "source", "target", "kind"])
}
