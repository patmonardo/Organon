//! Feature's Component driver for MetaFrame. Named BaseFrames carry its saved
//! objects. FrameFolder persists their Node appearances. GQL reads the
//! Component's declared views over validated state.
//!
//! [`FeatureFrames::from_materialization`] pairs each prepared Feature with
//! the stage's admission or refusal. The [`ConceptDriver`] writes that record
//! as the four tables below and checks it when reading it back. The saved
//! record carries marks and grounds. Executable Feature expressions live
//! with the runtime Feature.
//!
//! | frame | what it is |
//! |---|---|
//! | `features` | one row per Feature: `position`, `feature_id`, `name`, `modality`, `requirement`, `subject`, `status`, `ground` |
//! | `dependencies` | the dependency DAG as `(node, above)` rows: a Feature and a Feature it reads a column from (`above` null if it reads none) |
//! | `featstruct_nodes`, `featstruct_edges` | the marks as FeatStructs (a node and an edge table), each keyed by the `featstruct_id` of its Feature ID |
//!
//! Feature IDs join Model links to the owning Feature and its FeatStruct.
//! Output names connect the Feature to its dependencies. The driver checks
//! column schemas, order, IDs, names, decisions, FeatStructs and the DAG.
//!
//! For inspection, GQL's `dependencies` view follows links between Features.
//! The `marks` view follows links inside each saved mark. Those links encode
//! attributes and list positions, while reentrance IDs identify shared values.


use std::collections::HashMap;

use std::collections::BTreeSet;

use crate::collections::dataset::core::idea::{Moment, Triad};
use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::core::graph::Graph;
use crate::collections::dataset::base_frame::BaseFrame;
use crate::collections::dataset::core::frame::{ConceptDriver, ConceptFrames, FrameError, FrameSchema};
use crate::collections::dataset::core::table::{Rows, Table};
use crate::collections::dataset::feature::featstruct::{
    FeatDict, FeatList, FeatReentranceId, FeatStruct, FeatValue,
};

use super::component::dependency_sources;
use crate::collections::dataset::plan::RefusalReason;

const FEATURES: &str = "features";
const DEPENDENCIES: &str = "dependencies";
const FEATSTRUCT_NODES: &str = "featstruct_nodes";
const FEATSTRUCT_EDGES: &str = "featstruct_edges";

// ---------------------------------------------------------------------------
// The Feature Concept driver
// ---------------------------------------------------------------------------

/// One Feature of a stage, as stored: what it is called, the modality its mark was stamped with, whether the Model required the mark, and how
/// the Feature fared: `admitted`, or the reason it was refused with its ground.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureEntry {
    pub feature_id: String,
    pub name: String,
    pub modality: String,
    pub requirement: String,
    /// What the mark is said of: `model` (an assertion about the Model) or `row` (a test applied to each row).
    pub subject: String,
    pub status: String,
    /// The ground of a refusal; null exactly when the Feature was admitted.
    pub ground: Option<String>,
    pub featstruct: Option<FeatStruct>,
}

/// What the `mf` Frame's Feature Concept holds at a stage: its Features in the order they were written, and the dependencies among them.
///
#[derive(Debug, Clone)]
pub struct FeatureFrames {
    pub features: Vec<FeatureEntry>,
    pub dependencies: Graph<String>,
}

const MODALITIES: [&str; 5] = ["Necessary", "Contingent", "Possible", "Impossible", "Unknown"];
const REQUIREMENTS: [&str; 2] = ["required", "optional"];
const SUBJECTS: [&str; 2] = ["model", "row"];
const ADMITTED: &str = "admitted";

impl FeatureFrames {
    /// Combine declarations by Feature ID. Sharing a Feature requires the
    /// same definition, admission and dependencies in every source.
    pub fn merge(parts: impl IntoIterator<Item = Self>) -> Result<Self, FrameError> {
        let mut features = Vec::new();
        let mut ids = HashMap::new();
        let mut dependencies = Graph::new();
        for part in parts {
            for entry in part.features {
                let name = &entry.name;
                let parents = part.dependencies.above(name);
                if let Some(&index) = ids.get(&entry.feature_id) {
                    if features[index] != entry || !dependencies.above(name).eq(parents) {
                        return Err(FrameError::refused(Self::COMPONENT,
                            format!("conflicting Feature `{}`", entry.feature_id)));
                    }
                    continue;
                }
                dependencies.add_node(name.clone());
                for parent in parents {
                    dependencies.add_edge(name.clone(), parent.clone())
                        .map_err(|e| FrameError::refused(Self::COMPONENT, e.to_string()))?;
                }
                ids.insert(entry.feature_id.clone(), features.len());
                features.push(entry);
            }
        }
        let merged = Self { features, dependencies };
        merged.frames()?;
        Ok(merged)
    }

    /// Capture the Feature objects and their admission/dependency state from a
    /// realized stage. The Component adapter owns this mapping, independently
    /// of where or whether the resulting Object Frames are saved.
    pub fn from_materialization(
        materialization: &crate::collections::dataset::meta_frame::MetaFrameMaterialization,
    ) -> Self {
        use super::{FeatStructRequirement, Subject};
        // Prepared modality belongs to the proposal. Admission records what
        // happened when this stage tried to run it on its actual input.
        let admission = materialization.admission();
        let features = materialization.meta_frame().essence().features.iter().enumerate()
            .map(|(index, marked)| {
                let name = marked.feature.name().map(str::to_string)
                    .unwrap_or_else(|| format!("feature-{index}"));
                let refusal = admission.refused().iter().find(|refusal| refusal.feature == name);
                FeatureEntry {
                    feature_id: marked.feature.binding_id().unwrap_or(&name).to_owned(),
                    modality: format!("{:?}", marked.modality),
                    requirement: match marked.requirement {
                        FeatStructRequirement::Required => "required",
                        FeatStructRequirement::Optional => "optional",
                    }.to_string(),
                    subject: match marked.subject { Subject::Model => "model", Subject::Row => "row" }.to_string(),
                    status: refusal.map(|refusal| refusal.reason.as_str().to_string())
                        .unwrap_or_else(|| "admitted".to_string()),
                    ground: refusal.map(|refusal| refusal.ground.clone()),
                    featstruct: marked.featstruct.clone(), name,
                }
            }).collect();
        Self { features, dependencies: materialization.meta_frame().dependencies().dag().clone() }
    }

    /// The refusals as `(feature, reason, ground)`: what did not appear, and why.
    pub fn refusals(&self) -> Vec<(&str, &str, &str)> {
        self.features
            .iter()
            .filter(|entry| entry.status != ADMITTED)
            .map(|entry| {
                (
                    entry.name.as_str(),
                    entry.status.as_str(),
                    entry.ground.as_deref().unwrap_or(""),
                )
            })
            .collect()
    }
}

