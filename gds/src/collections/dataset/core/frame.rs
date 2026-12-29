//! The Frame protocol: what a Frame is, and what a Pipeline Component must say to be part of one.
//!
//! A Frame (`bf`, `mf`, `lf`) is a Begin:End instance defined by three Pipeline Components. Together these Frames form
//! the object execution environment. Each Component contributes named Object Frames through its driver in
//! its own schema. ConceptFrames retains their BaseFrames in memory; existing adapters and IO use their
//! DataFrame appearances. This module is the common ground of the two tiers:
//!
//! - the **Idea root** (`base_frame/base.rs`, `meta_frame/meta.rs`, `logic_frame/logic.rs`) is rigid: it chains instances by
//!   fingerprint, and asks each Component's driver for its frames;
//! - a **Component** owns its domain objects and implements [`ConceptDriver`] in its `frames.rs`: it declares the schemas
//!   of its persisted frames, builds them ([`ConceptDriver::to_frames`]), and rebuilds its state from them
//!   ([`ConceptDriver::from_frames`]). [`super::idea::OCULUS`] declares one Concept per Frame.
//!   The Component name addresses one Driver's contribution to the shared Concept.
//!
//! Terminology: `bf`, `mf`, and `lf` are root **Pipeline Frames**, each with three Components.
//! Each Component owns a Component-defined collection of **Persisted Object Frames**: named Polars tables
//! representing its object state. Three roots with three Components form the established 3 × 3 partial Cube.
//! The Reality-level design pairs Kernel and Agent cubes through a shared Being–Essence–Concept judgment dimension;
//! its realization remains open. Table counts are independent of these triads;
//! the driver declares their actual schemas. Objects and tables need not correspond one to one.
//! A Component's `frames.rs` is its object persistence adapter, with no independent pipeline stage lifecycle.
//! The root manages the stage; the folder performs physical storage.
//!
//! A malformed frame is **refused with a ground**, never repaired and never ignored: [`FrameError`] says which Component, which frame,
//! and why. Reading back is checking, as a stored Form is re-pinned to its guideline when it is read.
//!
//! [`ConceptFrames::fingerprint`] records one contribution. The Frame instance records its own Beginning and End.
//! The folder ([`crate::collections::dataset::core::folder`]) is a util beneath this protocol: it only places frames on disk.

use std::collections::BTreeSet;
use std::fmt;

use sha2::{Digest, Sha256};

use crate::collections::dataframe::pl::{DataType, PolarsError};
use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::base_frame::{
    BaseFrame, gql_ir::AstNode, graph_source::GraphSources,
    source_provider::SourceArguments, statement::Statement,
};

/// Why a Component's frames could not be made, or could not be read back.
#[derive(Debug)]
pub enum FrameError {
    /// A frame the Component needs is not there.
    MissingFrame { concept: String, frame: String },
    /// A frame is there but its columns are not the declared schema's.
    Schema {
        concept: String,
        frame: String,
        ground: String,
    },
    /// The frames have the right shape but say something the Component refuses (a stored Form that no longer gives its pin, say).
    Refused { concept: String, ground: String },
    /// A Polars failure, rendered.
    Polars(String),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingFrame { concept, frame } => {
                write!(f, "{concept}: the frame `{frame}` is missing")
            }
            Self::Schema {
                concept,
                frame,
                ground,
            } => write!(f, "{concept}: the frame `{frame}` is malformed: {ground}"),
            Self::Refused { concept, ground } => write!(f, "{concept}: refused: {ground}"),
            Self::Polars(message) => write!(f, "frame: {message}"),
        }
    }
}

impl std::error::Error for FrameError {}

impl FrameError {
    /// The Component refuses what the frames say (a fault of content). The one way to make this error.
    pub fn refused(concept: &str, ground: impl Into<String>) -> Self {
        Self::Refused {
            concept: concept.to_string(),
            ground: ground.into(),
        }
    }

    /// A frame is not of its declared shape (a fault of shape).
    pub fn schema(concept: &str, frame: &str, ground: impl Into<String>) -> Self {
        Self::Schema {
            concept: concept.to_string(),
            frame: frame.to_string(),
            ground: ground.into(),
        }
    }

