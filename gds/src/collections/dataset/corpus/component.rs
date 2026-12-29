//! Corpus is the LogicFrame Component that holds source evidence.
//!
//! - **Ingest:** pin text by content hash and identify each Document by its
//!   occurrence. Attach annotations with spans, layer, and provenance.
//! - **Stage handoff:** revise Corpus to follow the MetaFrame appearance while
//!   preserving document identity and text. Language can read the evidence,
//!   and [`super::layer`] judges annotation values under a Layer Form.
//! - **Object Frames:** [`super::frames`] defines the saved frames and
//!   reconstructs Corpus from them. The provenance module projects their
//!   evidence into the `provenance` and `layer_form` GQL views.

use std::collections::BTreeSet;
use std::fs::read_to_string;
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::collections::dataframe::pl::{NamedFrom, PlSmallStr, PolarsError, Series};

use crate::collections::dataframe::{col, lit, GDSFrameError};
use crate::collections::dataset::base_frame::BaseFrame;
use crate::collections::dataset::core::artifact::DatasetArtifactKind;
use crate::collections::dataset::core::dataset::Dataset;
use crate::collections::dataset::core::frame::FrameError;
use crate::collections::dataset::core::table::Rows;
use crate::collections::dataset::feature::role::Provenance;
use crate::collections::dataset::language::parse::ParseForest;
use crate::collections::dataset::language::parser::Parser;
use crate::collections::dataset::language::stem::Stem;
use crate::collections::dataset::language::stemmer::Stemmer;
use crate::collections::dataset::language::tag::Tag;
use crate::collections::dataset::language::tagger::Tagger;
use crate::collections::dataset::language::token::{Token, TokenSpan};
use crate::collections::dataset::language::tokenizer::Tokenizer;

use super::annotation::AnnotationRecord;
use super::document::{DocumentSection, SectionEvidence, Span, SpanUnit};
use super::frames::{
    annotation_table, document_table, source_table, text_dataset, ANNOTATION_COL_ANNOTATOR,
    ANNOTATION_COL_DOCUMENT, ANNOTATION_COL_GUIDELINE_VERSION, ANNOTATION_COL_LAYER,
    ANNOTATION_COL_VALUE, DOCUMENT_COL_FILEID, DOCUMENT_COL_SOURCE, SOURCE_COL_HASH,
};
use super::source::{ContentHash, Source};

/// What this body of knowledge is about. Its evidence can change across stages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusSpec {
    pub id: String,
    pub subject: String,
    pub scope: String,
}

impl CorpusSpec {
    pub fn new(id: impl Into<String>, subject: impl Into<String>, scope: impl Into<String>) -> Self {
        Self { id: id.into(), subject: subject.into(), scope: scope.into() }
    }
}

/// The evidence and working text held by the LogicFrame's Corpus Component.
#[derive(Debug, Clone)]
pub struct Corpus {
    spec: CorpusSpec,
    /// Content witnesses keyed by hash.
    sources: BaseFrame,
    /// Document occurrences keyed by `fileid`, each linked to a Source hash.
    documents: BaseFrame,
    /// Values and provenance attached to spans in a Document.
    annotations: BaseFrame,
    /// Full Document text keyed by `fileid`, plus columns realized by Features.
    /// MetaFrame reads this Dataset. [`Corpus::revise`] validates its returned
    /// appearance and keeps the Document frame aligned with it.
    dataset: Dataset,
}

/// Errors raised when constructing or querying a `Corpus`.
#[derive(Debug)]
pub enum CorpusError {
    /// A Polars-level error during a query (e.g. distinct-tuple read).
    Polars(PolarsError),
    /// A frame-level error during construction.
    Frame(GDSFrameError),
    ObjectFrame(FrameError),
    /// An I/O error while reading source text from disk.
    Io(std::io::Error),
    /// Two documents share a `fileid`; a Document is identified by its place.
    DuplicateFileId(String),
    /// A frame the operation needs lacks a column.
    MissingColumn(String),
    /// A required field in a Document record is null.
    NullDocumentField(String),
    /// A revision names a document the corpus does not have. A Plan can narrow
    /// the corpus; it cannot invent documents.
    UnknownDocument(String),
    /// A revision carries different text for a document. Text is the witness: an
    /// edit is a new Source, not a revision.
    TextChanged(String),
    /// A proposed containment link crosses Document occurrences.
    SectionDocumentMismatch { parent: String, section: String },
    /// A Document's source reference is absent from its Corpus.
    MissingSource(ContentHash),
    /// The section cannot be read as a nonempty range of its witness.
    InvalidSectionSpan(Span),
}

impl From<PolarsError> for CorpusError {
    fn from(e: PolarsError) -> Self {
        Self::Polars(e)
    }
}

