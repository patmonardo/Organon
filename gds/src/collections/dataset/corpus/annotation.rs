//! `Annotation` — the evidentiary `Feature` (R3 in the doctrine).
//!
//! See `gds/doc/SEMANTIC-DATASET.md` (seven-fold semantic support contract),
//! Root
//! Object **R3**, and the §"Four roles of a Feature" table. NLTK Ch11 is
//! the reference text for *why* annotation must carry provenance as part of
//! its identity rather than as metadata.
//!
//! An `Annotation` is **not a parallel concept to `Feature`**. It is a
//! `Feature` (R5) playing its **Annotation** role — the fourth of the four
//! Feature roles in the doctrine — with one additional commitment:
//!
//! - A *mandatory* provenance tuple
//!   `(layer, annotator, guideline_version, derivation)`.
//!
//! Provenance is part of the Annotation's identity. Two Annotations with
//! different annotators (or different guideline versions) are *different
//! Features*, even if they address the same Document path with the same
//! codomain. This is the contract that makes inter-annotator agreement
//! (κ, windowdiff) a first-class measurement on the `Corpus` (R7) rather
//! than on a downstream model.
//!
//! Position in the seven-fold support stack:
//!
//! Annotation lives on the **intensional** side as a Feature, but it
//! addresses a `Document` (extensional/evidentiary), and its presence on a
//! Document is what makes that Document's interpretation *witnessed*. It is
//! the bridge across the Document/Model meeting-point.
//!
//! Contract this module owes the kernel:
//!
//! - Provenance is *required*, not optional. An Annotation without
//!   provenance is a `Feature` in its Projection role, not an Annotation.
//! - Annotation equality reflects provenance. The kernel must not silently
//!   merge Annotations from different layers/annotators/guideline-versions.
//! - The `Corpus` (R7) groups Annotations by `(layer, guideline_version)`
//!   for agreement scoring; the layer dimension is part of the public API,
//!   not an implementation detail.
//!
use super::{Corpus, CorpusError};
use crate::collections::dataframe::pl::{NamedFrom, PlSmallStr, Series};
use crate::collections::dataframe::GDSFrameError;
use crate::collections::dataset::corpus::document::SpanUnit;
use crate::collections::dataset::feature::role::{
    FeatureDType, FeatureDescriptor, FeatureName, FeatureRole, Provenance,
};
use crate::collections::dataset::language::parse::ParseForest;
use crate::collections::dataset::language::parser::Parser;
use crate::collections::dataset::language::stem::Stem;
use crate::collections::dataset::language::stemmer::Stemmer;
use crate::collections::dataset::language::tag::Tag;
use crate::collections::dataset::language::tagger::Tagger;
use crate::collections::dataset::language::token::{Token, TokenSpan};
use crate::collections::dataset::language::tokenizer::Tokenizer;

/// A `FeatureDescriptor` constrained to its Annotation role.
///
/// `Annotation` is **not a parallel concept to `Feature`** — it is exactly
/// "Feature in its Annotation role" with the mandatory provenance tuple.
/// This wrapper exists for ergonomics and to make role-checking infallible.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Annotation {
    descriptor: FeatureDescriptor,
}

impl Annotation {
    pub fn new(name: impl Into<FeatureName>, dtype: FeatureDType, provenance: Provenance) -> Self {
        Self {
            descriptor: FeatureDescriptor::annotation(name, dtype, provenance),
        }
    }

    /// Try to view a generic `FeatureDescriptor` as an `Annotation`. Returns
    /// `None` if the descriptor's role is not `Annotation`.
    pub fn from_descriptor(descriptor: FeatureDescriptor) -> Option<Self> {
        if matches!(descriptor.role, FeatureRole::Annotation { .. }) {
            Some(Self { descriptor })
        } else {
            None
        }
    }

    pub fn descriptor(&self) -> &FeatureDescriptor {
        &self.descriptor
    }

    pub fn into_descriptor(self) -> FeatureDescriptor {
        self.descriptor
    }

    /// Provenance is part of the Annotation's identity (see doctrine §R3).
    pub fn provenance(&self) -> &Provenance {
        match &self.descriptor.role {
            FeatureRole::Annotation { provenance } => provenance,
            // Construction guarantees Annotation role.
            _ => unreachable!("Annotation invariant violated"),
        }
    }
}

/// An annotation on a document identified by its file ID, with a span, value,
/// and the provenance that makes the record evidentiary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnnotationRecord {
    pub document: String,
    pub span_start: u64,
    pub span_end: u64,
    pub span_unit: SpanUnit,
    pub value: String,
    pub layer: String,
    pub annotator: String,
    pub guideline_version: String,
    pub derivation: String,
}

impl AnnotationRecord {
    pub fn new(
        document: impl Into<String>,
        span_start: u64,
        span_end: u64,
        span_unit: SpanUnit,
        value: impl Into<String>,
        provenance: &Provenance,
    ) -> Self {
        Self {
            document: document.into(),
            span_start,
            span_end,
            span_unit,
            value: value.into(),
            layer: provenance.layer.clone(),
            annotator: provenance.annotator.clone(),
            guideline_version: provenance.guideline_version.clone(),
            derivation: provenance.derivation.clone(),
        }
    }
}

/// Language operations over the Corpus and the observations they record.
impl Corpus {
    /// Token counts per document, computed by whitespace splitting.
    pub fn token_counts(&self) -> Result<Series, GDSFrameError> {
        let df = self.dataset().table().dataframe();
        let series = df.column("text")?.as_materialized_series();

        let mut counts: Vec<i64> = Vec::with_capacity(series.len());
        for i in 0..series.len() {
            let av = series.get(i)?;
            let s = av.to_string();
            if s == "null" {
                counts.push(0);
            } else {
                counts.push(s.split_whitespace().count() as i64);
            }
        }

        Ok(Series::new(PlSmallStr::from_static("token_count"), counts))
    }