    /// Why, in words, whichever fault it is.
    pub fn ground(&self) -> String {
        match self {
            Self::MissingFrame { frame, .. } => format!("the frame `{frame}` is missing"),
            Self::Schema { ground, .. } | Self::Refused { ground, .. } => ground.clone(),
            Self::Polars(message) => message.clone(),
        }
    }
}

impl From<PolarsError> for FrameError {
    fn from(error: PolarsError) -> Self {
        Self::Polars(error.to_string())
    }
}

/// The declared shape of one Object Frame: columns with dtypes. A closed schema allows no other columns; an open one
/// allows more (the working text Dataset carries whatever Feature columns were added).
#[derive(Debug, Clone)]
pub struct FrameSchema {
    name: String,
    columns: Vec<(String, DataType)>,
    open: bool,
}

impl FrameSchema {
    /// A closed schema: exactly these columns, with these dtypes.
    pub fn closed<I, S>(name: impl Into<String>, columns: I) -> Self
    where
        I: IntoIterator<Item = (S, DataType)>,
        S: Into<String>,
    {
        Self {
            name: name.into(),
            columns: columns.into_iter().map(|(n, t)| (n.into(), t)).collect(),
            open: false,
        }
    }

    /// An open schema: at least these columns, with these dtypes; others are allowed.
    pub fn open<I, S>(name: impl Into<String>, columns: I) -> Self
    where
        I: IntoIterator<Item = (S, DataType)>,
        S: Into<String>,
    {
        Self {
            open: true,
            ..Self::closed(name, columns)
        }
    }

    /// The frame's name, also its file name on disk.
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn columns(&self) -> &[(String, DataType)] {
        &self.columns
    }

    /// Whether a matching Object Frame may carry additional columns.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Whether `frame` is of this shape. The ground names the first thing that is not.
    pub fn check(&self, frame: &GDSDataFrame) -> Result<(), String> {
        let mut seen = BTreeSet::new();
        for (name, dtype) in &self.columns {
            let column = frame
                .dataframe()
                .column(name)
                .map_err(|_| format!("column `{name}` is missing"))?;
            if column.dtype() != dtype {
                return Err(format!(
                    "column `{name}` is {} but the schema says {dtype}",
                    column.dtype()
                ));
            }
            seen.insert(name.as_str());
        }
        if !self.open {
            for found in frame.column_names() {
                if !seen.contains(found.as_str()) {
                    return Err(format!("column `{found}` is not in the schema"));
                }
            }
        }
        Ok(())
    }
}

/// A string column as optional values, in row order. A column of another dtype is refused (with the Polars ground).
pub fn strings(frame: &GDSDataFrame, column: &str) -> Result<Vec<Option<String>>, FrameError> {
    let series = frame.get_column(column)?;
    Ok(series.str()?.iter().map(|v| v.map(str::to_string)).collect())
}

/// A `u64` column as optional values, in row order.
pub fn u64s(frame: &GDSDataFrame, column: &str) -> Result<Vec<Option<u64>>, FrameError> {
    let series = frame.get_column(column)?;
    Ok(series.u64()?.iter().collect())
}

/// An `i64` column as optional values, in row order.
pub fn i64s(frame: &GDSDataFrame, column: &str) -> Result<Vec<Option<i64>>, FrameError> {
    let series = frame.get_column(column)?;
    Ok(series.i64()?.iter().collect())
}

/// A boolean column as optional values, in row order.
pub fn bools(frame: &GDSDataFrame, column: &str) -> Result<Vec<Option<bool>>, FrameError> {
    let series = frame.get_column(column)?;
    Ok(series.bool()?.iter().collect())
}

/// A Component's named Object Frames, backed by BaseFrame in memory.
/// The DataFrame accessors expose their appearances to existing adapters and IO.
#[derive(Debug, Clone, Default)]
pub struct ConceptFrames {
    frames: Vec<(String, BaseFrame)>,
}

impl ConceptFrames {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a frame. A name already present is replaced.
    pub fn with(self, name: impl Into<String>, frame: GDSDataFrame) -> Self {
        self.with_base(name, BaseFrame::of(frame))
    }