impl From<GDSFrameError> for CorpusError {
    fn from(e: GDSFrameError) -> Self {
        Self::Frame(e)
    }
}

impl From<FrameError> for CorpusError {
    fn from(e: FrameError) -> Self {
        Self::ObjectFrame(e)
    }
}

impl From<std::io::Error> for CorpusError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

impl std::fmt::Display for CorpusError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Polars(e) => write!(f, "polars error: {e}"),
            Self::Frame(e) => write!(f, "frame error: {e}"),
            Self::ObjectFrame(e) => write!(f, "{e}"),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::DuplicateFileId(id) => write!(f, "duplicate document fileid `{id}`"),
            Self::MissingColumn(name) => write!(f, "missing column `{name}`"),
            Self::NullDocumentField(name) => write!(f, "null document field `{name}`"),
            Self::UnknownDocument(id) => {
                write!(
                    f,
                    "revision names unknown document `{id}`: the corpus horizon cannot grow"
                )
            }
            Self::TextChanged(id) => {
                write!(
                    f,
                    "revision changes the text of document `{id}`: text is the witness"
                )
            }
            Self::SectionDocumentMismatch { parent, section } => {
                write!(
                    f,
                    "document `{parent}` cannot contain a section of `{section}`"
                )
            }
            Self::MissingSource(hash) => write!(f, "missing source `{}`", hash.as_str()),
            Self::InvalidSectionSpan(span) => write!(f, "invalid section span {span:?}"),
        }
    }
}

impl std::error::Error for CorpusError {}

/// One annotator-effort identity within a `Corpus`. Rows that share the
/// `(layer, annotator, guideline_version)` tuple are observations of the
/// same annotation effort and form the natural grouping for inter-annotator
/// agreement scoring.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AnnotatorEffort {
    pub layer: String,
    pub annotator: String,
    pub guideline_version: String,
}

impl Corpus {
    pub fn with_spec(mut self, spec: CorpusSpec) -> Self {
        self.spec = spec;
        self
    }

    pub fn spec(&self) -> &CorpusSpec {
        &self.spec
    }

    // ---- Constructors -----------------------------------------------------

    /// Construct a corpus from in-memory strings. Each string is hashed,
    /// stored as a `Source` (deduplicated by hash), and seeded as a
    /// `Document` row with the `fileid` `doc/{index}`. The annotation index is
    /// empty.
    pub fn from_texts<T: AsRef<str>>(texts: &[T]) -> Result<Self, CorpusError> {
        let entries = texts
            .iter()
            .enumerate()
            .map(|(idx, text)| TextEntry {
                fileid: format!("doc/{idx}"),
                uri: format!("mem:///doc/{idx}"),
                text: text.as_ref().to_string(),
            })
            .collect();
        Self::from_text_payload(entries)
    }

    /// Read a single text file and create a corpus with one row, whose `fileid`
    /// is the file name.
    pub fn from_text_file(path: impl AsRef<Path>) -> Result<Self, CorpusError> {
        let path = path.as_ref();
        let fileid = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        Self::from_text_payload(vec![TextEntry {
            fileid,
            uri: format!("file://{}", path.display()),
            text: read_to_string(path)?,
        }])
    }

    /// Read multiple files and create a corpus with one row per file. Each
    /// `fileid` is the path as given.
    pub fn from_text_files(paths: &[impl AsRef<Path>]) -> Result<Self, CorpusError> {
        let entries = paths
            .iter()
            .map(|path| {
                let path = path.as_ref();
                Ok(TextEntry {
                    fileid: path.display().to_string(),
                    uri: format!("file://{}", path.display()),
                    text: read_to_string(path)?,
                })
            })
            .collect::<Result<Vec<_>, CorpusError>>()?;
        Self::from_text_payload(entries)
    }

    /// Read every `.txt` file under `root`, as an NLTK plaintext corpus does.
    /// A document's `fileid` is its path relative to `root` with `/` separators,
    /// and documents are ordered by `fileid`. Identical text in two files is two
    /// Documents over one Source.
    pub fn from_folder(root: impl AsRef<Path>) -> Result<Self, CorpusError> {
        let root = root.as_ref();
        let mut files = Vec::new();
        collect_text_files(root, root, &mut files)?;
        files.sort();
        let entries = files
            .into_iter()
            .map(|(fileid, path)| {
                Ok(TextEntry {
                    fileid,
                    uri: format!("file://{}", path.display()),
                    text: read_to_string(&path)?,
                })
            })
            .collect::<Result<Vec<_>, CorpusError>>()?;
        Self::from_text_payload(entries)
    }