impl ConceptDriver for FeatureFrames {
    const COMPONENT: &'static str = "feature";
    const MOMENTS: Option<Triad<Moment>> = Some(Triad {
        a: Moment::new("What determination does this Feature propose?", &[FEATURES]),
        u: Moment::new(
            "What does it claim, of what subject, and with what standing?",
            &[FEATURES, FEATSTRUCT_NODES, FEATSTRUCT_EDGES],
        ),
        m: Moment::new(
            "Which further Features depend on this determination?",
            &[FEATURES, DEPENDENCIES],
        ),
    });

    fn schemas() -> Vec<FrameSchema> {
        let text = || DataType::String;
        let mut schemas = vec![
            FrameSchema::closed(
                FEATURES,
                [
                    ("position", DataType::UInt64),
                    ("feature_id", text()),
                    ("name", text()),
                    ("modality", text()),
                    ("requirement", text()),
                    ("subject", text()),
                    ("status", text()),
                    ("ground", text()),
                ],
            ),
            FrameSchema::closed(DEPENDENCIES, [("node", text()), ("above", text())]),
        ];
        schemas.extend(FeatStructFrames::schemas(FEATSTRUCT_NODES, FEATSTRUCT_EDGES));
        schemas
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        let c = Self::COMPONENT;
        let rows = &self.features;
        let marks: Vec<(&str, &FeatStruct)> = rows
            .iter()
            .filter_map(|r| r.featstruct.as_ref().map(|m| (r.feature_id.as_str(), m)))
            .collect();
        let (nodes, edges) = FeatStructFrames::from_structs(marks).to_bases()?;
        let (dependencies, providers) = self.dependencies.edge_columns();
        Ok(ConceptFrames::new()
            .with_base(
                FEATURES,
                Table::new(c)
                    .positions("position", rows.len())
                    .text("feature_id", rows.iter().map(|r| r.feature_id.as_str()))
                    .text("name", rows.iter().map(|r| r.name.clone()))
                    .text("modality", rows.iter().map(|r| r.modality.clone()))
                    .text("requirement", rows.iter().map(|r| r.requirement.clone()))
                    .text("subject", rows.iter().map(|r| r.subject.clone()))
                    .text("status", rows.iter().map(|r| r.status.clone()))
                    .opt_text("ground", rows.iter().map(|r| r.ground.clone()).collect())
                    .build_base()?,
            )
            .with_base(
                DEPENDENCIES,
                Table::new(c)
                    .text("node", dependencies)
                    .opt_text("above", providers)
                    .build_base()?,
            )
            .with_base(FEATSTRUCT_NODES, nodes)
            .with_base(FEATSTRUCT_EDGES, edges))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let c = Self::COMPONENT;
        let refused = |ground: String| FrameError::refused(c, ground);
        let table = frames.rows(c, FEATURES)?;
        table.in_order("position")?;
        let names = table.distinct("name")?;
        let ids = table.distinct("feature_id")?;
        if ids.iter().any(String::is_empty) {
            return Err(refused("empty Feature ID".into()));
        }
        let (modalities, requirements) = (table.text("modality")?, table.text("requirement")?);
        let subjects = table.text("subject")?;
        let (statuses, grounds) = (table.text("status")?, table.opt_text("ground")?);
        let marks = FeatStructFrames::read_named(frames, c, FEATSTRUCT_NODES, FEATSTRUCT_EDGES)?;

        // Each decision row names its optional mark. The two mark tables
        // can be empty even when the stage has Features.
        let mut features = Vec::with_capacity(names.len());
        for (row, name) in names.iter().enumerate() {
            let one_of = |value: &str, what: &str, allowed: &[&str]| -> Result<String, FrameError> {
                if allowed.contains(&value) {
                    Ok(value.to_string())
                } else {
                    Err(refused(format!("`{name}`: `{value}` is not a {what}")))
                }
            };
            let modality = one_of(&modalities[row], "modality", &MODALITIES)?;
            let requirement = one_of(&requirements[row], "requirement", &REQUIREMENTS)?;
            let subject = one_of(&subjects[row], "subject", &SUBJECTS)?;
            let status = &statuses[row];
            if status != ADMITTED && RefusalReason::from_label(status).is_none() {
                return Err(refused(format!("`{name}`: `{status}` is neither `admitted` nor a reason for a refusal")));
            }
            match (status.as_str(), &grounds[row]) {
                (ADMITTED, Some(_)) => return Err(refused(format!("`{name}` was admitted but carries a ground"))),
                (ADMITTED, None) => {}
                (_, None) => return Err(refused(format!("`{name}` was refused (`{status}`) with no ground"))),
                (_, Some(_)) => {}
            }
            let mark = marks
                .get(&ids[row])
                .map_err(|ground| refused(format!("the mark of `{name}`: {ground}")))?;
            features.push(FeatureEntry {
                feature_id: ids[row].clone(),
                name: name.clone(),
                modality,
                requirement,
                subject,
                status: status.clone(),
                ground: grounds[row].clone(),
                featstruct: mark,
            });
        }
        let owners: BTreeSet<_> = ids.into_iter().collect();
        if let Some(stray) = marks.featstruct_ids().into_iter().find(|id| !owners.contains(id)) {
            return Err(refused(format!("there is a mark for `{stray}`, which is not a Feature")));
        }
        let known: BTreeSet<&str> = names.iter().map(String::as_str).collect();
        let rows = frames.rows(c, DEPENDENCIES)?;
        let dependencies =
            Graph::from_edge_rows(rows.text("node")?.into_iter().zip(rows.opt_text("above")?))
                .map_err(|e| refused(e.to_string()))?;
        if let Some(stray) = dependencies.nodes().find(|node| !known.contains(node.as_str())) {
            return Err(refused(format!("a dependency names `{stray}`, which is not a Feature")));
        }
        Ok(Self {
            features,
            dependencies,
        })
    }

    fn graph_sources(
        frames: &ConceptFrames,
        view: &str,
    ) -> Result<crate::collections::dataset::base_frame::graph_source::GraphSources, FrameError> {
        if view == "marks" {
            return FeatStructFrames::graph_sources(frames, Self::COMPONENT, FEATSTRUCT_NODES, FEATSTRUCT_EDGES);
        }
        if view != "dependencies" {
            return Err(FrameError::refused(Self::COMPONENT, format!("unknown graph view `{view}`")));
        }
        Self::check(frames)?;
        let frame = |name: &str| frames.base(name).ok_or_else(|| FrameError::MissingFrame {
            concept: Self::COMPONENT.into(), frame: name.into(),
        });
        dependency_sources(frame(FEATURES)?, frame(DEPENDENCIES)?)
    }
}

