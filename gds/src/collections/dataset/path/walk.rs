//! A saved MATCH walk and its properties within one Mark.

use std::collections::BTreeMap;

use super::pattern::{PatternItem, PatternValue};
use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::base_frame::graph_source::{GraphSources, LinkSource, NodeSource};
use crate::collections::dataset::base_frame::kg::KnowledgeGraph;
use crate::collections::dataset::core::frame::{ConceptFrames, FrameError, FrameSchema};
use crate::collections::dataset::core::table::Table;

const COMPONENT: &str = "path";
pub(super) const PROPERTIES: &str = "properties";
pub(super) const STEPS: &str = "steps";

#[derive(Debug, Clone, PartialEq)]
pub struct PathWalk {
    id: String,
    mark: String,
    steps: Vec<PathStep>,
    total_weight: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathStep {
    pub node_id: String,
    pub incoming_link_id: Option<String>,
}

impl PathWalk {
    /// Capture one ordered MATCH result. The caller supplies the identity of
    /// the Mark whose sources produced the result.
    pub fn from_match(
        id: impl Into<String>,
        mark: impl Into<String>,
        value: &PatternValue,
        weight_property: Option<&str>,
    ) -> Result<Self, FrameError> {
        let mut steps = Vec::new();
        let mut incoming = None;
        let mut total_weight = weight_property.map(|_| 0.0);
        for item in &value.elements {
            match item {
                PatternItem::Node(node) if incoming.is_some() || steps.is_empty() => {
                    steps.push(PathStep {
                        node_id: node.id()?.to_owned(),
                        incoming_link_id: incoming.take(),
                    });
                }
                PatternItem::Link(link) if !steps.is_empty() && incoming.is_none() => {
                    if let Some((total, property)) = total_weight.as_mut().zip(weight_property) {
                        let value = link.record.property(property)?;
                        let weight = value
                            .dtype()
                            .is_primitive_numeric()
                            .then(|| value.extract::<f64>())
                            .flatten()
                            .filter(|weight| weight.is_finite())
                            .ok_or_else(|| {
                                refused(format!(
                                    "Link {} needs a finite numeric {property}",
                                    link.record.id()
                                ))
                            })?;
                        *total += weight;
                    }
                    incoming = Some(link.record.id().to_owned());
                }
                _ => return Err(refused("a walk alternates Nodes and Links")),
            }
        }
        if incoming.is_some() {
            return Err(refused("a walk must end with a Node"));
        }
        Self::new(id.into(), mark.into(), steps, total_weight)
    }