    /// Assemble a `Corpus` directly from pre-built frames. The caller is
    /// responsible for cross-frame consistency (e.g. every document's
    /// `source` hash appears in `sources`).
    pub fn from_frames(
        spec: CorpusSpec,
        sources: BaseFrame,
        documents: BaseFrame,
        annotations: BaseFrame,
        dataset: Dataset,
    ) -> Self {
        Self {
            spec,
            sources,
            documents,
            annotations,
            dataset,
        }
    }

    fn from_text_payload(entries: Vec<TextEntry>) -> Result<Self, CorpusError> {
        // Hash, deduplicate sources, key each document by place, and build the
        // text frame in one pass.
        let mut seen_content: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut seen_fileids: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut source_rows = Vec::with_capacity(entries.len());
        let mut documents = Vec::with_capacity(entries.len());

        for entry in &entries {
            if !seen_fileids.insert(entry.fileid.clone()) {
                return Err(CorpusError::DuplicateFileId(entry.fileid.clone()));
            }
            let hash = sha256_hex(entry.text.as_bytes());
            documents.push((entry.fileid.clone(), ContentHash(hash.clone())));
            if seen_content.insert(hash.clone()) {
                source_rows.push(Source::new(
                    entry.uri.clone(),
                    hash,
                    "text/plain",
                    entry.text.len() as u64,
                ));
            }
        }

        let sources = source_table(source_rows)?;
        let documents = document_table(documents)?;
        let annotations = annotation_table(Vec::new())?;

        let dataset = text_dataset(entries.into_iter().map(|entry| (entry.fileid, entry.text)))?
            .with_artifact_kind(DatasetArtifactKind::Corpus);

        // A text collection starts with the supplied documents. Revision keeps
        // this identity even when a later stage selects only a subset.
        let spec = CorpusSpec::new(
            documents.node().fingerprint(),
            "Text documents",
            "All documents supplied at ingestion",
        );
        Ok(Self {
            spec,
            sources,
            documents,
            annotations,
            dataset,
        })
    }

    /// Turn the appearance of a MetaFrame stage back into a Corpus.
    ///
    /// The appearance is read as a narrowing of this corpus, by key: every row
    /// names a document by `fileid`, carries that document's own `text`, and
    /// appears once. The revision keeps its documents in the appearance's order,
    /// restricts the sources to the content those documents read, and drops the
    /// annotations of the documents that no longer appear. Its working dataset
    /// is the appearance itself, so columns Features added come with it, and it
    /// is aligned with the document frame by construction.
    ///
    /// A revision cannot widen the corpus horizon or alter its witnesses, so a
    /// row that names an unknown document, repeats one, or carries different
    /// text is refused.
    pub fn revise(&self, appearance: &Dataset) -> Result<Corpus, CorpusError> {
        let fileids = string_column(appearance, DOCUMENT_COL_FILEID)?;
        let texts = string_column(appearance, "text")?;

        let own_fileids = base_text(&self.documents, "documents", DOCUMENT_COL_FILEID)?;
        let own_hashes = self.document_hashes()?;
        let own_texts = string_column(&self.dataset, "text")?;
        let known: std::collections::HashMap<&str, (&str, &str)> = own_fileids
            .iter()
            .zip(own_hashes.iter().zip(own_texts.iter()))
            .map(|(id, (hash, text))| (id.as_str(), (hash.as_str(), text.as_str())))
            .collect();

        let mut kept = std::collections::HashSet::new();
        let mut entries = Vec::with_capacity(fileids.len());
        for (fileid, text) in fileids.iter().zip(texts.iter()) {
            let (hash, original) = known
                .get(fileid.as_str())
                .ok_or_else(|| CorpusError::UnknownDocument(fileid.clone()))?;
            if !kept.insert(fileid.as_str()) {
                return Err(CorpusError::DuplicateFileId(fileid.clone()));
            }
            if text != original {
                return Err(CorpusError::TextChanged(fileid.clone()));
            }
            entries.push((fileid.clone(), ContentHash((*hash).to_string())));
        }

        let kept_hashes: std::collections::HashSet<&str> =
            entries.iter().map(|(_, hash)| hash.0.as_str()).collect();
        let sources = self.sources.filter_text_rows(SOURCE_COL_HASH, |value| {
            value.is_some_and(|hash| kept_hashes.contains(hash))
        })?;
        let dropped: std::collections::HashSet<&str> = own_fileids
            .iter()
            .map(String::as_str)
            .filter(|id| !kept.contains(id))
            .collect();
        // Only the annotations of documents that left are dropped; anything else,
        // including a row that never matched a document, stays untouched.
        let annotations = self.annotations.filter_text_rows(ANNOTATION_COL_DOCUMENT, |value| {
            value.is_none_or(|document| !dropped.contains(document))
        })?;

        Ok(Corpus {
            spec: self.spec.clone(),
            sources,
            documents: document_table(entries)?,
            annotations,
            dataset: appearance
                .clone()
                .with_artifact_kind(DatasetArtifactKind::Corpus),
        })
    }