// Feature owns the FeatStruct encoding, including the history of carried FeatStructs.
// Node IDs are local to one featstruct_id. Containment is stored as a tree of
// occurrences, with reentrance IDs preserved on definition and reference nodes.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatStructNodeRow {
    pub featstruct_id: String,
    pub node_id: u64,
    pub kind: String,
    pub text_value: Option<String>,
    pub number_value: Option<i64>,
    pub bool_value: Option<bool>,
    pub range_start: Option<usize>,
    pub range_end: Option<usize>,
    pub variable: Option<String>,
    pub reentrance_id: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FeatStructNodeFrame {
    rows: Vec<FeatStructNodeRow>,
}

impl FeatStructNodeFrame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_rows(rows: Vec<FeatStructNodeRow>) -> Self {
        Self { rows }
    }

    pub fn push(&mut self, row: FeatStructNodeRow) {
        self.rows.push(row);
    }

    pub fn rows(&self) -> &[FeatStructNodeRow] {
        &self.rows
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatStructEdgeRow {
    pub featstruct_id: String,
    pub parent_node_id: u64,
    pub edge_kind: String,
    pub edge_label: Option<String>,
    pub edge_index: Option<usize>,
    pub child_node_id: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FeatStructEdgeFrame {
    rows: Vec<FeatStructEdgeRow>,
}

impl FeatStructEdgeFrame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_rows(rows: Vec<FeatStructEdgeRow>) -> Self {
        Self { rows }
    }

    pub fn push(&mut self, row: FeatStructEdgeRow) {
        self.rows.push(row);
    }

    pub fn rows(&self) -> &[FeatStructEdgeRow] {
        &self.rows
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatStructDecomposition {
    pub root_node_id: u64,
    pub nodes: FeatStructNodeFrame,
    pub edges: FeatStructEdgeFrame,
}

impl FeatStructDecomposition {
    pub fn from_featstruct(featstruct_id: impl Into<String>, value: &FeatStruct) -> Self {
        let featstruct_id = featstruct_id.into();
        let mut builder = FeatStructBuilder {
            featstruct_id,
            next_node_id: 1,
            nodes: Vec::new(),
            edges: Vec::new(),
        };
        let root_node_id = builder.push_struct(value);
        Self {
            root_node_id,
            nodes: FeatStructNodeFrame::from_rows(builder.nodes),
            edges: FeatStructEdgeFrame::from_rows(builder.edges),
        }
    }
}

struct FeatStructBuilder {
    featstruct_id: String,
    next_node_id: u64,
    nodes: Vec<FeatStructNodeRow>,
    edges: Vec<FeatStructEdgeRow>,
}

impl FeatStructBuilder {
    fn next_id(&mut self) -> u64 {
        let id = self.next_node_id;
        self.next_node_id += 1;
        id
    }

    fn push_struct(&mut self, value: &FeatStruct) -> u64 {
        match value {
            FeatStruct::Dict(dict) => {
                let parent_id = self.push_auto_node(FeatStructNodeRow {
                    featstruct_id: self.featstruct_id.clone(),
                    node_id: 0,
                    kind: "dict".to_string(),
                    text_value: None,
                    number_value: None,
                    bool_value: None,
                    range_start: None,
                    range_end: None,
                    variable: None,
                    reentrance_id: None,
                });
                for (key, child_value) in dict {
                    let child_id = self.push_value(child_value);
                    self.edges.push(FeatStructEdgeRow {
                        featstruct_id: self.featstruct_id.clone(),
                        parent_node_id: parent_id,
                        edge_kind: "key".to_string(),
                        edge_label: Some(key.clone()),
                        edge_index: None,
                        child_node_id: child_id,
                    });
                }
                parent_id
            }
            FeatStruct::List(values) => {
                let parent_id = self.push_auto_node(FeatStructNodeRow {
                    featstruct_id: self.featstruct_id.clone(),
                    node_id: 0,
                    kind: "list".to_string(),
                    text_value: None,
                    number_value: None,
                    bool_value: None,
                    range_start: None,
                    range_end: None,
                    variable: None,
                    reentrance_id: None,
                });
                for (index, child_value) in values.iter().enumerate() {
                    let child_id = self.push_value(child_value);
                    self.edges.push(FeatStructEdgeRow {
                        featstruct_id: self.featstruct_id.clone(),
                        parent_node_id: parent_id,
                        edge_kind: "index".to_string(),
                        edge_label: None,
                        edge_index: Some(index),
                        child_node_id: child_id,
                    });
                }
                parent_id
            }
        }
    }

    fn push_value(&mut self, value: &FeatValue) -> u64 {
        match value {
            FeatValue::Text(v) => self.push_auto_node(FeatStructNodeRow {
                featstruct_id: self.featstruct_id.clone(),
                node_id: 0,
                kind: "text".to_string(),
                text_value: Some(v.clone()),
                number_value: None,
                bool_value: None,
                range_start: None,
                range_end: None,
                variable: None,
                reentrance_id: None,
            }),
            FeatValue::Number(v) => self.push_auto_node(FeatStructNodeRow {
                featstruct_id: self.featstruct_id.clone(),
                node_id: 0,
                kind: "number".to_string(),
                text_value: None,
                number_value: Some(*v),
                bool_value: None,
                range_start: None,
                range_end: None,
                variable: None,
                reentrance_id: None,
            }),
            FeatValue::Bool(v) => self.push_auto_node(FeatStructNodeRow {
                featstruct_id: self.featstruct_id.clone(),
                node_id: 0,
                kind: "bool".to_string(),
                text_value: None,
                number_value: None,
                bool_value: Some(*v),
                range_start: None,
                range_end: None,
                variable: None,
                reentrance_id: None,
            }),
            FeatValue::Null => self.push_auto_node(FeatStructNodeRow {
                featstruct_id: self.featstruct_id.clone(),
                node_id: 0,
                kind: "null".to_string(),
                text_value: None,
                number_value: None,
                bool_value: None,
                range_start: None,
                range_end: None,
                variable: None,
                reentrance_id: None,
            }),
            FeatValue::Empty => self.push_auto_node(FeatStructNodeRow {
                featstruct_id: self.featstruct_id.clone(),
                node_id: 0,
                kind: "empty".to_string(),
                text_value: None,
                number_value: None,
                bool_value: None,
                range_start: None,
                range_end: None,
                variable: None,
                reentrance_id: None,
            }),
            FeatValue::Variable(name) => self.push_auto_node(FeatStructNodeRow {
                featstruct_id: self.featstruct_id.clone(),
                node_id: 0,
                kind: "variable".to_string(),
                text_value: None,
                number_value: None,
                bool_value: None,
                range_start: None,
                range_end: None,
                variable: Some(name.clone()),
                reentrance_id: None,
            }),
            FeatValue::BytesRange { start, end } => self.push_auto_node(FeatStructNodeRow {
                featstruct_id: self.featstruct_id.clone(),
                node_id: 0,
                kind: "bytes-range".to_string(),
                text_value: None,
                number_value: None,
                bool_value: None,
                range_start: Some(*start),
                range_end: Some(*end),
                variable: None,
                reentrance_id: None,
            }),
            FeatValue::Reentrant(id) => self.push_auto_node(FeatStructNodeRow {
                featstruct_id: self.featstruct_id.clone(),
                node_id: 0,
                kind: "reentrant".to_string(),
                text_value: None,
                number_value: None,
                bool_value: None,
                range_start: None,
                range_end: None,
                variable: None,
                reentrance_id: Some(id.0),
            }),
            FeatValue::ReentranceDef { id, value } => {
                let parent_id = self.push_auto_node(FeatStructNodeRow {
                    featstruct_id: self.featstruct_id.clone(),
                    node_id: 0,
                    kind: "reentrance-def".to_string(),
                    text_value: None,
                    number_value: None,
                    bool_value: None,
                    range_start: None,
                    range_end: None,
                    variable: None,
                    reentrance_id: Some(id.0),
                });
                let child_id = self.push_value(value);
                self.edges.push(FeatStructEdgeRow {
                    featstruct_id: self.featstruct_id.clone(),
                    parent_node_id: parent_id,
                    edge_kind: "value".to_string(),
                    edge_label: None,
                    edge_index: None,
                    child_node_id: child_id,
                });
                parent_id
            }
            FeatValue::Struct(inner) => self.push_struct(inner),
            FeatValue::List(values) => {
                let parent_id = self.push_auto_node(FeatStructNodeRow {
                    featstruct_id: self.featstruct_id.clone(),
                    node_id: 0,
                    kind: "value-list".to_string(),
                    text_value: None,
                    number_value: None,
                    bool_value: None,
                    range_start: None,
                    range_end: None,
                    variable: None,
                    reentrance_id: None,
                });
                for (index, child_value) in values.iter().enumerate() {
                    let child_id = self.push_value(child_value);
                    self.edges.push(FeatStructEdgeRow {
                        featstruct_id: self.featstruct_id.clone(),
                        parent_node_id: parent_id,
                        edge_kind: "index".to_string(),
                        edge_label: None,
                        edge_index: Some(index),
                        child_node_id: child_id,
                    });
                }
                parent_id
            }
        }
    }

    fn push_auto_node(&mut self, mut row: FeatStructNodeRow) -> u64 {
        row.node_id = self.next_id();
        self.push_node(row)
    }

    fn push_node(&mut self, row: FeatStructNodeRow) -> u64 {
        let node_id = row.node_id;
        self.nodes.push(row);
        node_id
    }
}

// ---------------------------------------------------------------------------
// Rebuild one FeatStruct from its saved occurrences
// ---------------------------------------------------------------------------

impl FeatStructDecomposition {
    /// The FeatStruct these rows describe: the inverse of [`FeatStructDecomposition::from_featstruct`]. The rows are
    /// *checked*, not trusted: a refused decomposition says why (a node with two parents, an unreachable node, an index
    /// gap, a leaf missing its value, an edge of the wrong kind for its parent).
    pub fn to_featstruct(&self) -> Result<FeatStruct, String> {
        let mut nodes: HashMap<u64, &FeatStructNodeRow> = HashMap::new();
        for node in self.nodes.rows() {
            if nodes.insert(node.node_id, node).is_some() {
                return Err(format!("node {} is given twice", node.node_id));
            }
        }
        let mut children: HashMap<u64, Vec<&FeatStructEdgeRow>> = HashMap::new();
        let mut parents: HashMap<u64, u64> = HashMap::new();
        for edge in self.edges.rows() {
            for end in [edge.parent_node_id, edge.child_node_id] {
                if !nodes.contains_key(&end) {
                    return Err(format!("an edge names node {end}, which is not a node"));
                }
            }
            if parents.insert(edge.child_node_id, edge.parent_node_id).is_some() {
                return Err(format!("node {} has two parents", edge.child_node_id));
            }
            children.entry(edge.parent_node_id).or_default().push(edge);
        }
        if !nodes.contains_key(&self.root_node_id) {
            return Err(format!("the root node {} is not a node", self.root_node_id));
        }
        if parents.contains_key(&self.root_node_id) {
            return Err("the root node has a parent".to_string());
        }
        let mut reader = Reader {
            nodes,
            children,
            visited: 0,
        };
        let root = reader.featstruct(self.root_node_id)?;
        if reader.visited != self.nodes.len() {
            return Err(format!(
                "{} of {} nodes are not reachable from the root",
                self.nodes.len() - reader.visited,
                self.nodes.len()
            ));
        }
        Ok(root)
    }
}

struct Reader<'a> {
    nodes: HashMap<u64, &'a FeatStructNodeRow>,
    children: HashMap<u64, Vec<&'a FeatStructEdgeRow>>,
    visited: usize,
}

impl<'a> Reader<'a> {
    fn node(&mut self, id: u64) -> &FeatStructNodeRow {
        self.visited += 1;
        self.nodes[&id]
    }

    fn edges(&self, id: u64, kind: &str) -> Result<Vec<&'a FeatStructEdgeRow>, String> {
        let edges = self.children.get(&id).cloned().unwrap_or_default();
        if let Some(wrong) = edges.iter().find(|edge| edge.edge_kind != kind) {
            return Err(format!(
                "node {id}: an edge of kind `{}` where `{kind}` was expected",
                wrong.edge_kind
            ));
        }
        Ok(edges)
    }

    fn indexed(&mut self, id: u64) -> Result<FeatList, String> {
        let mut edges = self.edges(id, "index")?;
        edges.sort_by_key(|edge| edge.edge_index);
        let mut values = Vec::with_capacity(edges.len());
        for (expected, edge) in edges.iter().enumerate() {
            if edge.edge_index != Some(expected) {
                return Err(format!("node {id}: the indexes are not 0..{}", edges.len()));
            }
            values.push(self.value(edge.child_node_id)?);
        }
        Ok(values)
    }

    /// A FeatStruct (a dict or a list node), counting the visit.
    fn featstruct(&mut self, id: u64) -> Result<FeatStruct, String> {
        let kind = self.node(id).kind.clone();
        self.featstruct_of(id, &kind)
    }

    /// The FeatStruct at `id`, whose node has been visited already.
    fn featstruct_of(&mut self, id: u64, kind: &str) -> Result<FeatStruct, String> {
        match kind {
            "dict" => {
                let mut dict = FeatDict::new();
                for edge in self.edges(id, "key")? {
                    let label = edge
                        .edge_label
                        .clone()
                        .ok_or_else(|| format!("node {id}: a key edge has no label"))?;
                    let value = self.value(edge.child_node_id)?;
                    if dict.insert(label.clone(), value).is_some() {
                        return Err(format!("node {id}: the key `{label}` is given twice"));
                    }
                }
                Ok(FeatStruct::Dict(dict))
            }
            "list" => Ok(FeatStruct::List(self.indexed(id)?)),
            other => Err(format!("node {id}: `{other}` is not a FeatStruct")),
        }
    }

    fn value(&mut self, id: u64) -> Result<FeatValue, String> {
        let row = self.node(id).clone();
        let leaf = |this: &Self| -> Result<(), String> {
            if this.children.contains_key(&id) {
                Err(format!("node {id}: a `{}` leaf has children", row.kind))
            } else {
                Ok(())
            }
        };
        let missing = |what: &str| format!("node {id}: a `{}` node has no {what}", row.kind);
        match row.kind.as_str() {
            "text" => {
                leaf(self)?;
                Ok(FeatValue::Text(row.text_value.clone().ok_or_else(|| missing("text_value"))?))
            }
            "number" => {
                leaf(self)?;
                Ok(FeatValue::Number(row.number_value.ok_or_else(|| missing("number_value"))?))
            }
            "bool" => {
                leaf(self)?;
                Ok(FeatValue::Bool(row.bool_value.ok_or_else(|| missing("bool_value"))?))
            }
            "null" => leaf(self).map(|_| FeatValue::Null),
            "empty" => leaf(self).map(|_| FeatValue::Empty),
            "variable" => {
                leaf(self)?;
                Ok(FeatValue::Variable(row.variable.clone().ok_or_else(|| missing("variable"))?))
            }
            "bytes-range" => {
                leaf(self)?;
                match (row.range_start, row.range_end) {
                    (Some(start), Some(end)) => Ok(FeatValue::BytesRange { start, end }),
                    _ => Err(missing("range")),
                }
            }
            "reentrant" => {
                leaf(self)?;
                Ok(FeatValue::Reentrant(FeatReentranceId(
                    row.reentrance_id.ok_or_else(|| missing("reentrance_id"))?,
                )))
            }
            "reentrance-def" => {
                let reentrance = row.reentrance_id.ok_or_else(|| missing("reentrance_id"))?;
                let edges = self.edges(id, "value")?;
                match edges.as_slice() {
                    [only] => Ok(FeatValue::ReentranceDef {
                        id: FeatReentranceId(reentrance),
                        value: Box::new(self.value(only.child_node_id)?),
                    }),
                    other => Err(format!("node {id}: a reentrance-def has {} values, not one", other.len())),
                }
            }
            "dict" | "list" => Ok(FeatValue::Struct(self.featstruct_of(id, &row.kind)?)),
            "value-list" => Ok(FeatValue::List(self.indexed(id)?)),
            other => Err(format!("node {id}: `{other}` is not a kind of node")),
        }
    }
}

/// The decompositions of several FeatStructs, as two DataFrames: `nodes` and `edges`, each row keyed by the `featstruct_id` of the
/// FeatStruct it belongs to. A tree (reentrance stays as `reentrance-def` and `reentrant` nodes, joined on `reentrance_id`), so the
/// round trip is exact by construction and a Polars join recovers the sharing.
/// Packs several FeatStructs into a pair of node and edge tables.
/// Feature keys its FeatStruct by Feature ID. History keys carried values by their role.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FeatStructFrames {
    nodes: FeatStructNodeFrame,
    edges: FeatStructEdgeFrame,
}