    /// Retain the result and its computation/Path as one named Object Frame.
    pub fn with_base(mut self, name: impl Into<String>, frame: BaseFrame) -> Self {
        let name = name.into();
        self.frames.retain(|(existing, _)| *existing != name);
        self.frames.push((name, frame));
        self
    }

    /// These frames with `name` replaced by `frame` (or added): how a frame is edited without the others being touched.
    pub fn replacing(&self, name: &str, frame: GDSDataFrame) -> Self {
        let mut out = Self::new();
        for (existing, current) in self.bases() {
            out = if existing == name {
                out.with(existing, frame.clone())
            } else {
                out.with_base(existing, current.clone())
            };
        }
        if self.get(name).is_none() {
            out = out.with(name, frame);
        }
        out
    }

    /// The frame `name` as rows to read. Refused if it is missing.
    pub fn rows<'a>(&'a self, concept: &'a str, name: &'a str) -> Result<crate::collections::dataset::core::table::Rows<'a>, FrameError> {
        let frame = self.base(name).ok_or_else(|| FrameError::MissingFrame {
            concept: concept.to_string(),
            frame: name.to_string(),
        })?;
        Ok(crate::collections::dataset::core::table::Rows::of_base(concept, name, frame))
    }

    pub fn get(&self, name: &str) -> Option<&GDSDataFrame> {
        self.base(name).map(BaseFrame::dataframe)
    }

    pub fn base(&self, name: &str) -> Option<&BaseFrame> {
        self.frames
            .iter()
            .find(|(existing, _)| existing == name)
            .map(|(_, frame)| frame)
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.frames.iter().map(|(name, _)| name.as_str())
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &GDSDataFrame)> {
        self.frames.iter().map(|(name, frame)| (name.as_str(), frame.dataframe()))
    }

    pub fn bases(&self) -> impl Iterator<Item = (&str, &BaseFrame)> {
        self.frames.iter().map(|(name, frame)| (name.as_str(), frame))
    }

    /// Query a Component-defined graph view; folder locations play no role.
    pub fn query<D: ConceptDriver>(
        &self,
        view: &str,
        query: AstNode,
        args: Option<&SourceArguments>,
    ) -> Result<BaseFrame, FrameError> {
        let sources = self.graph_sources::<D>(view)?;
        Statement::new(query, sources)
            .run_base(args, None)
            .map_err(|error| FrameError::refused(D::COMPONENT, error.to_string()))
    }

    /// Expose a named graph view after the Component driver checks reconstruction.
    pub fn graph_sources<D: ConceptDriver>(&self, view: &str) -> Result<GraphSources, FrameError> {
        D::from_frames(self)?;
        D::graph_sources(self, view)
    }

    /// The frame `schema` names, checked against it. Refused if it is missing or its columns are not the schema's.
    pub fn require(&self, concept: &str, schema: &FrameSchema) -> Result<&GDSDataFrame, FrameError> {
        let frame = self.get(schema.name()).ok_or_else(|| FrameError::MissingFrame {
            concept: concept.to_string(),
            frame: schema.name().to_string(),
        })?;
        schema.check(frame).map_err(|ground| FrameError::Schema {
            concept: concept.to_string(),
            frame: schema.name().to_string(),
            ground,
        })?;
        Ok(frame)
    }

    /// The Component's content hash: SHA-256 over each frame's name and its own fingerprint, in name order, so it does not depend
    /// on the order the frames were made in, and it changes when any value of any frame does.
    pub fn fingerprint(&self) -> String {
        let mut named: Vec<(&str, String)> = self
            .frames
            .iter()
            .map(|(name, frame)| (name.as_str(), frame.fingerprint()))
            .collect();
        named.sort();
        let mut hasher = Sha256::new();
        for (name, fingerprint) in named {
            hasher.update(format!("{name}:{fingerprint}\n").as_bytes());
        }
        hasher
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }
}