    /// Take up the appearance when it carries the Document key and witness.
    pub(crate) fn follow_appearance(self, appearance: &Dataset) -> Result<Self, CorpusError> {
        let columns = appearance.table().column_names();
        if columns.iter().any(|name| name == DOCUMENT_COL_FILEID)
            && columns.iter().any(|name| name == "text")
        {
            self.revise(appearance)
        } else {
            Ok(self)
        }
    }

    // ---- Frame accessors --------------------------------------------------

    pub fn sources(&self) -> &BaseFrame {
        &self.sources
    }

    pub fn documents(&self) -> &BaseFrame {
        &self.documents
    }

    pub fn annotations(&self) -> &BaseFrame {
        &self.annotations
    }

    /// Identity of the full working evidence submitted for planning.
    pub(crate) fn source_fingerprint(&self) -> String {
        self.dataset.table().fingerprint()
    }

    pub fn dataset(&self) -> &Dataset {
        &self.dataset
    }

    pub fn dataset_mut(&mut self) -> &mut Dataset {
        &mut self.dataset
    }

    pub fn into_dataset(self) -> Dataset {
        self.dataset
    }

    pub fn into_parts(self) -> (BaseFrame, BaseFrame, BaseFrame, Dataset) {
        (self.sources, self.documents, self.annotations, self.dataset)
    }

    // ---- Counts -----------------------------------------------------------

    /// Number of documents in the corpus.
    pub fn len(&self) -> usize {
        self.documents.row_count()
    }

    pub fn is_empty(&self) -> bool {
        self.documents.row_count() == 0
    }

    pub fn source_count(&self) -> usize {
        self.sources.row_count()
    }

    pub fn document_count(&self) -> usize {
        self.documents.row_count()
    }

    pub fn annotation_count(&self) -> usize {
        self.annotations.row_count()
    }

    // ---- Annotation grouping ---------------------------------------------

    /// Distinct annotator-effort tuples present in the annotation frame,
    /// returned as a sorted set so the result is order-stable.
    pub fn efforts(&self) -> Result<BTreeSet<AnnotatorEffort>, CorpusError> {
        if self.annotations.row_count() == 0 {
            return Ok(BTreeSet::new());
        }
        let layer = base_text(&self.annotations, "annotations", ANNOTATION_COL_LAYER)?;
        let annotator = base_text(&self.annotations, "annotations", ANNOTATION_COL_ANNOTATOR)?;
        let guideline = base_text(&self.annotations, "annotations", ANNOTATION_COL_GUIDELINE_VERSION)?;
        Ok(layer
            .into_iter()
            .zip(annotator.into_iter().zip(guideline))
            .map(|(layer, (annotator, guideline_version))| AnnotatorEffort {
                layer,
                annotator,
                guideline_version,
            })
            .collect())
    }

    /// The document keys and raw values recorded in an annotation layer.
    pub(crate) fn annotation_values(&self, layer: &str) -> Result<Vec<(String, String)>, CorpusError> {
        let annotations = self.annotations.filter(col(ANNOTATION_COL_LAYER).eq(lit(layer.to_owned())))?;
        let documents = base_text(&annotations, "annotations", ANNOTATION_COL_DOCUMENT)?;
        let values = base_text(&annotations, "annotations", ANNOTATION_COL_VALUE)?;
        Ok(documents.into_iter().zip(values).collect())
    }

    /// Each document's place and its witness: `fileid` to the content hash of its Source.
    pub fn document_witnesses(
        &self,
    ) -> Result<std::collections::BTreeMap<String, String>, CorpusError> {
        let fileids = self.document_keys()?;
        let hashes = self.document_hashes()?;
        Ok(fileids.into_iter().zip(hashes).collect())
    }

    /// Each document's place and its text, from the working Dataset.
    pub fn document_texts(&self) -> Result<Vec<(String, String)>, CorpusError> {
        let fileids = string_column(&self.dataset, DOCUMENT_COL_FILEID)?;
        let texts = string_column(&self.dataset, "text")?;
        Ok(fileids.into_iter().zip(texts).collect())
    }

    /// Judge a proposed Document–Section containment link and read its evidence.
    /// Byte spans use UTF-8 boundaries; character spans count Unicode scalar values.
    pub fn resolve_section(
        &self,
        parent: &str,
        section: &DocumentSection,
    ) -> Result<SectionEvidence<'_>, CorpusError> {
        if parent != section.fileid {
            return Err(CorpusError::SectionDocumentMismatch {
                parent: parent.to_owned(),
                section: section.fileid.clone(),
            });
        }

