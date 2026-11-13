//! The Frame protocol: what a Frame is, and what a Concept must say to be part of one.
//!
//! A Frame (`bf`, `mf`, `lf`) is a Begin:End instance with a triad of Concepts. Each Concept contributes **named DataFrames** in
//! its own schema, and nothing else: no JSON, no text. This module is the common ground of the two tiers:
//!
//! - the **Idea root** (`base_frame/frame.rs`, `meta_frame/frame.rs`, `logic_frame/frame.rs`) is rigid: it chains instances by
//!   fingerprint, and asks each Concept for its frames;
//! - a **Concept** (a `frames.rs`) is more general: it implements [`ConceptDriver`], declares the schemas of the frames it owns,
//!   builds them from itself ([`ConceptDriver::to_frames`]) and rebuilds itself from them ([`ConceptDriver::from_frames`]).
//!
//! A malformed frame is **refused with a ground**, never repaired and never ignored: [`FrameError`] says which Concept, which frame,
//! and why. Reading back is checking, as a stored Form is re-pinned to its guideline when it is read.
//!
//! [`ConceptFrames::fingerprint`] is the Concept's content hash over its frames. The End of a Frame is composed from these.
//! The folder ([`crate::collections::dataset::core::folder`]) is a util beneath this protocol: it only places frames on disk.

use std::collections::BTreeSet;
use std::fmt;

use sha2::{Digest, Sha256};

use crate::collections::dataframe::pl::{DataType, PolarsError};
use crate::collections::dataframe::GDSDataFrame;

/// Why a Concept's frames could not be made, or could not be read back.
#[derive(Debug)]
pub enum FrameError {
    /// A frame the Concept needs is not there.
    MissingFrame { concept: String, frame: String },
    /// A frame is there but its columns are not the declared schema's.
    Schema {
        concept: String,
        frame: String,
        ground: String,
    },
    /// The frames have the right shape but say something the Concept refuses (a stored Form that no longer gives its pin, say).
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

impl From<PolarsError> for FrameError {
    fn from(error: PolarsError) -> Self {
        Self::Polars(error.to_string())
    }
}

/// The declared shape of one frame of a Concept: columns with dtypes. A closed schema allows no other columns; an open one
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
    Ok(series.str()?.into_iter().map(|v| v.map(str::to_string)).collect())
}

/// A `u64` column as optional values, in row order.
pub fn u64s(frame: &GDSDataFrame, column: &str) -> Result<Vec<Option<u64>>, FrameError> {
    let series = frame.get_column(column)?;
    Ok(series.u64()?.into_iter().collect())
}

/// An `i64` column as optional values, in row order.
pub fn i64s(frame: &GDSDataFrame, column: &str) -> Result<Vec<Option<i64>>, FrameError> {
    let series = frame.get_column(column)?;
    Ok(series.i64()?.into_iter().collect())
}

/// A boolean column as optional values, in row order.
pub fn bools(frame: &GDSDataFrame, column: &str) -> Result<Vec<Option<bool>>, FrameError> {
    let series = frame.get_column(column)?;
    Ok(series.bool()?.into_iter().collect())
}

/// What a Concept contributes to a Frame: its named DataFrames, in the order it made them.
#[derive(Debug, Clone, Default)]
pub struct ConceptFrames {
    frames: Vec<(String, GDSDataFrame)>,
}

impl ConceptFrames {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a frame. A name already present is replaced.
    pub fn with(mut self, name: impl Into<String>, frame: GDSDataFrame) -> Self {
        let name = name.into();
        self.frames.retain(|(existing, _)| *existing != name);
        self.frames.push((name, frame));
        self
    }

    pub fn get(&self, name: &str) -> Option<&GDSDataFrame> {
        self.frames
            .iter()
            .find(|(existing, _)| existing == name)
            .map(|(_, frame)| frame)
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.frames.iter().map(|(name, _)| name.as_str())
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &GDSDataFrame)> {
        self.frames.iter().map(|(name, frame)| (name.as_str(), frame))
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

    /// The Concept's content hash: SHA-256 over each frame's name and its own fingerprint, in name order, so it does not depend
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

/// A Concept that lives in a Frame. Implemented in the Concept's `frames.rs`.
///
/// `from_frames` must check before it trusts: it starts with [`ConceptDriver::check`], and refuses what the frames contradict.
pub trait ConceptDriver: Sized {
    /// The Concept's name: the folder its frames are written under.
    const CONCEPT: &'static str;

    /// The frames the Concept owns, with their schemas.
    fn schemas() -> Vec<FrameSchema>;

    /// The Concept as frames. They must satisfy [`ConceptDriver::schemas`].
    fn to_frames(&self) -> Result<ConceptFrames, FrameError>;

    /// The Concept from frames. Refuses a frame that is missing or malformed, and anything the frames contradict.
    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError>;

    /// Every declared frame is present and of its declared shape.
    fn check(frames: &ConceptFrames) -> Result<(), FrameError> {
        for schema in Self::schemas() {
            frames.require(Self::CONCEPT, &schema)?;
        }
        Ok(())
    }

    /// The Concept's content hash: that of its frames, which are checked as they are made.
    fn fingerprint(&self) -> Result<String, FrameError> {
        let frames = self.to_frames()?;
        Self::check(&frames)?;
        Ok(frames.fingerprint())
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
}
