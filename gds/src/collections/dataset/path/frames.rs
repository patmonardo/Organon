//! Path owns the Frames of its plan, graph sources and Pattern objects.
//! Definitions persist; active cursors, claims and bindings start fresh.
//!
//! | Frame | Contents |
//! |---|---|
//! | `plan` | Lowered Polars execution plan. |
//! | `properties`, `steps` | Saved walks and their ordered references within a Mark. |
//! | `managed`, `match` | Managed-object version, graph presence, and matching options. |
//! | `graph_nodes`, `graph_links` | Source scan plans when a graph is bound. |
//! | `patterns` | Ordered Pattern definitions. |
//! | `objects` | Index of additional persisted tables. |
//!
//! Managed Paths also keep each Pattern's ordered elements in
//! `pattern_{p}_elements`. Element tables use `pattern_{p}_element_{e}_`
//! followed by `config`, `labels`, `properties`, `expressions`, and
//! the applicable `appearance`, `plan`, or `data` suffix.

use super::walk;
use super::{
    component::Path,
    pattern::{Pattern, PatternElement},
    patterns::Patterns,
};
use crate::collections::dataset::core::idea::{Moment, Triad};
use crate::collections::dataframe::pl::{DataFrame, DataType};
use crate::collections::dataframe::{GDSDataFrame, GDSExpr, GDSPlan};
use crate::collections::dataset::{
    base_frame::{
        gql_ir::Direction,
        graph_source::{GraphSources, LinkSource, NodeSource},
        plan_frame, plan_from,
    },
    core::{
        frame::{ConceptDriver, ConceptFrames, FrameError, FrameSchema},
        table::Table,
    },
    link::{component::Link, data::LinkData, hops::Hops, object::LinkObject},
    node::component::Node,
};
use std::collections::{BTreeMap, BTreeSet};

const COMPONENT: &str = "path";

const PLAN: &str = "plan";
const MANAGED: &str = "managed";
const MATCH_OPTIONS: &str = "match";
const GRAPH_NODES: &str = "graph_nodes";
const GRAPH_LINKS: &str = "graph_links";
const PATTERNS: &str = "patterns";
const OBJECTS: &str = "objects";

impl ConceptDriver for Path {
    const COMPONENT: &'static str = COMPONENT;
    const MOMENTS: Option<Triad<Moment>> = Some(Triad {
        a: Moment::new("Which plan defines the Path?", &[PLAN]),
        u: Moment::new("Which walks were recorded?", &[walk::PROPERTIES]),
        m: Moment::new(
            "Which sequence of Nodes and Links witnesses each match?",
            &[walk::PROPERTIES, walk::STEPS],
        ),
    });