/// A Component's boundary with its Frame, implemented in that Component's `frames.rs`.
///
/// Architectural responsibility: preserve this Component's contribution to its Frame's Concept.
/// This API exposes persistence and reconstruction checks. Its relation to reflective Concept execution remains open.
///
/// `from_frames` must check before it trusts: it starts with [`ConceptDriver::check`], and refuses what the frames contradict.
pub trait ConceptDriver: Sized + 'static {
    /// The Component's stable name, used to namespace its Object Frames.
    const COMPONENT: &'static str;

    /// The required declaration at the root of a spec-aware Component.
    const SPEC_TABLE: Option<&'static str> = None;

    /// The Object Frames this Component owns, with their schemas.
    fn schemas() -> Vec<FrameSchema>;

    /// Fixed tables a Component emits only when it holds the corresponding state.
    fn optional_schemas() -> Vec<FrameSchema> { Vec::new() }

    /// Component-owned graph interpretation of its Object Frames. Tables do
    /// not become graph Nodes/Links merely by being stored in a BaseFrame.
    /// The default refuses an unimplemented view; Components opt in separately.
    fn graph_sources(_frames: &ConceptFrames, view: &str) -> Result<GraphSources, FrameError> {
        Err(FrameError::refused(Self::COMPONENT, format!("unknown graph view `{view}`")))
    }

    /// Optional index of Frames belonging to managed Objects. The index is
    /// a String column named `name`, sorted and unique. Plan-only legacy
    /// instances may omit it. FrameFolder uses it to discover dynamic tables.
    fn object_frame_index() -> Option<&'static str> { None }

    fn object_frame_names(frames: &ConceptFrames) -> Result<Vec<String>, FrameError> {
        let Some(index) = Self::object_frame_index() else { return Ok(Vec::new()); };
        if frames.get(index).is_none() { return Ok(Vec::new()); }
        frames.require(Self::COMPONENT, &FrameSchema::closed(index, [("name", DataType::String)]))?;
        let names = frames.rows(Self::COMPONENT, index)?.text("name")?;
        let fixed: BTreeSet<_> = Self::schemas().into_iter().chain(Self::optional_schemas()).map(|schema| schema.name().to_owned()).collect();
        if names.windows(2).any(|pair| pair[0] >= pair[1]) || names.iter().any(|name| {
            name.is_empty() || !name.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
                || name == index || fixed.contains(name)
        }) {
            return Err(FrameError::refused(Self::COMPONENT, "object frame names must be sorted, unique, safe and distinct from fixed frames"));
        }
        Ok(names)
    }

    /// The Component as frames. They must satisfy [`ConceptDriver::schemas`].
    fn to_frames(&self) -> Result<ConceptFrames, FrameError>;

    /// The Component from frames. Refuses a frame that is missing or malformed, and anything the frames contradict.
    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError>;

    /// The Component's frames, made *and checked*: of their declared shape, and such that they read back (a Component only ever writes what it can
    /// read). This is what callers use; `to_frames` is what a driver implements.
    fn frames(&self) -> Result<ConceptFrames, FrameError> {
        let frames = self.to_frames()?;
        Self::check(&frames)?;
        Self::from_frames(&frames)?;
        Ok(frames)
    }

    /// Every declared frame is present and of its declared shape.
    fn check(frames: &ConceptFrames) -> Result<(), FrameError> {
        for schema in Self::schemas() {
            frames.require(Self::COMPONENT, &schema)?;
        }
        for schema in Self::optional_schemas() {
            if frames.get(schema.name()).is_some() {
                frames.require(Self::COMPONENT, &schema)?;
            }
        }
        for name in Self::object_frame_names(frames)? {
            if frames.get(&name).is_none() {
                return Err(FrameError::MissingFrame { concept: Self::COMPONENT.to_owned(), frame: name });
            }
        }
        Ok(())
    }

    /// The Component's content hash: that of its frames, which are checked as they are made.
    fn fingerprint(&self) -> Result<String, FrameError> {
        Ok(self.frames()?.fingerprint())
    }
}

// ---------------------------------------------------------------------------
// The Idea root: an instance, and the fingerprints of its Components
// ---------------------------------------------------------------------------

/// The Frames of the vertical triad, by the name they are written under.
pub const LEVELS: [&str; 3] = [
    super::idea::OCULUS.a.level,
    super::idea::OCULUS.u.level,
    super::idea::OCULUS.m.level,
];