    /// Tokenize each document with a pluggable tokenizer.
    pub fn tokenize<T: Tokenizer>(&self, tokenizer: &T) -> Result<Vec<Vec<Token>>, GDSFrameError> {
        let texts = self.read_text_column()?;
        Ok(texts.into_iter().map(|t| tokenizer.tokenize(&t)).collect())
    }

    /// Stem each document using the provided tokenizer and stemmer.
    pub fn stem<T: Tokenizer, S: Stemmer>(
        &self,
        tokenizer: &T,
        stemmer: &S,
    ) -> Result<Vec<Vec<Stem>>, GDSFrameError> {
        let tokens = self.tokenize(tokenizer)?;
        Ok(tokens.iter().map(|doc| stemmer.stem_tokens(doc)).collect())
    }

    /// Parse each document using the provided tokenizer and parser.
    pub fn parse<T: Tokenizer, P: Parser>(
        &self,
        tokenizer: &T,
        parser: &P,
    ) -> Result<Vec<ParseForest>, GDSFrameError> {
        let tokens = self.tokenize(tokenizer)?;
        Ok(tokens.iter().map(|doc| parser.parse_tokens(doc)).collect())
    }

    /// Tag each document using the provided tokenizer and tagger.
    pub fn tag<T: Tokenizer, G: Tagger>(
        &self,
        tokenizer: &T,
        tagger: &G,
    ) -> Result<Vec<Vec<Tag>>, GDSFrameError> {
        let tokens = self.tokenize(tokenizer)?;
        Ok(tokens.iter().map(|doc| tagger.tag_tokens(doc)).collect())
    }

    /// Tokenize each document and append token observations to the annotation frame.
    pub fn annotate_tokens<T: Tokenizer>(
        &mut self,
        tokenizer: &T,
        provenance: &Provenance,
    ) -> Result<usize, CorpusError> {
        let hashes = self.document_keys()?;
        let tokens = self.tokenize(tokenizer)?;
        let mut records = Vec::new();

        for (document, doc_tokens) in hashes.iter().zip(tokens.iter()) {
            for token in doc_tokens {
                let span = token.span();
                records.push(AnnotationRecord::new(
                    document.clone(),
                    span.start() as u64,
                    span.end() as u64,
                    SpanUnit::Byte,
                    format!("{}:{}", token.kind().as_str(), token.text()),
                    provenance,
                ));
            }
        }

        self.extend_annotations(records)
    }

    /// Tag each document and append marks to the annotation frame.
    pub fn annotate_tags<T: Tokenizer, G: Tagger>(
        &mut self,
        tokenizer: &T,
        tagger: &G,
        provenance: &Provenance,
    ) -> Result<usize, CorpusError> {
        let hashes = self.document_keys()?;
        let tagged = self.tag(tokenizer, tagger)?;
        let mut records = Vec::new();

        for (document, doc_tags) in hashes.iter().zip(tagged.iter()) {
            for tag in doc_tags {
                let span = tag.span();
                records.push(AnnotationRecord::new(
                    document.clone(),
                    span.start() as u64,
                    span.end() as u64,
                    SpanUnit::Byte,
                    crate::collections::dataset::language::tag::tuple2str(
                        (tag.text(), Some(tag.tag())),
                        "/",
                    ),
                    provenance,
                ));
            }
        }

        self.extend_annotations(records)
    }

    /// Parse each document and append reflection structures to the annotation frame.
    pub fn annotate_parses<T: Tokenizer, P: Parser>(
        &mut self,
        tokenizer: &T,
        parser: &P,
        provenance: &Provenance,
    ) -> Result<usize, CorpusError> {
        let hashes = self.document_keys()?;
        let tokens = self.tokenize(tokenizer)?;
        let mut records = Vec::new();

        for (document, doc_tokens) in hashes.iter().zip(tokens.iter()) {
            let parses = parser.parse_tokens(doc_tokens);
            let fallback_span = span_from_tokens(doc_tokens);
            for parse in parses {
                let span = parse.span().or(fallback_span);
                let (start, end) = span
                    .map(|span| (span.start() as u64, span.end() as u64))
                    .unwrap_or((0, 0));
                records.push(AnnotationRecord::new(
                    document.clone(),
                    start,
                    end,
                    SpanUnit::Byte,
                    parse.tree().format_bracketed(),
                    provenance,
                ));
            }
        }

        self.extend_annotations(records)
    }
}

fn span_from_tokens(tokens: &[Token]) -> Option<TokenSpan> {
    let first = tokens.first()?;
    let last = tokens.last()?;
    Some(TokenSpan::new(first.span().start(), last.span().end()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p() -> Provenance {
        Provenance::new("ner", "alice", "v1.2", "manual")
    }

    #[test]
    fn annotation_carries_provenance_in_identity() {
        let a = Annotation::new("ner_tag", FeatureDType::String, p());
        assert_eq!(a.provenance().annotator, "alice");
        assert!(matches!(
            a.descriptor().role,
            FeatureRole::Annotation { .. }
        ));
    }

    #[test]
    fn from_descriptor_rejects_non_annotation_roles() {
        let proj = FeatureDescriptor::projection("token", FeatureDType::String);
        assert!(Annotation::from_descriptor(proj).is_none());
        let ann = FeatureDescriptor::annotation("x", FeatureDType::String, p());
        assert!(Annotation::from_descriptor(ann).is_some());
    }
}