    fn schemas() -> Vec<FrameSchema> {
        vec![bytes_schema(PLAN)]
    }
    fn optional_schemas() -> Vec<FrameSchema> {
        walk::schemas()
    }
    fn object_frame_index() -> Option<&'static str> {
        Some(OBJECTS)
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        let mut frames = ConceptFrames::new().with(PLAN, plan_frame(self.plan(), COMPONENT)?);
        if self.graph_sources().is_none()
            && self.patterns().patterns().is_empty()
            && !self.optional_match()
        {
            return walk::write(frames, self.walks());
        }
        frames = frames.with(
            MANAGED,
            Table::new(COMPONENT)
                .u64("version", vec![1])
                .bool("has_graph", vec![self.graph_sources().is_some()])
                .build()?,
        );
        frames = frames.with(
            MATCH_OPTIONS,
            Table::new(COMPONENT)
                .bool("optional", vec![self.optional_match()])
                .build()?,
        );
        if let Some(graph) = self.graph_sources() {
            frames = frames
                .with(
                    GRAPH_NODES,
                    plan_frame(&graph.nodes.scan().plan(), COMPONENT)?,
                )
                .with(
                    GRAPH_LINKS,
                    plan_frame(&graph.links.scan().plan(), COMPONENT)?,
                );
        }
        let patterns = self.patterns().patterns();
        frames = frames.with(
            PATTERNS,
            Table::new(COMPONENT)
                .positions("position", patterns.len())
                .opt_text(
                    "identifier",
                    patterns
                        .iter()
                        .map(|pattern| pattern.identifier().map(str::to_owned))
                        .collect(),
                )
                .build()?,
        );
        for (p, pattern) in patterns.iter().enumerate() {
            let prefix = format!("pattern_{p}");
            frames = frames.with(
                format!("{prefix}_elements"),
                Table::new(COMPONENT)
                    .positions("position", pattern.chain().len())
                    .text(
                        "kind",
                        pattern.chain().iter().map(|element| match element {
                            PatternElement::Node(_) => "node",
                            PatternElement::Link(_) => "link",
                        }),
                    )
                    .build()?,
            );
            for (e, element) in pattern.chain().iter().enumerate() {
                let prefix = format!("{prefix}_element_{e}");
                let (
                    identifier,
                    graph,
                    labels,
                    all_labels,
                    direction,
                    hops,
                    properties,
                    identity,
                    has_data,
                ) = match element {
                    PatternElement::Node(node) => (
                        node.identifier(),
                        node.graph(),
                        node.labels(),
                        node.all_labels(),
                        "",
                        Hops::default(),
                        node.properties(),
                        node.identity(),
                        false,
                    ),
                    PatternElement::Link(link) => (
                        link.identifier(),
                        link.graph(),
                        link.types(),
                        false,
                        match link.direction() {
                            Direction::Outgoing => "outgoing",
                            Direction::Incoming => "incoming",
                        },
                        *link.hops(),
                        link.properties(),
                        None,
                        link.get_data().is_some(),
                    ),
                };
                frames = frames
                    .with(
                        format!("{prefix}_config"),
                        Table::new(COMPONENT)
                            .opt_text("identifier", vec![identifier.map(str::to_owned)])
                            .opt_text("graph", vec![graph.map(str::to_owned)])
                            .bool("all_labels", vec![all_labels])
                            .text("direction", [direction])
                            .u64("min", vec![hops.min as u64])
                            .opt_i64("max", vec![Some(hops.max)])
                            .bool("has_identity", vec![identity.is_some()])
                            .bool("has_data", vec![has_data])
                            .build()?,
                    )
                    .with(
                        format!("{prefix}_labels"),
                        Table::new(COMPONENT)
                            .text("value", labels.iter().cloned())
                            .build()?,
                    )
                    .with(
                        format!("{prefix}_properties"),
                        Table::new(COMPONENT)
                            .text("name", properties.keys().cloned())
                            .build()?,
                    )
                    .with(
                        format!("{prefix}_expressions"),
                        plan_frame(&properties_plan(properties, identity), COMPONENT)?,
                    );
                frames = match element {
                    PatternElement::Node(node) => {
                        frames.with(format!("{prefix}_appearance"), node.dataframe().clone())
                    }
                    PatternElement::Link(link) => {
                        let mut frames = frames.with(
                            format!("{prefix}_plan"),
                            plan_frame(&link.lazyframe().plan(), COMPONENT)?,
                        );
                        if let Some(data) = link.get_data() {
                            frames = frames
                                .with(format!("{prefix}_data"), data.object().dataframe().clone());
                        }
                        frames
                    }
                };
            }
        }
        let names: BTreeSet<_> = frames
            .names()
            .filter(|name| *name != PLAN)
            .map(str::to_owned)
            .collect();
        frames = frames.with(OBJECTS, Table::new(COMPONENT).text("name", names).build()?);
        walk::write(frames, self.walks())
    }
    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let mut expected = BTreeSet::new();
        let mut path = Self::new(read_plan(frames, PLAN, &mut expected)?);
        if frames.get(MANAGED).is_some() {
            require(
                frames,
                FrameSchema::closed(OBJECTS, [("name", DataType::String)]),
                &mut expected,
            )?;
            require(
                frames,
                FrameSchema::closed(
                    MANAGED,
                    [
                        ("version", DataType::UInt64),
                        ("has_graph", DataType::Boolean),
                    ],
                ),
                &mut expected,
            )?;
            let managed = frames.rows(COMPONENT, MANAGED)?;
            managed.one()?;
            if managed.u64("version")?[0] != 1 {
                return Err(FrameError::refused(
                    COMPONENT,
                    "unsupported managed-object version",
                ));
            }
            if managed.bool("has_graph")?[0] {
                let nodes =
                    NodeSource::from_lazy(read_plan(frames, GRAPH_NODES, &mut expected)?.lazy())?;
                let links =
                    LinkSource::from_lazy(read_plan(frames, GRAPH_LINKS, &mut expected)?.lazy())?;
                path.bind_graph(GraphSources::new(nodes, links));
            }
            require(
                frames,
                FrameSchema::closed(
                    PATTERNS,
                    [
                        ("position", DataType::UInt64),
                        ("identifier", DataType::String),
                    ],
                ),
                &mut expected,
            )?;
            let rows = frames.rows(COMPONENT, PATTERNS)?;
            let positions = rows.u64("position")?;
            let identifiers = rows.opt_text("identifier")?;
            let mut patterns = Vec::new();
            for (p, position) in positions.iter().enumerate() {
                if *position != p as u64 {
                    return Err(FrameError::refused(
                        COMPONENT,
                        "pattern positions are out of order",
                    ));
                }
                let mut pattern = Pattern::new();
                pattern.set_identifier(identifiers[p].clone());
                let name = format!("pattern_{p}_elements");
                require(
                    frames,
                    FrameSchema::closed(
                        &name,
                        [("position", DataType::UInt64), ("kind", DataType::String)],
                    ),
                    &mut expected,
                )?;
                let elements = frames.rows(COMPONENT, &name)?;
                let positions = elements.u64("position")?;
                let kinds = elements.text("kind")?;
                for (e, position) in positions.iter().enumerate() {
                    if *position != e as u64 {
                        return Err(FrameError::refused(
                            COMPONENT,
                            "element positions are out of order",
                        ));
                    }
                    let prefix = format!("pattern_{p}_element_{e}");
                    let config_name = format!("{prefix}_config");
                    require(frames, config_schema(&config_name), &mut expected)?;
                    let config = frames.rows(COMPONENT, &config_name)?;
                    config.one()?;
                    let identifier = config.opt_text("identifier")?[0].clone();
                    let graph = config.opt_text("graph")?[0].clone();
                    let all_labels = config.bool("all_labels")?[0];
                    let direction = config.text("direction")?[0].clone();
                    let min = usize::try_from(config.u64("min")?[0])
                        .map_err(|_| FrameError::refused(COMPONENT, "hop minimum overflows usize"))?;
                    let max = config.opt_i64("max")?[0]
                        .ok_or_else(|| FrameError::refused(COMPONENT, "null hop maximum"))?;
                    if max < -1 || (max >= 0 && min as u64 > max as u64) {
                        return Err(FrameError::refused(COMPONENT, "invalid hop bounds"));
                    }
                    let has_identity = config.bool("has_identity")?[0];
                    let has_data = config.bool("has_data")?[0];
                    let labels_name = format!("{prefix}_labels");
                    require(
                        frames,
                        FrameSchema::closed(&labels_name, [("value", DataType::String)]),
                        &mut expected,
                    )?;
                    let labels = frames.rows(COMPONENT, &labels_name)?.text("value")?;
                    let properties_name = format!("{prefix}_properties");
                    require(
                        frames,
                        FrameSchema::closed(&properties_name, [("name", DataType::String)]),
                        &mut expected,
                    )?;
                    let names = frames.rows(COMPONENT, &properties_name)?.text("name")?;
                    if names.windows(2).any(|pair| pair[0] >= pair[1]) {
                        return Err(FrameError::refused(
                            COMPONENT,
                            "property names must be unique and sorted",
                        ));
                    }
                    let expression_plan =
                        read_plan(frames, &format!("{prefix}_expressions"), &mut expected)?;
                    let expressions = expression_plan.added_columns();
                    let wanted: Vec<_> = (0..names.len())
                        .map(|i| format!("property_{i}"))
                        .chain(has_identity.then(|| "identity".to_owned()))
                        .collect();
                    if expressions.iter().map(|(name, _)| name).ne(wanted.iter()) {
                        return Err(FrameError::refused(
                            COMPONENT,
                            "constraint expressions do not match their names",
                        ));
                    }
                    let properties = names
                        .into_iter()
                        .zip(expressions.iter().map(|(_, expr)| expr.clone()))
                        .collect();
                    match kinds[e].as_str() {
                        "node" => {
                            if direction != "" || has_data || min != 0 || max != 1 {
                                return Err(FrameError::refused(
                                    COMPONENT,
                                    "Node has Link configuration",
                                ));
                            }
                            let name = format!("{prefix}_appearance");
                            let appearance = require(
                                frames,
                                FrameSchema::open(&name, Vec::<(String, DataType)>::new()),
                                &mut expected,
                            )?
                            .clone();
                            let mut node = Node::new(appearance);
                            if let Some(identifier) = identifier {
                                node.set_identifier(identifier);
                            }
                            node.set_graph(graph);
                            node.set_labels(labels);
                            node.set_all_labels(all_labels);
                            node.set_properties(properties);
                            if has_identity {
                                node.set_identity(expressions.last().map(|(_, expr)| expr.clone()));
                            }
                            pattern.add_element(node)?;
                        }
                        "link" => {
                            if has_identity || all_labels {
                                return Err(FrameError::refused(
                                    COMPONENT,
                                    "Link has Node configuration",
                                ));
                            }
                            let mut link = Link::new(
                                read_plan(frames, &format!("{prefix}_plan"), &mut expected)?.lazy(),
                            );
                            if let Some(identifier) = identifier {
                                link.set_identifier(identifier);
                            }
                            link.set_graph(graph);
                            link.set_types(labels);
                            link.set_properties(properties);
                            link.set_hops(Hops { min, max });
                            link.set_direction(match direction.as_str() {
                                "outgoing" => Direction::Outgoing,
                                "incoming" => Direction::Incoming,
                                _ => {
                                    return Err(FrameError::refused(
                                        COMPONENT,
                                        "invalid Link direction",
                                    ))
                                }
                            });
                            if has_data {
                                let name = format!("{prefix}_data");
                                let frame = require(
                                    frames,
                                    FrameSchema::open(&name, Vec::<(String, DataType)>::new()),
                                    &mut expected,
                                )?
                                .clone();
                                let object = LinkObject::from_dataframe(frame)
                                    .map_err(|e| FrameError::refused(COMPONENT, e.to_string()))?;
                                link.set_data(Some(LinkData::new(object)));
                            }
                            pattern.add_element(link)?;
                        }
                        _ => {
                            return Err(FrameError::refused(
                                COMPONENT,
                                "unknown pattern element kind",
                            ))
                        }
                    }
                }
                // Incomplete chains may be built interactively, but are refused
                // at the persistence boundary. Variable-hop definitions persist
                // even though the first traversal slice cannot execute them.
                pattern.start_node()?;
                pattern.end_node()?;
                patterns.push(pattern);
            }
            path.set_patterns(Patterns::new(patterns));
            // Older managed Path frames have no Match configuration table.
            if frames.get(MATCH_OPTIONS).is_some() {
                require(
                    frames,
                    FrameSchema::closed(MATCH_OPTIONS, [("optional", DataType::Boolean)]),
                    &mut expected,
                )?;
                let operation = frames.rows(COMPONENT, MATCH_OPTIONS)?;
                operation.one()?;
                path.set_optional_match(operation.bool("optional")?[0]);
            }
        }
        let indexed: BTreeSet<_> = Self::object_frame_names(frames)?.into_iter().collect();
        let wanted: BTreeSet<_> = expected
            .iter()
            .filter(|name| name.as_str() != PLAN && name.as_str() != OBJECTS)
            .cloned()
            .collect();
        if indexed != wanted {
            return Err(FrameError::refused(
                COMPONENT,
                "object frame index does not match the managed objects",
            ));
        }
        path.walks = walk::read(frames)?;
        for schema in Self::optional_schemas() {
            if frames.get(schema.name()).is_some() {
                expected.insert(schema.name().to_owned());
            }
        }
        if frames.names().any(|name| !expected.contains(name)) {
            return Err(FrameError::refused(
                COMPONENT,
                "unrecognized managed-object frame",
            ));
        }
        Ok(path)
    }

    fn graph_sources(frames: &ConceptFrames, view: &str) -> Result<GraphSources, FrameError> {
        if view == "walks" {
            Self::check(frames)?;
            return walk::graph_sources(frames);
        }
        if view != "definition" {
            return Err(FrameError::refused(
                COMPONENT,
                format!("unknown graph view `{view}`"),
            ));
        }
        definition_graph(&Self::from_frames(frames)?)
    }
}