/// One Begin:End instance of a Frame at a stage: the Idea's rigid record. It says where the stage began and what it concluded as, and
/// nothing else; everything else the stage kept is in its Components' frames.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instance {
    /// `bf`, `mf` or `lf`.
    pub level: String,
    /// The fingerprint of what the stage began from.
    pub beginning: String,
    /// The fingerprint of what it concluded as.
    pub end: String,
    /// The mode the stage was run in (`Fit` or `Preview`); null for a Frame that is not run (`lf`).
    pub mode: Option<String>,
}

/// The fingerprint a Component's frames had when the stage was written: verification compares this with
/// the recovered Object Frames, even if their schemas still match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConceptPrint {
    pub level: String,
    /// Version 3 calls the Component namespace `concept` on disk.
    pub concept: String,
    pub fingerprint: String,
}

fn instance_schema() -> FrameSchema {
    let text = || DataType::String;
    FrameSchema::closed(
        "instance",
        [("level", text()), ("beginning", text()), ("end", text()), ("mode", text())],
    )
}

fn print_schema() -> FrameSchema {
    let text = || DataType::String;
    FrameSchema::closed(
        "concepts",
        [("level", text()), ("concept", text()), ("fingerprint", text())],
    )
}

fn root_refused(ground: impl Into<String>) -> FrameError {
    FrameError::Refused {
        concept: "instance".to_string(),
        ground: ground.into(),
    }
}

impl Instance {
    /// The instances of a stage as one frame, a row per Frame.
    pub fn to_frame(instances: &[Instance]) -> Result<GDSDataFrame, FrameError> {
        use crate::collections::dataframe::pl::{DataFrame, NamedFrom, Series};
        let column = |name: &str, values: Vec<Option<String>>| -> crate::collections::dataframe::pl::Column {
            Series::new(name.into(), values).into()
        };
        let frame = DataFrame::new(
            instances.len(),
            vec![
                column("level", instances.iter().map(|i| Some(i.level.clone())).collect()),
                column("beginning", instances.iter().map(|i| Some(i.beginning.clone())).collect()),
                column("end", instances.iter().map(|i| Some(i.end.clone())).collect()),
                column("mode", instances.iter().map(|i| i.mode.clone()).collect()),
            ],
        )?;
        Ok(GDSDataFrame::new(frame))
    }

    /// The instances of a stage from their frame. Refused if a level is not one, is given twice, or the stage lacks `bf` or `mf`
    /// (every stage has a Base and a Meta), or a Frame that is run has no mode.
    pub fn from_frame(frame: &GDSDataFrame) -> Result<Vec<Instance>, FrameError> {
        instance_schema().check(frame).map_err(|ground| FrameError::Schema {
            concept: "instance".to_string(),
            frame: "instance".to_string(),
            ground,
        })?;
        let (levels, beginnings, ends, modes) = (
            strings(frame, "level")?,
            strings(frame, "beginning")?,
            strings(frame, "end")?,
            strings(frame, "mode")?,
        );
        let mut out: Vec<Instance> = Vec::new();
        for row in 0..levels.len() {
            let level = levels[row].clone().ok_or_else(|| root_refused("an instance has no level"))?;
            if !LEVELS.contains(&level.as_str()) {
                return Err(root_refused(format!("`{level}` is not a Frame")));
            }
            if out.iter().any(|i| i.level == level) {
                return Err(root_refused(format!("the Frame `{level}` is given twice")));
            }
            let instance = Instance {
                beginning: beginnings[row].clone().ok_or_else(|| root_refused(format!("`{level}` has no beginning")))?,
                end: ends[row].clone().ok_or_else(|| root_refused(format!("`{level}` has no end")))?,
                mode: modes[row].clone(),
                level,
            };
            if instance.level != "lf" && instance.mode.is_none() {
                return Err(root_refused(format!("`{}` is run but has no mode", instance.level)));
            }
            out.push(instance);
        }
        for required in ["bf", "mf"] {
            if !out.iter().any(|i| i.level == required) {
                return Err(root_refused(format!("the stage has no `{required}` instance")));
            }
        }
        Ok(out)
    }
}