    fn new(
        id: String,
        mark: String,
        steps: Vec<PathStep>,
        total_weight: Option<f64>,
    ) -> Result<Self, FrameError> {
        if id.is_empty() || mark.is_empty() || steps.is_empty() {
            return Err(refused("a walk needs an ID, a Mark, and a starting Node"));
        }
        for (position, step) in steps.iter().enumerate() {
            if step.node_id.is_empty()
                || (position == 0) != step.incoming_link_id.is_none()
                || step.incoming_link_id.as_deref() == Some("")
            {
                return Err(refused("invalid walk step"));
            }
        }
        if total_weight.is_some_and(|weight| !weight.is_finite()) {
            return Err(refused("walk total weight must be finite"));
        }
        Ok(Self {
            id,
            mark,
            steps,
            total_weight,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn mark(&self) -> &str {
        &self.mark
    }
    pub fn steps(&self) -> &[PathStep] {
        &self.steps
    }
    pub fn length(&self) -> usize {
        self.steps.len() - 1
    }
    pub fn total_weight(&self) -> Option<f64> {
        self.total_weight
    }

    /// Check the saved references against their Mark. A MATCH can traverse a
    /// Link in either direction. The step order records the direction taken.
    pub fn validate_in(&self, mark: &str, graph: &KnowledgeGraph) -> Result<(), FrameError> {
        if self.mark != mark {
            return Err(refused(format!(
                "walk {} belongs to Mark {}",
                self.id, self.mark
            )));
        }
        for step in &self.steps {
            if graph
                .node(&step.node_id)
                .map_err(|error| refused(error.to_string()))?
                .is_none()
            {
                return Err(refused(format!("unknown Node {}", step.node_id)));
            }
        }
        for pair in self.steps.windows(2) {
            let id = pair[1].incoming_link_id.as_deref().expect("checked step");
            let link = graph
                .link(id)
                .map_err(|error| refused(error.to_string()))?
                .ok_or_else(|| refused(format!("unknown Link {id}")))?;
            let start = pair[0].node_id.as_str();
            let end = pair[1].node_id.as_str();
            if !matches!((link.source(), link.target()), (source, target)
                if (source == start && target == end) || (source == end && target == start))
            {
                return Err(refused(format!(
                    "Link {id} does not connect {start} and {end}"
                )));
            }
        }
        Ok(())
    }
}

fn refused(ground: impl Into<String>) -> FrameError {
    FrameError::refused(COMPONENT, ground)
}

pub(super) fn schemas() -> Vec<FrameSchema> {
    vec![
        FrameSchema::closed(
            PROPERTIES,
            [
                ("id", DataType::String),
                ("mark", DataType::String),
                ("length", DataType::UInt64),
                ("total_weight", DataType::Float64),
            ],
        ),
        FrameSchema::closed(
            STEPS,
            [
                ("path_id", DataType::String),
                ("position", DataType::UInt64),
                ("node_id", DataType::String),
                ("incoming_link_id", DataType::String),
            ],
        ),
    ]
}

pub(super) fn write(
    mut frames: ConceptFrames,
    walks: &BTreeMap<String, PathWalk>,
) -> Result<ConceptFrames, FrameError> {
    if walks.is_empty() {
        return Ok(frames);
    }
    let properties = Table::new(COMPONENT)
        .text("id", walks.keys().cloned())
        .text("mark", walks.values().map(|walk| walk.mark()))
        .u64(
            "length",
            walks.values().map(|walk| walk.length() as u64).collect(),
        )
        .opt_f64(
            "total_weight",
            walks.values().map(|walk| walk.total_weight()).collect(),
        )
        .build()?;
    let mut ids = Vec::new();
    let mut positions = Vec::new();
    let mut nodes = Vec::new();
    let mut links = Vec::new();
    for walk in walks.values() {
        for (position, step) in walk.steps().iter().enumerate() {
            ids.push(walk.id.clone());
            positions.push(position as u64);
            nodes.push(step.node_id.clone());
            links.push(step.incoming_link_id.clone());
        }
    }
    let steps = Table::new(COMPONENT)
        .text("path_id", ids)
        .u64("position", positions)
        .text("node_id", nodes)
        .opt_text("incoming_link_id", links)
        .build()?;
    frames = frames.with(PROPERTIES, properties).with(STEPS, steps);
    Ok(frames)
}

pub(super) fn read(frames: &ConceptFrames) -> Result<BTreeMap<String, PathWalk>, FrameError> {
    if frames.get(PROPERTIES).is_none() && frames.get(STEPS).is_none() {
        return Ok(BTreeMap::new());
    }
    let properties = frames.rows(COMPONENT, PROPERTIES)?;
    let rows = frames.rows(COMPONENT, STEPS)?;
    let mut steps = BTreeMap::<String, Vec<PathStep>>::new();
    for (((id, position), node_id), incoming_link_id) in rows
        .text("path_id")?
        .into_iter()
        .zip(rows.u64("position")?)
        .zip(rows.text("node_id")?)
        .zip(rows.opt_text("incoming_link_id")?)
    {
        let steps = steps.entry(id).or_default();
        if position != steps.len() as u64 {
            return Err(refused("walk steps must be in order"));
        }
        steps.push(PathStep {
            node_id,
            incoming_link_id,
        });
    }
    let mut walks = BTreeMap::new();
    for (((id, mark), length), weight) in properties
        .text("id")?
        .into_iter()
        .zip(properties.text("mark")?)
        .zip(properties.u64("length")?)
        .zip(properties.opt_f64("total_weight")?)
    {
        let walk_steps = steps
            .remove(&id)
            .ok_or_else(|| refused(format!("walk {id} has no steps or appears twice")))?;
        let walk = PathWalk::new(id.clone(), mark, walk_steps, weight)?;
        if length != walk.length() as u64 {
            return Err(refused(format!(
                "walk {id} length disagrees with its steps"
            )));
        }
        walks.insert(id, walk);
    }
    if !steps.is_empty() || walks.is_empty() {
        return Err(refused(
            "walk tables must contain matched properties and steps",
        ));
    }
    Ok(walks)
}

pub(super) fn graph_sources(frames: &ConceptFrames) -> Result<GraphSources, FrameError> {
    let walks = read(frames)?;
    let nodes = Table::new(COMPONENT)
        .text("id", walks.keys().cloned())
        .text("label", walks.values().map(|_| "Path"))
        .text("mark", walks.values().map(|walk| walk.mark()))
        .u64(
            "length",
            walks.values().map(|walk| walk.length() as u64).collect(),
        )
        .opt_f64(
            "total_weight",
            walks.values().map(|walk| walk.total_weight()).collect(),
        )
        .build()?;
    let links = Table::new(COMPONENT)
        .text("id", Vec::<String>::new())
        .text("source", Vec::<String>::new())
        .text("target", Vec::<String>::new())
        .build()?;
    Ok(GraphSources::new(
        NodeSource::from_lazy(nodes.lazy())?,
        LinkSource::from_lazy(links.lazy())?,
    ))
}