fn bytes_schema(name: &str) -> FrameSchema {
    FrameSchema::closed(name, [("bytes", DataType::Binary)])
}
fn config_schema(name: &str) -> FrameSchema {
    FrameSchema::closed(
        name,
        [
            ("identifier", DataType::String),
            ("graph", DataType::String),
            ("all_labels", DataType::Boolean),
            ("direction", DataType::String),
            ("min", DataType::UInt64),
            ("max", DataType::Int64),
            ("has_identity", DataType::Boolean),
            ("has_data", DataType::Boolean),
        ],
    )
}
fn require<'a>(
    frames: &'a ConceptFrames,
    schema: FrameSchema,
    expected: &mut BTreeSet<String>,
) -> Result<&'a GDSDataFrame, FrameError> {
    expected.insert(schema.name().to_owned());
    frames.require(COMPONENT, &schema)
}
fn read_plan(
    frames: &ConceptFrames,
    name: &str,
    expected: &mut BTreeSet<String>,
) -> Result<GDSPlan, FrameError> {
    require(frames, bytes_schema(name), expected)?;
    plan_from(frames, COMPONENT, name)
}
fn properties_plan(properties: &BTreeMap<String, GDSExpr>, identity: Option<&GDSExpr>) -> GDSPlan {
    let mut expressions: Vec<_> = properties
        .values()
        .enumerate()
        .map(|(index, expr)| expr.clone().alias(format!("property_{index}")))
        .collect();
    if let Some(expr) = identity {
        expressions.push(expr.clone().alias("identity"));
    }
    GDSDataFrame::new(DataFrame::empty())
        .lazy()
        .with_columns_exprs(expressions)
        .plan()
}