impl ConceptPrint {
    pub fn to_frame(prints: &[ConceptPrint]) -> Result<GDSDataFrame, FrameError> {
        use crate::collections::dataframe::pl::{DataFrame, NamedFrom, Series};
        let column = |name: &str, values: Vec<Option<String>>| -> crate::collections::dataframe::pl::Column {
            Series::new(name.into(), values).into()
        };
        let frame = DataFrame::new(
            prints.len(),
            vec![
                column("level", prints.iter().map(|p| Some(p.level.clone())).collect()),
                column("concept", prints.iter().map(|p| Some(p.concept.clone())).collect()),
                column("fingerprint", prints.iter().map(|p| Some(p.fingerprint.clone())).collect()),
            ],
        )?;
        Ok(GDSDataFrame::new(frame))
    }

    pub fn from_frame(frame: &GDSDataFrame) -> Result<Vec<ConceptPrint>, FrameError> {
        print_schema().check(frame).map_err(|ground| FrameError::Schema {
            concept: "instance".to_string(),
            frame: "concepts".to_string(),
            ground,
        })?;
        let (levels, concepts, prints) = (
            strings(frame, "level")?,
            strings(frame, "concept")?,
            strings(frame, "fingerprint")?,
        );
        (0..levels.len())
            .map(|row| {
                let need = |value: &Option<String>, what: &str| {
                    value.clone().ok_or_else(|| root_refused(format!("a Component fingerprint has no {what}")))
                };
                Ok(ConceptPrint {
                    level: need(&levels[row], "level")?,
                    concept: need(&concepts[row], "concept")?,
                    fingerprint: need(&prints[row], "fingerprint")?,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tbl_def;

    fn two_columns() -> GDSDataFrame {
        tbl_def!((name: ["a", "b"]), (size: i64 => [1, 2])).expect("table")
    }

    #[test]
    fn named_object_frames_retain_baseframe_paths_when_other_frames_are_replaced() {
        use crate::collections::dataframe::{col, lit};
        use crate::collections::dataset::base_frame::kg::KnowledgeGraph;
        use crate::collections::dataset::dsl::functions::graph::{gql_col, matching, node};
        let nodes = tbl_def!((id:["a", "b"]), (size:i64 => [1, 2])).unwrap();
        let empty = KnowledgeGraph::empty().unwrap();
        let graph = KnowledgeGraph::new(nodes, empty.links().clone()).unwrap();
        let query = matching(node("n"), []).where_expr(gql_col("n", "size").gt(lit(1i64)));
        let query = crate::gql_return!(query; n.id as id, n.size as size);
        let base = Statement::new(query, graph.sources()).run_base(None, None).unwrap();
        let appearance = base.dataframe().clone();
        let plan = base.plan().to_bytes().unwrap();
        assert!(base.plan().kinds().contains(&"Filter"));
        let frames = ConceptFrames::new().with_base("selected", base).with("other", two_columns());
        let changed = frames.replacing("other", two_columns().with_columns(&[(col("size") * lit(2i64)).alias("size")]).unwrap());
        let retained = changed.base("selected").unwrap();
        assert_eq!(retained.plan().to_bytes().unwrap(), plan);
        assert_eq!(retained.path().collect().unwrap().fingerprint(), appearance.fingerprint());
        assert_eq!(frames.fingerprint(), ConceptFrames::new().with("selected", appearance).with("other", two_columns()).fingerprint());
    }

    #[test]
    fn a_closed_schema_refuses_a_missing_wrong_or_extra_column_with_its_ground() {
        let frame = two_columns();
        let exact = FrameSchema::closed("t", [("name", DataType::String), ("size", DataType::Int64)]);
        assert!(exact.check(&frame).is_ok());

        let missing = FrameSchema::closed("t", [("name", DataType::String), ("kind", DataType::String)]);
        assert_eq!(missing.check(&frame).unwrap_err(), "column `kind` is missing");

        let wrong = FrameSchema::closed("t", [("name", DataType::String), ("size", DataType::String)]);
        assert!(wrong.check(&frame).unwrap_err().contains("column `size` is i64"));

        let narrower = FrameSchema::closed("t", [("name", DataType::String)]);
        assert_eq!(
            narrower.check(&frame).unwrap_err(),
            "column `size` is not in the schema"
        );
        // An open schema tolerates the extra column but still requires the declared ones.
        assert!(FrameSchema::open("t", [("name", DataType::String)]).check(&frame).is_ok());
    }

    #[test]
    fn concept_frames_fingerprint_by_name_and_content_not_by_the_order_made() {
        let (a, b) = (two_columns(), two_columns().head(1));
        let one = ConceptFrames::new().with("x", a.clone()).with("y", b.clone());
        let other_order = ConceptFrames::new().with("y", b.clone()).with("x", a.clone());
        assert_eq!(one.fingerprint(), other_order.fingerprint());
        // A changed value, or a renamed frame, is another fingerprint.
        let changed = ConceptFrames::new().with("x", a.clone()).with("y", a.clone());
        assert_ne!(one.fingerprint(), changed.fingerprint());
        let renamed = ConceptFrames::new().with("x", a).with("z", b);
        assert_ne!(one.fingerprint(), renamed.fingerprint());
    }

    #[test]
    fn require_says_which_concept_and_which_frame() {
        let frames = ConceptFrames::new().with("x", two_columns());
        let schema = FrameSchema::closed("y", [("name", DataType::String)]);
        match frames.require("demo", &schema) {
            Err(FrameError::MissingFrame { concept, frame }) => {
                assert_eq!((concept.as_str(), frame.as_str()), ("demo", "y"))
            }
            other => panic!("expected a missing frame, got {other:?}"),
        }
        let schema = FrameSchema::closed("x", [("name", DataType::String)]);
        assert!(matches!(
            frames.require("demo", &schema),
            Err(FrameError::Schema { .. })
        ));
    }

    fn instance(level: &str, mode: Option<&str>) -> Instance {
        Instance {
            level: level.to_string(),
            beginning: "b".to_string(),
            end: "e".to_string(),
            mode: mode.map(str::to_string),
        }
    }

    #[test]
    fn a_stages_instances_round_trip_and_the_root_is_strict() {
        let stage = vec![instance("bf", Some("Fit")), instance("mf", Some("Fit")), instance("lf", None)];
        let frame = Instance::to_frame(&stage).expect("frame");
        assert_eq!(Instance::from_frame(&frame).expect("back"), stage);

        let refusal = |instances: &[Instance]| match Instance::from_frame(&Instance::to_frame(instances).unwrap()) {
            Err(FrameError::Refused { ground, .. }) => ground,
            other => panic!("expected a refusal, got {other:?}"),
        };
        assert!(refusal(&[instance("xx", Some("Fit"))]).contains("`xx` is not a Frame"));
        assert!(refusal(&[instance("bf", Some("Fit")), instance("bf", Some("Fit"))]).contains("given twice"));
        assert!(refusal(&[instance("bf", Some("Fit"))]).contains("no `mf` instance"));
        assert!(refusal(&[instance("bf", None), instance("mf", Some("Fit"))]).contains("has no mode"));
    }

    #[test]
    fn concept_prints_round_trip() {
        let prints = vec![
            ConceptPrint { level: "mf".to_string(), concept: "model".to_string(), fingerprint: "ab".to_string() },
            ConceptPrint { level: "lf".to_string(), concept: "corpus".to_string(), fingerprint: "cd".to_string() },
        ];
        let frame = ConceptPrint::to_frame(&prints).unwrap();
        assert_eq!(ConceptPrint::from_frame(&frame).unwrap(), prints);
        assert_eq!(ConceptPrint::from_frame(&ConceptPrint::to_frame(&[]).unwrap()).unwrap(), vec![]);
    }
}

/// Shared test support for the Concept drivers, so each is tested the same way.
#[cfg(test)]
pub(crate) mod testing {
    use super::*;

    /// A Component read back from its own frames: made, checked, rebuilt, and given the same fingerprint it had.
    pub fn round_trip<D: ConceptDriver>(concept: &D) -> D {
        let frames = concept.frames().expect("the Concept's frames");
        let back = D::from_frames(&frames).expect("read back");
        assert_eq!(
            back.fingerprint().expect("fingerprint"),
            concept.fingerprint().expect("fingerprint"),
            "a Concept read back keeps its fingerprint"
        );
        back
    }

    /// The ground of the refusal `frames` meet: they must be refused, by whichever fault.
    pub fn refusal<D: ConceptDriver>(frames: &ConceptFrames) -> String {
        match D::from_frames(frames) {
            Err(error) => error.ground(),
            Ok(_) => panic!("the frames were read, but they should be refused"),
        }
    }
}