        let documents = Rows::of_base("corpus", "documents", &self.documents);
        let keys = documents.opt_text(DOCUMENT_COL_FILEID)?;
        let document_row = unique_key(keys.iter().map(Option::as_deref), parent)?;
        let source = documents.opt_text(DOCUMENT_COL_SOURCE)?
            .into_iter()
            .nth(document_row)
            .flatten()
            .map(ContentHash)
            .ok_or_else(|| CorpusError::NullDocumentField(DOCUMENT_COL_SOURCE.to_owned()))?;
        let hashes = Rows::of_base("corpus", "sources", &self.sources).opt_text(SOURCE_COL_HASH)?;
        if !hashes.into_iter().any(|hash| hash.as_deref() == Some(source.as_str())) {
            return Err(CorpusError::MissingSource(source));
        }

        let text_row = unique_document_row(&self.dataset, parent)?;
        let text = string_at(&self.dataset, "text", text_row)?;
        if sha256_hex(text.as_bytes()) != source.as_str() {
            return Err(CorpusError::TextChanged(parent.to_owned()));
        }
        let span = section.span;
        let text = section_text(text, span).ok_or(CorpusError::InvalidSectionSpan(span))?;
        Ok(SectionEvidence { source, text })
    }

    /// Distinct annotation layers present in the corpus.
    pub fn layers(&self) -> Result<BTreeSet<String>, CorpusError> {
        Ok(self.efforts()?.into_iter().map(|e| e.layer).collect())
    }

    /// Token counts per document, computed by whitespace splitting.
    pub fn token_counts(&self) -> Result<Series, GDSFrameError> {
        let df = self.dataset.table().dataframe();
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

    fn extend_annotations(&mut self, records: Vec<AnnotationRecord>) -> Result<usize, CorpusError> {
        let added = records.len();
        if added == 0 {
            return Ok(0);
        }

        let new_frame = annotation_table(records)?;
        self.annotations = self.annotations.append_rows(&new_frame)?;
        Ok(added)
    }

    /// The key each annotation anchors to: the document's `fileid`, or its
    /// content hash for a corpus assembled from frames that carry no `fileid`.
    fn document_keys(&self) -> Result<Vec<String>, CorpusError> {
        if self.documents.column_names().iter().any(|name| name == DOCUMENT_COL_FILEID) {
            Ok(base_text(&self.documents, "documents", DOCUMENT_COL_FILEID)?)
        } else {
            self.document_hashes()
        }
    }

    fn document_hashes(&self) -> Result<Vec<String>, CorpusError> {
        Ok(base_text(&self.documents, "documents", DOCUMENT_COL_SOURCE)?)
    }

    pub(super) fn read_text_column(&self) -> Result<Vec<String>, GDSFrameError> {
        let df = self.dataset.table().dataframe();
        // The strings themselves: `AnyValue`'s `Display` wraps a string in quotes, which made
        // every document one character longer than its text and shifted every span by one.
        let series = df.column("text")?.as_materialized_series();
        Ok(series
            .str()?
            .iter()
            .map(|value| value.unwrap_or_default().to_string())
            .collect())
    }
}

fn span_from_tokens(tokens: &[Token]) -> Option<TokenSpan> {
    let first = tokens.first()?;
    let last = tokens.last()?;
    Some(TokenSpan::new(first.span().start(), last.span().end()))
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(7 + digest.len() * 2);
    hex.push_str("sha256:");
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

/// One document on its way into a corpus: its place, where its text came from,
/// and the text itself.
struct TextEntry {
    fileid: String,
    uri: String,
    text: String,
}

fn collect_text_files(
    root: &Path,
    dir: &Path,
    out: &mut Vec<(String, std::path::PathBuf)>,
) -> Result<(), CorpusError> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_text_files(root, &path, out)?;
        } else if path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("txt"))
        {
            let relative = path.strip_prefix(root).unwrap_or(&path);
            let fileid = relative
                .components()
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            out.push((fileid, path));
        }
    }
    Ok(())
}

fn unique_document_row(dataset: &Dataset, fileid: &str) -> Result<usize, CorpusError> {
    let keys = dataset.table().dataframe().column(DOCUMENT_COL_FILEID)?.str()?;
    unique_key(keys.iter(), fileid)
}

fn unique_key<'a>(keys: impl Iterator<Item = Option<&'a str>>, fileid: &str) -> Result<usize, CorpusError> {
    let mut matches = keys
        .enumerate()
        .filter_map(|(row, key)| (key == Some(fileid)).then_some(row));
    let row = matches
        .next()
        .ok_or_else(|| CorpusError::UnknownDocument(fileid.to_owned()))?;
    if matches.next().is_some() {
        return Err(CorpusError::DuplicateFileId(fileid.to_owned()));
    }
    Ok(row)
}

