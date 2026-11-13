//! Rational dataset frame scaffolds for Feature persistence.
//!
//! These rows model feature definitions and grammar/binding relationships in a
//! database-oriented shape.

use std::collections::HashMap;

use crate::collections::dataframe::pl::{DataFrame, DataType, NamedFrom, Series};
use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::core::frame::{
    bools, i64s, strings, u64s, FrameError, FrameSchema,
};
use crate::collections::dataset::feature::featstruct::{
    FeatDict, FeatList, FeatReentranceId, FeatStruct, FeatValue,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureSpecRow {
    pub feature_id: String,
    pub role: String,
    pub dtype: String,
    pub property: Option<String>,
    pub path: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FeatureSpecFrame {
    rows: Vec<FeatureSpecRow>,
}

impl FeatureSpecFrame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_rows(rows: Vec<FeatureSpecRow>) -> Self {
        Self { rows }
    }

    pub fn push(&mut self, row: FeatureSpecRow) {
        self.rows.push(row);
    }

    pub fn rows(&self) -> &[FeatureSpecRow] {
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
pub struct FeatureGrammarRow {
    pub grammar_id: String,
    pub feature_id: String,
    pub production: String,
    pub constraint: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FeatureGrammarFrame {
    rows: Vec<FeatureGrammarRow>,
}

impl FeatureGrammarFrame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_rows(rows: Vec<FeatureGrammarRow>) -> Self {
        Self { rows }
    }

    pub fn push(&mut self, row: FeatureGrammarRow) {
        self.rows.push(row);
    }

    pub fn rows(&self) -> &[FeatureGrammarRow] {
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
pub struct ModelFeatureBindingRow {
    pub model_id: String,
    pub feature_id: String,
    pub relation: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelFeatureBindingFrame {
    rows: Vec<ModelFeatureBindingRow>,
}

impl ModelFeatureBindingFrame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_rows(rows: Vec<ModelFeatureBindingRow>) -> Self {
        Self { rows }
    }

    pub fn push(&mut self, row: ModelFeatureBindingRow) {
        self.rows.push(row);
    }

    pub fn rows(&self) -> &[ModelFeatureBindingRow] {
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
pub struct FeatStructNodeRow {
    pub struct_id: String,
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
    pub struct_id: String,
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
    pub fn from_featstruct(struct_id: impl Into<String>, value: &FeatStruct) -> Self {
        let struct_id = struct_id.into();
        let mut builder = FeatStructBuilder {
            struct_id,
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
    struct_id: String,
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
                    struct_id: self.struct_id.clone(),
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
                        struct_id: self.struct_id.clone(),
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
                    struct_id: self.struct_id.clone(),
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
                        struct_id: self.struct_id.clone(),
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
                struct_id: self.struct_id.clone(),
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
                struct_id: self.struct_id.clone(),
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
                struct_id: self.struct_id.clone(),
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
                struct_id: self.struct_id.clone(),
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
                struct_id: self.struct_id.clone(),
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
                struct_id: self.struct_id.clone(),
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
                struct_id: self.struct_id.clone(),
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
                struct_id: self.struct_id.clone(),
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
                    struct_id: self.struct_id.clone(),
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
                    struct_id: self.struct_id.clone(),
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
                    struct_id: self.struct_id.clone(),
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
                        struct_id: self.struct_id.clone(),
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
// The inverse, and the DataFrames
// ---------------------------------------------------------------------------

impl FeatStructDecomposition {
    /// The feature structure these rows describe: the inverse of [`FeatStructDecomposition::from_featstruct`]. The rows are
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
        let root = reader.structure(self.root_node_id)?;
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

    /// A structure (a dict or a list node), counting the visit.
    fn structure(&mut self, id: u64) -> Result<FeatStruct, String> {
        let kind = self.node(id).kind.clone();
        self.structure_of(id, &kind)
    }

    /// The structure at `id`, whose node has been visited already.
    fn structure_of(&mut self, id: u64, kind: &str) -> Result<FeatStruct, String> {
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
            other => Err(format!("node {id}: `{other}` is not a structure")),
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
            "dict" | "list" => Ok(FeatValue::Struct(self.structure_of(id, &row.kind)?)),
            "value-list" => Ok(FeatValue::List(self.indexed(id)?)),
            other => Err(format!("node {id}: `{other}` is not a kind of node")),
        }
    }
}

/// The decompositions of several feature structures, as two DataFrames: `nodes` and `edges`, each row keyed by the `struct_id` of the
/// structure it belongs to. A tree (reentrance stays as `reentrance-def` and `reentrant` nodes, joined on `reentrance_id`), so the
/// round trip is exact by construction and a Polars join recovers the sharing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FeatStructFrames {
    nodes: FeatStructNodeFrame,
    edges: FeatStructEdgeFrame,
}

impl FeatStructFrames {
    /// The frames of these structures, each under its own `struct_id`.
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

    /// The `struct_id`s present, in the order their first node appears.
    pub fn struct_ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = Vec::new();
        for row in self.nodes.rows() {
            if !ids.contains(&row.struct_id) {
                ids.push(row.struct_id.clone());
            }
        }
        ids
    }

    /// The structure stored under `struct_id`, if there is one. Refused if its rows are not a well-formed tree.
    pub fn get(&self, struct_id: &str) -> Result<Option<FeatStruct>, String> {
        let nodes: Vec<FeatStructNodeRow> = self
            .nodes
            .rows()
            .iter()
            .filter(|row| row.struct_id == struct_id)
            .cloned()
            .collect();
        if nodes.is_empty() {
            return Ok(None);
        }
        let edges: Vec<FeatStructEdgeRow> = self
            .edges
            .rows()
            .iter()
            .filter(|row| row.struct_id == struct_id)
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
                    ("struct_id", text()),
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
                    ("struct_id", text()),
                    ("parent_node_id", DataType::UInt64),
                    ("edge_kind", text()),
                    ("edge_label", text()),
                    ("edge_index", DataType::UInt64),
                    ("child_node_id", DataType::UInt64),
                ],
            ),
        ]
    }

    /// The two DataFrames: `(nodes, edges)`.
    pub fn to_dataframes(&self) -> Result<(GDSDataFrame, GDSDataFrame), FrameError> {
        let rows = self.nodes.rows();
        let nodes = DataFrame::new(
            rows.len(),
            vec![
                Series::new("struct_id".into(), rows.iter().map(|r| r.struct_id.clone()).collect::<Vec<_>>()).into(),
                Series::new("node_id".into(), rows.iter().map(|r| r.node_id).collect::<Vec<_>>()).into(),
                Series::new("kind".into(), rows.iter().map(|r| r.kind.clone()).collect::<Vec<_>>()).into(),
                Series::new("text_value".into(), rows.iter().map(|r| r.text_value.clone()).collect::<Vec<_>>()).into(),
                Series::new("number_value".into(), rows.iter().map(|r| r.number_value).collect::<Vec<_>>()).into(),
                Series::new("bool_value".into(), rows.iter().map(|r| r.bool_value).collect::<Vec<_>>()).into(),
                Series::new("range_start".into(), rows.iter().map(|r| r.range_start.map(|v| v as u64)).collect::<Vec<_>>()).into(),
                Series::new("range_end".into(), rows.iter().map(|r| r.range_end.map(|v| v as u64)).collect::<Vec<_>>()).into(),
                Series::new("variable".into(), rows.iter().map(|r| r.variable.clone()).collect::<Vec<_>>()).into(),
                Series::new("reentrance_id".into(), rows.iter().map(|r| r.reentrance_id).collect::<Vec<_>>()).into(),
            ],
        )?;
        let rows = self.edges.rows();
        let edges = DataFrame::new(
            rows.len(),
            vec![
                Series::new("struct_id".into(), rows.iter().map(|r| r.struct_id.clone()).collect::<Vec<_>>()).into(),
                Series::new("parent_node_id".into(), rows.iter().map(|r| r.parent_node_id).collect::<Vec<_>>()).into(),
                Series::new("edge_kind".into(), rows.iter().map(|r| r.edge_kind.clone()).collect::<Vec<_>>()).into(),
                Series::new("edge_label".into(), rows.iter().map(|r| r.edge_label.clone()).collect::<Vec<_>>()).into(),
                Series::new("edge_index".into(), rows.iter().map(|r| r.edge_index.map(|v| v as u64)).collect::<Vec<_>>()).into(),
                Series::new("child_node_id".into(), rows.iter().map(|r| r.child_node_id).collect::<Vec<_>>()).into(),
            ],
        )?;
        Ok((GDSDataFrame::new(nodes), GDSDataFrame::new(edges)))
    }

    /// The structures from their two DataFrames (the columns must be those of [`FeatStructFrames::schemas`]; check them first).
    pub fn from_dataframes(nodes: &GDSDataFrame, edges: &GDSDataFrame) -> Result<Self, FrameError> {
        let required = |value: Option<String>, column: &str| {
            value.ok_or_else(|| FrameError::Polars(format!("`{column}` is null")))
        };
        let (struct_id, kind) = (strings(nodes, "struct_id")?, strings(nodes, "kind")?);
        let (node_id, reentrance) = (u64s(nodes, "node_id")?, u64s(nodes, "reentrance_id")?);
        let (text, variable) = (strings(nodes, "text_value")?, strings(nodes, "variable")?);
        let (number, boolean) = (i64s(nodes, "number_value")?, bools(nodes, "bool_value")?);
        let (start, end) = (u64s(nodes, "range_start")?, u64s(nodes, "range_end")?);
        let mut out = Self::default();
        for row in 0..nodes.row_count() {
            out.nodes.push(FeatStructNodeRow {
                struct_id: required(struct_id[row].clone(), "struct_id")?,
                node_id: node_id[row].ok_or_else(|| FrameError::Polars("`node_id` is null".into()))?,
                kind: required(kind[row].clone(), "kind")?,
                text_value: text[row].clone(),
                number_value: number[row],
                bool_value: boolean[row],
                range_start: start[row].map(|v| v as usize),
                range_end: end[row].map(|v| v as usize),
                variable: variable[row].clone(),
                reentrance_id: reentrance[row],
            });
        }
        let (struct_id, kind) = (strings(edges, "struct_id")?, strings(edges, "edge_kind")?);
        let (parent, child) = (u64s(edges, "parent_node_id")?, u64s(edges, "child_node_id")?);
        let (label, index) = (strings(edges, "edge_label")?, u64s(edges, "edge_index")?);
        for row in 0..edges.row_count() {
            out.edges.push(FeatStructEdgeRow {
                struct_id: required(struct_id[row].clone(), "struct_id")?,
                parent_node_id: parent[row].ok_or_else(|| FrameError::Polars("`parent_node_id` is null".into()))?,
                edge_kind: required(kind[row].clone(), "edge_kind")?,
                edge_label: label[row].clone(),
                edge_index: index[row].map(|v| v as usize),
                child_node_id: child[row].ok_or_else(|| FrameError::Polars("`child_node_id` is null".into()))?,
            });
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::feature::featstruct::{
        FeatDict, FeatReentranceId, FeatStruct, FeatValue,
    };

    #[test]
    fn feature_spec_frame_tracks_rows() {
        let mut frame = FeatureSpecFrame::new();
        frame.push(FeatureSpecRow {
            feature_id: "feature:pos".to_string(),
            role: "projection".to_string(),
            dtype: "string".to_string(),
            property: Some("tag".to_string()),
            path: Some("offsets:[0]".to_string()),
        });
        assert_eq!(frame.len(), 1);
    }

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

    /// A structure with every kind of value.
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
    fn several_structures_share_two_dataframes_and_come_back_by_their_struct_id() {
        let (one, two) = (rich(), FeatStruct::Dict(FeatDict::new()));
        let frames = FeatStructFrames::from_structs([("seed", &one), ("essence", &two)]);
        let (nodes, edges) = frames.to_dataframes().expect("dataframes");
        for schema in FeatStructFrames::schemas("n", "e") {
            let frame = if schema.name() == "n" { &nodes } else { &edges };
            schema.check(frame).expect("the declared shape");
        }
        let back = FeatStructFrames::from_dataframes(&nodes, &edges).expect("read back");
        assert_eq!(back.struct_ids(), ["seed", "essence"]);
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
}