#[derive(Default)]
struct DefinitionNode {
    id: String,
    label: String,
    name: Option<String>,
    position: Option<u64>,
    direction: Option<String>,
    min: Option<u64>,
    max: Option<i64>,
    optional: Option<bool>,
    has_graph: Option<bool>,
    graph: Option<String>,
    all_labels: Option<bool>,
    has_identity: Option<bool>,
    has_data: Option<bool>,
}

impl DefinitionNode {
    fn new(id: impl Into<String>, label: &str, name: Option<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            name,
            ..Self::default()
        }
    }
}

/// Describe owned definitions, never scan the bound data graph or execute the
/// lowered plan. Occurrence IDs preserve anonymous and repeated identifiers.
fn definition_graph(path: &Path) -> Result<GraphSources, FrameError> {
    let mut root = DefinitionNode::new("path", "Path", None);
    root.optional = Some(path.optional_match());
    root.has_graph = Some(path.graph_sources().is_some());
    let mut nodes = vec![
        root,
        DefinitionNode::new("plan", "ExecutionPlan", Some("lowered".into())),
    ];
    let mut links = vec![("path".to_string(), "HAS_PLAN", "plan".to_string())];
    if path.graph_sources().is_some() {
        nodes.push(DefinitionNode::new("graph", "GraphSources", None));
        links.push(("path".into(), "USES_GRAPH", "graph".into()));
    }
    for (p, pattern) in path.patterns().patterns().iter().enumerate() {
        let id = format!("pattern:{p}");
        let mut record =
            DefinitionNode::new(&id, "Pattern", pattern.identifier().map(str::to_owned));
        record.position = Some(p as u64);
        nodes.push(record);
        links.push(("path".into(), "HAS_PATTERN", id.clone()));
        for (e, element) in pattern.chain().iter().enumerate() {
            let element_id = format!("{id}:element:{e}");
            let (mut record, labels, properties, label_kind, label_relation) = match element {
                PatternElement::Node(node) => {
                    let mut record = DefinitionNode::new(
                        &element_id,
                        "NodePattern",
                        node.identifier().map(str::to_owned),
                    );
                    record.graph = node.graph().map(str::to_owned);
                    record.all_labels = Some(node.all_labels());
                    record.has_identity = Some(node.identity().is_some());
                    (
                        record,
                        node.labels(),
                        node.properties(),
                        "NodeLabel",
                        "HAS_LABEL",
                    )
                }
                PatternElement::Link(link) => {
                    let mut record = DefinitionNode::new(
                        &element_id,
                        "LinkPattern",
                        link.identifier().map(str::to_owned),
                    );
                    record.direction = Some(
                        match link.direction() {
                            Direction::Outgoing => "outgoing",
                            Direction::Incoming => "incoming",
                        }
                        .into(),
                    );
                    record.min = Some(link.hops().min as u64);
                    record.max = Some(link.hops().max);
                    record.graph = link.graph().map(str::to_owned);
                    record.has_data = Some(link.get_data().is_some());
                    (
                        record,
                        link.types(),
                        link.properties(),
                        "LinkType",
                        "HAS_TYPE",
                    )
                }
            };
            record.position = Some(e as u64);
            nodes.push(record);
            links.push((id.clone(), "HAS_ELEMENT", element_id.clone()));
            if e > 0 {
                links.push((
                    format!("{id}:element:{}", e - 1),
                    "NEXT",
                    element_id.clone(),
                ));
            }
            for (index, label) in labels.iter().enumerate() {
                let label_id = format!("{element_id}:label:{index}");
                nodes.push(DefinitionNode::new(
                    &label_id,
                    label_kind,
                    Some(label.clone()),
                ));
                links.push((element_id.clone(), label_relation, label_id));
            }
            for (index, name) in properties.keys().enumerate() {
                let property_id = format!("{element_id}:property:{index}");
                nodes.push(DefinitionNode::new(
                    &property_id,
                    "PropertyConstraint",
                    Some(name.clone()),
                ));
                links.push((element_id.clone(), "HAS_PROPERTY", property_id));
            }
        }
    }
    let table = Table::new(COMPONENT)
        .text("id", nodes.iter().map(|n| n.id.clone()))
        .text("label", nodes.iter().map(|n| n.label.clone()))
        .opt_text("name", nodes.iter().map(|n| n.name.clone()).collect())
        .opt_u64("position", nodes.iter().map(|n| n.position).collect())
        .opt_text(
            "direction",
            nodes.iter().map(|n| n.direction.clone()).collect(),
        )
        .opt_u64("min", nodes.iter().map(|n| n.min).collect())
        .opt_i64("max", nodes.iter().map(|n| n.max).collect())
        .opt_bool("optional_match", nodes.iter().map(|n| n.optional).collect())
        .opt_bool("has_graph", nodes.iter().map(|n| n.has_graph).collect())
        .opt_text("graph", nodes.iter().map(|n| n.graph.clone()).collect())
        .opt_bool("all_labels", nodes.iter().map(|n| n.all_labels).collect())
        .opt_bool(
            "has_identity",
            nodes.iter().map(|n| n.has_identity).collect(),
        )
        .opt_bool("has_data", nodes.iter().map(|n| n.has_data).collect())
        .build()?;
    let edges = Table::new(COMPONENT)
        .text("id", (0..links.len()).map(|i| format!("link:{i}")))
        .text("source", links.iter().map(|l| l.0.clone()))
        .text("kind", links.iter().map(|l| l.1))
        .text("target", links.iter().map(|l| l.2.clone()))
        .build()?;
    Ok(GraphSources::new(
        NodeSource::from_lazy(table.lazy())?,
        LinkSource::from_lazy(edges.lazy())?,
    ))
}