fn string_at<'a>(
    dataset: &'a Dataset,
    column: &str,
    row: usize,
) -> Result<&'a str, CorpusError> {
    dataset
        .table()
        .dataframe()
        .column(column)?
        .str()?
        .get(row)
        .ok_or_else(|| CorpusError::NullDocumentField(column.to_owned()))
}

fn section_text(text: &str, span: Span) -> Option<&str> {
    if span.is_empty() {
        return None;
    }
    let start = usize::try_from(span.start).ok()?;
    let end = usize::try_from(span.end).ok()?;
    match span.unit {
        SpanUnit::Byte => text.get(start..end),
        SpanUnit::Char => {
            let mut boundaries = text
                .char_indices()
                .map(|(index, _)| index)
                .chain(std::iter::once(text.len()));
            let byte_start = boundaries.nth(start)?;
            let byte_end = boundaries.nth(end - start - 1)?;
            text.get(byte_start..byte_end)
        }
        _ => None,
    }
}

fn string_column(dataset: &Dataset, name: &str) -> Result<Vec<String>, CorpusError> {
    let column = dataset
        .table()
        .dataframe()
        .column(name)
        .map_err(|_| CorpusError::MissingColumn(name.to_string()))?;
    Ok(column
        .str()?
        .iter()
        .map(|value| value.unwrap_or("").to_string())
        .collect())
}

