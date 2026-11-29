//! `Document` — the addressable meaning-bearer (R2 in the doctrine).
//!
//! See `gds/doc/SEMANTIC-DATASET.md` (seven-fold semantic support contract),
//! Root
//! Object **R2** and the §"Document / Model meeting-point" section. NLTK Ch11
//! is the reference text.
//!
//! A `Document` is a `Model` (R4) with two distinguishing commitments:
//!
//! 1. A distinguished Feature `source : Source` pinning it to an immutable
//!    `Source` (R1).
//! 2. *All* of its other Features are offset-indexed back into that Source —
//!    via a typed `Span` (char range, byte range, time range, page-box).
//!    Never a raw integer pair.
//!
//! Documents are addressable; their Features are *evidence*. A Document can
//! exist uninterpreted (raw spans over a Source with no further annotation)
//! and still be a well-formed kernel object.
//!
//! Position in the seven-fold support stack:
//!
//! Document is the **extensional/evidentiary** counterpart of `Model`. They
//! sit on opposite axes and meet at exactly one place: the Document side
//! reads its distinguished Feature as `source : Source`; the Model side
//! reads the same Feature as `evidence : Document`. Same Feature, two
//! readings. This is what lets `Token`, `Span`, `Tree`, `FeatStruct` cells
//! be both *a region of a Document* and *a Model in their own right*.
//!
//! Contract this module owes the kernel:
//!
//! - Every Document instance must carry a resolved `source : Source`
//!   reference; an "ungrounded Document" is a contradiction (use a `Model`).
//! - All Features on a Document must be expressible as offsets into its
//!   Source via a typed `Span` codomain.
//! - The Annotation Features (R3) attached to a Document carry the
//!   provenance tuple required by R3.
//!
use crate::collections::dataset::corpus::source::ContentHash;

/// The unit a `Span` is measured in. Documents declare which unit applies
/// to a given offset column; mixing units in one column is an error a later
/// phase will enforce.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpanUnit {
    Char,
    Byte,
    Token,
    Time,
    Page,
}

/// A typed offset range into a `Source`. Always carried with its `unit`;
/// raw integer pairs are deliberately not allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Span {
    pub start: u64,
    pub end: u64,
    pub unit: SpanUnit,
}

impl Span {
    pub fn new(start: u64, end: u64, unit: SpanUnit) -> Self {
        Self { start, end, unit }
    }

    pub fn len(&self) -> u64 {
        self.end.saturating_sub(self.start)
    }

    pub fn is_empty(&self) -> bool {
        self.end <= self.start
    }
}

/// A proposed section, identified by its extent within a Document occurrence.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DocumentSection {
    pub fileid: String,
    pub span: Span,
}

/// The evidence Corpus resolved for a section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SectionEvidence<'a> {
    pub source: ContentHash,
    pub text: &'a str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn span_arithmetic_is_saturating() {
        let s = Span::new(10, 25, SpanUnit::Char);
        assert_eq!(s.len(), 15);
        assert!(!s.is_empty());

        let degenerate = Span::new(40, 30, SpanUnit::Byte);
        assert_eq!(degenerate.len(), 0);
        assert!(degenerate.is_empty());
    }
}