impl FeatStructFrames {
    /// Project the stored structural edges. Reentrance IDs remain properties
    /// on their saved occurrences, scoped by the FeatStruct ID.
    pub(crate) fn graph_sources(
        frames: &ConceptFrames,
        concept: &str,
        node_table: &str,
        edge_table: &str,
    ) -> Result<crate::collections::dataset::base_frame::graph_source::GraphSources, FrameError> {
        use crate::collections::dataframe::{col, concat_str, lit};
        use crate::collections::dataset::base_frame::graph_source::{
            GraphSources, LinkSource, NodeSource,
        };
        let table = |name: &str| {
            frames.base(name).ok_or_else(|| FrameError::MissingFrame {
                concept: concept.into(),
                frame: name.into(),
            })
        };
        let id = |node: &str| {
            concat_str(
                &[
                    col("featstruct_id").str().len_bytes().cast(DataType::String),
                    lit(":"),
                    col("featstruct_id"),
                    lit(":"),
                    col(node).cast(DataType::String),
                ],
                "",
                false,
            )
        };
        let nodes = table(node_table)?.scan_appearance().with_columns_exprs(vec![
            id("node_id").alias("id"),
            lit("FeatStructNode").alias("label"),
        ]);
        let links = table(edge_table)?.scan_appearance().with_columns_exprs(vec![
            id("child_node_id").alias("id"),
            id("parent_node_id").alias("source"),
            id("child_node_id").alias("target"),
            col("edge_kind").alias("kind"),
        ]);
        Ok(GraphSources::new(
            NodeSource::from_lazy(nodes)?,
            LinkSource::from_lazy(links)?,
        ))
    }