fn base_text(base: &BaseFrame, table: &str, column: &str) -> Result<Vec<String>, FrameError> {
    Ok(Rows::of_base("corpus", table, base)
        .opt_text(column)?
        .into_iter()
        .map(Option::unwrap_or_default)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::frames::{ANNOTATION_COL_SPAN_END, ANNOTATION_COL_SPAN_START};
    use crate::collections::dataset::core::table::Table;
    use crate::collections::dataset::language::parser::FlatParser;
    use crate::collections::dataset::language::tagger::DefaultTagger;
    use crate::collections::dataset::language::tokenizer::WhitespaceTokenizer;

    #[test]
    fn section_link_uses_document_identity_and_source_coordinates() {
        let text = "Rūpa. Nāma.";
        let corpus = Corpus::from_texts(&[text, text]).unwrap();
        let mut section = DocumentSection {
            fileid: "doc/0".into(),
            span: Span::new(6, 11, SpanUnit::Char),
        };

        assert_eq!(
            corpus.resolve_section("doc/0", &section).unwrap(),
            SectionEvidence {
                source: ContentHash(sha256_hex(text.as_bytes())),
                text: "Nāma.",
            }
        );
        assert!(matches!(
            corpus.resolve_section("doc/1", &section),
            Err(CorpusError::SectionDocumentMismatch { .. })
        ));

        section.span = Span::new(2, 5, SpanUnit::Byte);
        assert!(matches!(
            corpus.resolve_section("doc/0", &section),
            Err(CorpusError::InvalidSectionSpan(_))
        ));
    }
    fn provenance(layer: &str) -> Provenance {
        Provenance::new(layer, "dataset", "v1", "automatic")
    }

    #[test]
    fn token_spans_index_the_documents_own_text() {
        // `AnyValue`'s Display wrapped each text in quotes, so every span was shifted by one
        // and the first and last tokens carried a stray quote.
        let text = "the dog barks";
        let mut c = Corpus::from_texts(&[text]).expect("corpus");
        c.annotate_tokens(&WhitespaceTokenizer, &provenance("tokens"))
            .expect("annotated");

        let frame = c.annotations().dataframe();
        let start = frame.get_column(ANNOTATION_COL_SPAN_START).unwrap();
        let end = frame.get_column(ANNOTATION_COL_SPAN_END).unwrap();
        let value = frame.get_column(ANNOTATION_COL_VALUE).unwrap();
        let rows: Vec<(String, String)> = start
            .u64()
            .unwrap()
            .iter()
            .zip(end.u64().unwrap().iter())
            .zip(value.str().unwrap().iter())
            .map(|((start, end), value)| {
                let (start, end) = (start.unwrap() as usize, end.unwrap() as usize);
                (text[start..end].to_string(), value.unwrap().to_string())
            })
            .collect();
        assert_eq!(
            rows,
            [
                ("the".to_string(), "word:the".to_string()),
                ("dog".to_string(), "word:dog".to_string()),
                ("barks".to_string(), "word:barks".to_string())
            ]
        );
    }

    #[test]
    fn from_texts_builds_all_three_frames() {
        let c = Corpus::from_texts(&["alpha beta", "gamma"]).expect("corpus");
        assert_eq!(c.document_count(), 2);
        assert_eq!(c.source_count(), 2);
        assert_eq!(c.annotation_count(), 0);
        assert_eq!(c.len(), 2);
        assert!(c.efforts().unwrap().is_empty());
    }

    #[test]
    fn duplicate_texts_dedupe_in_source_pool() {
        let c = Corpus::from_texts(&["same", "same", "different"]).expect("corpus");
        assert_eq!(c.document_count(), 3);
        assert_eq!(c.source_count(), 2);
    }

    #[test]
    fn token_counts_match_whitespace_split() {
        let c = Corpus::from_texts(&["a b c", "x y"]).expect("corpus");
        let counts = c.token_counts().expect("token counts");
        assert_eq!(counts.len(), 2);
    }

    #[test]
    fn annotate_tokens_appends_observation_records() {
        let mut c = Corpus::from_texts(&["alpha beta"]).expect("corpus");
        let added = c
            .annotate_tokens(&WhitespaceTokenizer, &provenance("Observation"))
            .expect("annotation");

        assert_eq!(added, 2);
        assert_eq!(c.annotation_count(), 2);
        assert!(c.layers().unwrap().contains("Observation"));
    }

    #[test]
    fn annotate_tags_appends_mark_records() {
        let mut c = Corpus::from_texts(&["alpha beta"]).expect("corpus");
        let added = c
            .annotate_tags(
                &WhitespaceTokenizer,
                &DefaultTagger::new("NN"),
                &provenance("Mark"),
            )
            .expect("annotation");

        assert_eq!(added, 2);
        assert_eq!(c.annotation_count(), 2);
        assert!(c.layers().unwrap().contains("Mark"));
    }

    #[test]
    fn annotate_parses_appends_reflection_records() {
        let mut c = Corpus::from_texts(&["alpha beta"]).expect("corpus");
        let added = c
            .annotate_parses(&WhitespaceTokenizer, &FlatParser, &provenance("Reflection"))
            .expect("annotation");

        assert_eq!(added, 1);
        assert_eq!(c.annotation_count(), 1);
        assert!(c.layers().unwrap().contains("Reflection"));
    }

    fn fileids_of(corpus: &Corpus) -> Vec<String> {
        base_text(corpus.documents(), "documents", DOCUMENT_COL_FILEID).expect("fileids")
    }

    fn dataset_fileids_of(corpus: &Corpus) -> Vec<String> {
        string_column(corpus.dataset(), DOCUMENT_COL_FILEID).expect("dataset fileids")
    }

    /// A hand-built appearance: `(fileid, text)` rows.
    fn appearance(rows: &[(&str, &str)]) -> Dataset {
        text_dataset(rows.iter().copied()).expect("appearance")
    }

    fn folder(files: &[(&str, &str)]) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("gds-corpus-folder-{}", uuid::Uuid::new_v4()));
        for (relative, text) in files {
            let path = root.join(relative);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("dirs");
            std::fs::write(path, text).expect("file");
        }
        root
    }

    #[test]
    fn documents_are_keyed_by_fileid_and_the_text_dataset_carries_the_key() {
        let c = Corpus::from_texts(&["alpha beta", "gamma"]).expect("corpus");

        assert_eq!(fileids_of(&c), ["doc/0", "doc/1"]);
        assert_eq!(c.dataset().column_names(), ["fileid", "text"]);
        assert_eq!(dataset_fileids_of(&c), fileids_of(&c));
    }

    #[test]
    fn a_folder_is_a_corpus_and_identical_text_in_two_files_is_two_documents_over_one_source() {
        let root = folder(&[
            ("a.txt", "same words"),
            ("sub/b.txt", "same words"),
            ("sub/c.txt", "other words"),
            ("notes.md", "not a text file"),
        ]);

        let c = Corpus::from_folder(&root).expect("corpus");
        std::fs::remove_dir_all(&root).ok();

        assert_eq!(fileids_of(&c), ["a.txt", "sub/b.txt", "sub/c.txt"]);
        assert_eq!(c.document_count(), 3);
        // Place distinguishes the Documents; content is the Source's witness.
        assert_eq!(c.source_count(), 2);
    }

    #[test]
    fn a_repeated_fileid_is_refused() {
        let root = folder(&[("a.txt", "alpha")]);
        let path = root.join("a.txt");

        let error = Corpus::from_text_files(&[&path, &path]).expect_err("same place twice");
        std::fs::remove_dir_all(&root).ok();

        assert!(matches!(error, CorpusError::DuplicateFileId(_)));
    }

    #[test]
    fn annotations_anchor_on_the_fileid_so_identical_texts_stay_distinct() {
        let mut c = Corpus::from_texts(&["same", "same"]).expect("corpus");
        c.annotate_tokens(&WhitespaceTokenizer, &provenance("Observation"))
            .expect("annotation");

        let documents = base_text(c.annotations(), "annotations", ANNOTATION_COL_DOCUMENT)
            .expect("document column");

        assert_eq!(documents, ["doc/0", "doc/1"]);
    }

    #[test]
    fn a_metaframe_stage_revises_the_corpus_and_the_frames_stay_aligned() {
        use crate::collections::dataframe::{col, lit};
        use crate::collections::dataset::feature::Feature;
        use crate::collections::dataset::meta_frame::MetaFrame;
        use crate::collections::dataset::plan::prep::JudgmentInput;
        use crate::collections::dataset::model::{ModelId, ModelKind, ModelSpec, ModelView};
        use crate::collections::dataset::plan::{EvalMode, Plan, PlanEnv};

        let mut corpus =
            Corpus::from_texts(&["alpha", "beta gamma", "alpha", "delta epsilon zeta"])
                .expect("corpus");
        corpus
            .annotate_tokens(&WhitespaceTokenizer, &provenance("Observation"))
            .expect("annotation");
        assert_eq!(corpus.annotation_count(), 7);

        // The build request: a Feature measures each document, the Plan keeps the long ones.
        let chars = Feature::additive("chars",
            col("text").str().len_chars(),
        );
        let spec = ModelSpec {
            id: ModelId("model:length".to_string()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Tokens,
            output: ModelView::Features,
            description: None,
        };
        let plan = Plan::from_dataset(corpus.dataset().clone())
            .filter(col("chars").gt(lit(5_u32)))
            .select([col("fileid"), col("text"), col("chars")]);
        let expanded = MetaFrame::build(spec, None, vec![JudgmentInput::contingent(chars)], plan)
            .expect("MetaFrame")
            .materialize(&PlanEnv::new(), EvalMode::Fit)
            .expect("materialized");

        let revised = corpus
            .revise(expanded.appearance())
            .expect("revised corpus");

        // Every frame followed the same narrowing, by key.
        assert_eq!(fileids_of(&revised), ["doc/1", "doc/3"]);
        assert_eq!(dataset_fileids_of(&revised), ["doc/1", "doc/3"]);
        assert_eq!(revised.source_count(), 2);
        assert_eq!(revised.annotation_count(), 5);
        // The Feature's column came along in the working dataset.
        assert_eq!(
            revised.dataset().column_names(),
            ["fileid", "text", "chars"]
        );
        // And the NLP surface still reads the right documents.
        let tokens = revised.tokenize(&WhitespaceTokenizer).expect("tokens");
        assert_eq!(tokens[0].len(), 2);
        assert_eq!(tokens[1].len(), 3);
        // The original is untouched: a revision is a new Corpus.
        assert_eq!(corpus.document_count(), 4);
    }

    #[test]
    fn a_revision_follows_the_order_of_the_appearance() {
        let corpus = Corpus::from_texts(&["alpha", "beta gamma"]).expect("corpus");

        let revised = corpus
            .revise(&appearance(&[("doc/1", "beta gamma"), ("doc/0", "alpha")]))
            .expect("revised");

        assert_eq!(fileids_of(&revised), ["doc/1", "doc/0"]);
        assert_eq!(revised.tokenize(&WhitespaceTokenizer).unwrap()[0].len(), 2);
    }

    #[test]
    fn a_revision_cannot_widen_the_horizon_or_alter_the_witness() {
        let corpus = Corpus::from_texts(&["alpha", "beta"]).expect("corpus");

        assert!(matches!(
            corpus.revise(&appearance(&[("doc/9", "alpha")])),
            Err(CorpusError::UnknownDocument(id)) if id == "doc/9"
        ));
        assert!(matches!(
            corpus.revise(&appearance(&[("doc/0", "edited")])),
            Err(CorpusError::TextChanged(id)) if id == "doc/0"
        ));
        assert!(matches!(
            corpus.revise(&appearance(&[("doc/0", "alpha"), ("doc/0", "alpha")])),
            Err(CorpusError::DuplicateFileId(id)) if id == "doc/0"
        ));
    }

    #[test]
    fn a_revision_needs_the_key_and_the_text() {
        let corpus = Corpus::from_texts(&["alpha"]).expect("corpus");
        let no_key = Dataset::new(
            Table::new("corpus").text("text", ["alpha"]).build()
                .expect("frame"),
        );

        assert!(matches!(
            corpus.revise(&no_key),
            Err(CorpusError::MissingColumn(name)) if name == "fileid"
        ));
    }
}