    /// The frames of these FeatStructs, each under its own `featstruct_id`.
    pub fn from_structs<'a>(structs: impl IntoIterator<Item = (&'a str, &'a FeatStruct)>) -> Self {
        let mut out = Self::default();
        for (id, value) in structs {
            let decomposition = FeatStructDecomposition::from_featstruct(id, value);
            for row in decomposition.nodes.rows() {
                out.nodes.push(row.clone());
            }
            for row in decomposition.edges.rows() {
                out.edges.push(row.clone());
            }
        }
        out
    }

    /// The `featstruct_id`s present, in the order their first node appears.
    pub fn featstruct_ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = Vec::new();
        for row in self.nodes.rows() {
            if !ids.contains(&row.featstruct_id) {
                ids.push(row.featstruct_id.clone());
            }
        }
        ids
    }

    /// The FeatStruct stored under `featstruct_id`, if there is one. Refused if its rows are not a well-formed tree.
    pub fn get(&self, featstruct_id: &str) -> Result<Option<FeatStruct>, String> {
        let nodes: Vec<FeatStructNodeRow> = self
            .nodes
            .rows()
            .iter()
            .filter(|row| row.featstruct_id == featstruct_id)
            .cloned()
            .collect();
        if nodes.is_empty() {
            return Ok(None);
        }
        let edges: Vec<FeatStructEdgeRow> = self
            .edges
            .rows()
            .iter()
            .filter(|row| row.featstruct_id == featstruct_id)
            .cloned()
            .collect();
        // The root is the node nothing points at; `from_featstruct` numbers it first.
        let root_node_id = nodes
            .iter()
            .map(|row| row.node_id)
            .find(|id| !edges.iter().any(|edge| edge.child_node_id == *id))
            .ok_or_else(|| "every node has a parent: there is no root".to_string())?;
        FeatStructDecomposition {
            root_node_id,
            nodes: FeatStructNodeFrame::from_rows(nodes),
            edges: FeatStructEdgeFrame::from_rows(edges),
        }
        .to_featstruct()
        .map(Some)
    }

    /// The schemas of the two frames, named `nodes_name` and `edges_name`.
    pub fn schemas(nodes_name: &str, edges_name: &str) -> Vec<FrameSchema> {
        let text = || DataType::String;
        vec![
            FrameSchema::closed(
                nodes_name,
                [
                    ("featstruct_id", text()),
                    ("node_id", DataType::UInt64),
                    ("kind", text()),
                    ("text_value", text()),
                    ("number_value", DataType::Int64),
                    ("bool_value", DataType::Boolean),
                    ("range_start", DataType::UInt64),
                    ("range_end", DataType::UInt64),
                    ("variable", text()),
                    ("reentrance_id", DataType::UInt64),
                ],
            ),
            FrameSchema::closed(
                edges_name,
                [
                    ("featstruct_id", text()),
                    ("parent_node_id", DataType::UInt64),
                    ("edge_kind", text()),
                    ("edge_label", text()),
                    ("edge_index", DataType::UInt64),
                    ("child_node_id", DataType::UInt64),
                ],
            ),
        ]
    }

    /// The two FeatStruct tables as BaseFrames.
    pub fn to_bases(&self) -> Result<(BaseFrame, BaseFrame), FrameError> {
        let (nodes, edges) = self.tables();
        Ok((nodes.build_base()?, edges.build_base()?))
    }

    fn tables(&self) -> (Table, Table) {
        let c = "FeatStruct";
        let nodes = self.nodes.rows();
        let nodes = Table::new(c)
            .text("featstruct_id", nodes.iter().map(|r| r.featstruct_id.clone()))
            .u64("node_id", nodes.iter().map(|r| r.node_id).collect())
            .text("kind", nodes.iter().map(|r| r.kind.clone()))
            .opt_text("text_value", nodes.iter().map(|r| r.text_value.clone()).collect())
            .opt_i64("number_value", nodes.iter().map(|r| r.number_value).collect())
            .opt_bool("bool_value", nodes.iter().map(|r| r.bool_value).collect())
            .opt_u64("range_start", nodes.iter().map(|r| r.range_start.map(|v| v as u64)).collect())
            .opt_u64("range_end", nodes.iter().map(|r| r.range_end.map(|v| v as u64)).collect())
            .opt_text("variable", nodes.iter().map(|r| r.variable.clone()).collect())
            .opt_u64("reentrance_id", nodes.iter().map(|r| r.reentrance_id).collect());
        let edges = self.edges.rows();
        let edges = Table::new(c)
            .text("featstruct_id", edges.iter().map(|r| r.featstruct_id.clone()))
            .u64("parent_node_id", edges.iter().map(|r| r.parent_node_id).collect())
            .text("edge_kind", edges.iter().map(|r| r.edge_kind.clone()))
            .opt_text("edge_label", edges.iter().map(|r| r.edge_label.clone()).collect())
            .opt_u64("edge_index", edges.iter().map(|r| r.edge_index.map(|v| v as u64)).collect())
            .u64("child_node_id", edges.iter().map(|r| r.child_node_id).collect());
        (nodes, edges)
    }

    pub(crate) fn read_named(
        frames: &ConceptFrames,
        concept: &str,
        nodes: &str,
        edges: &str,
    ) -> Result<Self, FrameError> {
        Self::from_rows(frames.rows(concept, nodes)?, frames.rows(concept, edges)?)
    }

    fn from_rows(n: Rows<'_>, e: Rows<'_>) -> Result<Self, FrameError> {
        let mut out = Self::default();
        let (featstruct_id, node_id, kind) = (n.text("featstruct_id")?, n.u64("node_id")?, n.text("kind")?);
        let (text, number, boolean) = (n.opt_text("text_value")?, n.opt_i64("number_value")?, n.opt_bool("bool_value")?);
        let (start, end) = (n.opt_u64("range_start")?, n.opt_u64("range_end")?);
        let (variable, reentrance) = (n.opt_text("variable")?, n.opt_u64("reentrance_id")?);
        for row in 0..n.len() {
            out.nodes.push(FeatStructNodeRow {
                featstruct_id: featstruct_id[row].clone(),
                node_id: node_id[row],
                kind: kind[row].clone(),
                text_value: text[row].clone(),
                number_value: number[row],
                bool_value: boolean[row],
                range_start: start[row].map(|v| v as usize),
                range_end: end[row].map(|v| v as usize),
                variable: variable[row].clone(),
                reentrance_id: reentrance[row],
            });
        }
        let (featstruct_id, parent, kind) = (e.text("featstruct_id")?, e.u64("parent_node_id")?, e.text("edge_kind")?);
        let (label, index, child) = (e.opt_text("edge_label")?, e.opt_u64("edge_index")?, e.u64("child_node_id")?);
        let owners: BTreeSet<_> = out.nodes.rows().iter().map(|node| node.featstruct_id.as_str()).collect();
        if let Some(id) = featstruct_id.iter().find(|id| !owners.contains(id.as_str())) {
            return Err(FrameError::refused("feature", format!("edge for missing FeatStruct `{id}`")));
        }
        for row in 0..e.len() {
            out.edges.push(FeatStructEdgeRow {
                featstruct_id: featstruct_id[row].clone(),
                parent_node_id: parent[row],
                edge_kind: kind[row].clone(),
                edge_label: label[row].clone(),
                edge_index: index[row].map(|v| v as usize),
                child_node_id: child[row],
            });
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataframe::{col, lit, when};
    use crate::collections::dataset::core::frame::testing::{refusal, round_trip};
    use crate::collections::dataset::feature::featstruct::{
        FeatDict, FeatReentranceId, FeatStruct, FeatValue,
    };

    #[test]
    fn featstruct_decomposition_keeps_structure() {
        let mut agreement = FeatDict::new();
        agreement.insert("num".to_string(), FeatValue::Text("sg".to_string()));

        let mut root = FeatDict::new();
        root.insert("pos".to_string(), FeatValue::Text("noun".to_string()));
        root.insert(
            "agreement".to_string(),
            FeatValue::Struct(FeatStruct::Dict(agreement)),
        );
        root.insert(
            "coref".to_string(),
            FeatValue::ReentranceDef {
                id: FeatReentranceId(1),
                value: Box::new(FeatValue::Text("x".to_string())),
            },
        );

        let decomposition =
            FeatStructDecomposition::from_featstruct("featstruct:1", &FeatStruct::Dict(root));

        assert!(!decomposition.nodes.is_empty());
        assert!(!decomposition.edges.is_empty());
        assert!(decomposition
            .nodes
            .rows()
            .iter()
            .any(|node| node.kind == "reentrance-def"));
    }

    /// A FeatStruct with every kind of value.
    fn rich() -> FeatStruct {
        let mut inner = FeatDict::new();
        inner.insert("num".to_string(), FeatValue::text("sg"));
        inner.insert("count".to_string(), FeatValue::Number(-3));
        let mut root = FeatDict::new();
        root.insert("agr".to_string(), FeatValue::Struct(FeatStruct::Dict(inner)));
        root.insert("flag".to_string(), FeatValue::Bool(true));
        root.insert("nothing".to_string(), FeatValue::Null);
        root.insert("blank".to_string(), FeatValue::Empty);
        root.insert("var".to_string(), FeatValue::variable("x"));
        root.insert("span".to_string(), FeatValue::bytes_range(2, 9));
        root.insert(
            "items".to_string(),
            FeatValue::List(vec![FeatValue::text("a"), FeatValue::Number(1), FeatValue::Null]),
        );
        root.insert(
            "stack".to_string(),
            FeatValue::Struct(FeatStruct::List(vec![FeatValue::text("p"), FeatValue::text("q")])),
        );
        root.insert(
            "first".to_string(),
            FeatValue::ReentranceDef {
                id: FeatReentranceId(1),
                value: Box::new(FeatValue::text("shared")),
            },
        );
        root.insert("again".to_string(), FeatValue::Reentrant(FeatReentranceId(1)));
        FeatStruct::Dict(root)
    }

    #[test]
    fn a_featstruct_with_every_kind_of_value_round_trips_through_its_rows() {
        let original = rich();
        let decomposition = FeatStructDecomposition::from_featstruct("s", &original);
        assert_eq!(decomposition.to_featstruct().unwrap(), original);
        // A list at the root too.
        let list = FeatStruct::List(vec![FeatValue::Struct(rich()), FeatValue::text("z")]);
        let decomposition = FeatStructDecomposition::from_featstruct("l", &list);
        assert_eq!(decomposition.to_featstruct().unwrap(), list);
    }

    #[test]
    fn several_featstructs_share_two_baseframes_and_come_back_by_their_featstruct_id() {
        let (one, two) = (rich(), FeatStruct::Dict(FeatDict::new()));
        let frames = FeatStructFrames::from_structs([("seed", &one), ("essence", &two)]);
        let (nodes, edges) = frames.to_bases().expect("baseframes");
        let frames = ConceptFrames::new().with_base("n", nodes).with_base("e", edges);
        for schema in FeatStructFrames::schemas("n", "e") {
            frames.require("FeatStruct", &schema).expect("the declared shape");
        }
        let back = FeatStructFrames::read_named(&frames, "FeatStruct", "n", "e")
            .expect("read back");
        assert_eq!(back.featstruct_ids(), ["seed", "essence"]);
        assert_eq!(back.get("seed").unwrap(), Some(one));
        assert_eq!(back.get("essence").unwrap(), Some(two));
        assert_eq!(back.get("absent").unwrap(), None);
    }

    #[test]
    fn rows_that_are_not_a_tree_are_refused_with_their_ground() {
        let good = FeatStructDecomposition::from_featstruct("s", &rich());
        let refuse = |mutate: &dyn Fn(&mut Vec<FeatStructNodeRow>, &mut Vec<FeatStructEdgeRow>)| {
            let (mut nodes, mut edges) = (good.nodes.rows().to_vec(), good.edges.rows().to_vec());
            mutate(&mut nodes, &mut edges);
            FeatStructDecomposition {
                root_node_id: good.root_node_id,
                nodes: FeatStructNodeFrame::from_rows(nodes),
                edges: FeatStructEdgeFrame::from_rows(edges),
            }
            .to_featstruct()
            .expect_err("a refusal")
        };
        // A node with two parents.
        let ground = refuse(&|_, edges| {
            let mut extra = edges[1].clone();
            extra.parent_node_id = edges[0].parent_node_id;
            extra.edge_label = Some("dup".to_string());
            edges.push(extra);
        });
        assert!(ground.contains("two parents"), "{ground}");
        // A node nothing reaches.
        let ground = refuse(&|nodes, _| {
            let mut stray = nodes[1].clone();
            stray.node_id = 9_999;
            nodes.push(stray);
        });
        assert!(ground.contains("not reachable"), "{ground}");
        // A leaf that lost its value.
        let ground = refuse(&|nodes, _| {
            let text = nodes.iter_mut().find(|n| n.kind == "text").unwrap();
            text.text_value = None;
        });
        assert!(ground.contains("has no text_value"), "{ground}");
        // An index gap in a list.
        let ground = refuse(&|_, edges| {
            let gap = edges.iter_mut().find(|e| e.edge_kind == "index").unwrap();
            gap.edge_index = Some(7);
        });
        assert!(ground.contains("indexes are not"), "{ground}");
        // An edge to a node that is not there.
        let ground = refuse(&|_, edges| edges[0].child_node_id = 123_456);
        assert!(ground.contains("not a node"), "{ground}");
    }

    fn entry(name: &str, status: &str, ground: Option<&str>, mark: Option<FeatStruct>) -> FeatureEntry {
        FeatureEntry {
            feature_id: name.to_string(),
            name: name.to_string(),
            modality: if mark.is_some() { "Necessary" } else { "Contingent" }.to_string(),
            requirement: "optional".to_string(),
            subject: "model".to_string(),
            status: status.to_string(),
            ground: ground.map(str::to_string),
            featstruct: mark,
        }
    }

    fn mark(value: &str) -> FeatStruct {
        let mut dict = FeatDict::new();
        dict.insert("num".to_string(), FeatValue::text(value));
        FeatStruct::Dict(dict)
    }

    fn features() -> FeatureFrames {
        FeatureFrames {
            features: vec![
                entry("chars", "admitted", None, None),
                entry("long", "admitted", None, Some(mark("sg"))),
                entry("ghost", "unrealizable", Some("no such column"), Some(mark("pl"))),
            ],
            dependencies: Graph::from_edges([
                ("long".to_string(), "chars".to_string()),
                ("ghost".to_string(), "long".to_string()),
            ])
            .expect("dag"),
        }
    }

    #[test]
    fn features_their_marks_and_their_dependencies_round_trip_through_frames() {
        let before = features();
        assert_eq!(
            before.frames().expect("frames").names().collect::<Vec<_>>(),
            ["features", "dependencies", "featstruct_nodes", "featstruct_edges"]
        );
        let after = round_trip(&before);
        assert_eq!(after.features, before.features);
        assert_eq!(after.dependencies.edges(), before.dependencies.edges());
        assert_eq!(after.refusals(), [("ghost", "unrealizable", "no such column")]);
        // A changed mark is another fingerprint.
        let mut other = features();
        other.features[1].featstruct = Some(mark("pl"));
        assert_ne!(other.fingerprint().unwrap(), before.fingerprint().unwrap());
        // No Features at all is still frames.
        let none = FeatureFrames {
            features: vec![],
            dependencies: Graph::new(),
        };
        assert_eq!(round_trip(&none).features.len(), 0);
    }

    #[test]
    fn dependency_graph_view_queries_existing_object_frames_without_folders() {
        use crate::collections::dataset::dsl::functions::graph::{gql_col, matching, node, outgoing};
        let before = features();
        let frames = before.frames().unwrap();
        assert!(frames.base(FEATURES).is_some());
        let fingerprint = frames.fingerprint();
        let query = matching(node("f").with_label("Feature"), [outgoing("r", node("d")).with_type("DEPENDS_ON")])
            .where_expr(gql_col("f", "status").eq(lit("admitted")));
        let query = crate::gql_return!(query; f.name as feature, d.name as dependency);
        let result = frames.query::<FeatureFrames>("dependencies", query.clone(), None).unwrap();
        assert_eq!(result.row_count(), 1);
        assert_eq!(result.node().property("feature").unwrap().str().unwrap().get(0), Some("long"));
        assert_eq!(result.node().property("dependency").unwrap().str().unwrap().get(0), Some("chars"));
        assert_eq!(frames.fingerprint(), fingerprint);
        assert_eq!(FeatureFrames::from_frames(&frames).unwrap().features[1].featstruct, before.features[1].featstruct);
        assert!(frames.query::<FeatureFrames>("unknown", query.clone(), None).unwrap_err().ground().contains("unknown graph view"));
        let bad = frames.replacing(FEATURES, frames.get(FEATURES).unwrap().with_columns(&[lit("invalid").alias("status")]).unwrap());
        assert!(bad.query::<FeatureFrames>("dependencies", query, None).is_err());
    }

    #[test]
    fn dependency_view_preserves_isolated_features_and_unambiguous_link_ids() {
        use crate::collections::dataset::dsl::functions::graph::{matching, node};
        let stored = FeatureFrames {
            features: ["a", "ab", "bc", "c", "isolated"].into_iter().map(|name| entry(name, "admitted", None, None)).collect(),
            dependencies: Graph::from_edges([("a".into(), "bc".into()), ("ab".into(), "c".into())]).unwrap(),
        };
        let frames = stored.frames().unwrap();
        let graph = FeatureFrames::graph_sources(&frames, "dependencies").unwrap().collect_graph().unwrap();
        assert_eq!(graph.nodes().row_count(), 5);
        assert_eq!(graph.links().row_count(), 2);
        let query = crate::gql_return!(matching(node("f"), []); f.name as name);
        assert_eq!(frames.query::<FeatureFrames>("dependencies", query, None).unwrap().row_count(), 5);
    }

    #[test]
    fn a_judgment_of_each_row_keeps_its_subject_through_the_frames() {
        let mut stored = features();
        stored.features[1].subject = "row".to_string();
        let back = round_trip(&stored);
        let subjects: Vec<&str> = back.features.iter().map(|f| f.subject.as_str()).collect();
        assert_eq!(subjects, ["model", "row", "model"]);
        // the subject is part of what the frames fingerprint: a Model assertion and a row judgment differ
        assert_ne!(stored.fingerprint().unwrap(), features().fingerprint().unwrap());
    }

    #[test]
    fn a_stored_feature_that_the_concept_refuses_is_refused_with_its_ground() {
        let frames = features().frames().expect("frames");
        let set = |column: &str, value: &str| {
            frames.replacing("features", frames.get("features").unwrap().with_columns(&[lit(value).alias(column)]).unwrap())
        };
        assert!(refusal::<FeatureFrames>(&set("modality", "Maybe")).contains("`Maybe` is not a modality"));
        assert!(refusal::<FeatureFrames>(&set("requirement", "must")).contains("is not a requirement"));
        assert!(refusal::<FeatureFrames>(&set("subject", "everyone")).contains("is not a subject"));
        assert!(refusal::<FeatureFrames>(&set("status", "rejected")).contains("neither `admitted`"));
        // Every row admitted: the refused one now carries a ground it should not have.
        assert!(refusal::<FeatureFrames>(&set("status", "admitted")).contains("admitted but carries a ground"));
        // A name given twice.
        assert!(refusal::<FeatureFrames>(&set("name", "chars")).contains("`chars` is given twice"));
    }

    #[test]
    fn a_refusal_with_no_ground_and_a_stray_mark_or_dependency_are_refused() {
        // Refused as they are made: a Concept only writes what it can read.
        let mut bad = features();
        bad.features[2].ground = None;
        assert!(bad.frames().unwrap_err().ground().contains("with no ground"));

        let mut stray_dependency = features();
        stray_dependency.dependencies = Graph::from_edges([("long".to_string(), "nowhere".to_string())]).unwrap();
        assert!(stray_dependency.frames().unwrap_err().ground().contains("`nowhere`, which is not a Feature"));

        // The ID, rather than the display name, owns the FeatStruct.
        let frames = features().frames().expect("frames");
        let renamed = frames
            .get("features")
            .unwrap()
            .with_columns(&[when(col("feature_id").eq(lit("long"))).then(lit("short")).otherwise(col("feature_id")).alias("feature_id")])
            .unwrap();
        assert!(refusal::<FeatureFrames>(&frames.replacing("features", renamed)).contains("which is not a Feature"));
    }
}
