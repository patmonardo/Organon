//! Corpus's Component driver for LogicFrame. Named BaseFrames carry its saved
//! evidence. FrameFolder persists their Node appearances. GQL delegates the
//! graph interpretation of that evidence to Corpus.
//!
//! A Corpus and the Forms of its annotation layers are represented by seven required
//! named BaseFrames in memory. Persistence saves their Node appearances.
//! Sources, documents, and annotations retain their BaseFrames through
//! reconstruction in memory. The text Dataset is still an appearance boundary.
//!
//! | frame | what it is |
//! |---|---|
//! | `corpus_spec` | required declaration of the whole Corpus: one `id`, `subject`, `scope` |
//! | `corpus_model`, `seed_nodes`, `seed_edges` | optional together, the lowered ModelSpec, force and typed Seed |
//! | `sources` | the Source pool: `uri`, `hash`, `media_type`, `len` |
//! | `documents` | the Documents: `source` (the content hash it is pinned to), `fileid`, and any Document Features |
//! | `annotations` | the annotation records: span, `value`, `layer`, `annotator`, `guideline_version`, `derivation` |
//! | `text` | the working text Dataset: `fileid`, `text`, and any Feature columns |
//! | `layer_forms` | one row per layer: `layer`, `licensed`, `reading` (`whole` or `after`), `separator`, `guideline_version` |
//! | `layer_tagsets` | each layer's tagset one `(layer, node, above)` row per edge or root |
//!
//! Reading back is checking. Each layer's Form is rebuilt from its tagset rows and **re-pinned**: the guideline recomputed from
//! the tagset must equal the one stored, so a tagset edited in the frame without its pin is refused (`GuidelineMismatch`), not trusted.
//! A tagset row for a layer that has no `layer_forms` row, or a layer given twice, is refused.
//!
//! [`ConceptFrames::fingerprint`] covers all saved frames, including the optional Model declaration.
//! [`crate::collections::dataset::language::module::CorpusSelection::fingerprint`] pins the Documents'
//! witnesses and the layers' guidelines as a base for Language modules.

use std::collections::BTreeMap;

use crate::collections::dataset::core::idea::{Moment, Triad};
use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::base_frame::BaseFrame;
use crate::collections::dataset::core::frame::{ConceptDriver, ConceptFrames, FrameError, FrameSchema};
use crate::collections::dataset::core::graph::Graph;
use crate::collections::dataset::core::table::Table;
use crate::collections::dataset::core::taxonomy::Taxonomy;
use crate::collections::dataset::feature::mediator::MediatorProvenance;
use crate::collections::dataset::feature::FeatStructFrames;
use crate::collections::dataset::model::ModelPrinciple;
use crate::collections::dataset::Dataset;

use super::{AnnotationRecord, ContentHash, Corpus, CorpusArtifact, LayerForm, LayerFormRecord, Source, SpanUnit, ValueReading};

const SPEC: &str = "corpus_spec";
const MODEL: &str = "corpus_model";
const SEED_NODES: &str = "seed_nodes";
const SEED_EDGES: &str = "seed_edges";
const SOURCES: &str = "sources";
const DOCUMENTS: &str = "documents";
const ANNOTATIONS: &str = "annotations";
const TEXT: &str = "text";
const LAYER_FORMS: &str = "layer_forms";
const LAYER_TAGSETS: &str = "layer_tagsets";

const READING_WHOLE: &str = "whole";
const READING_AFTER: &str = "after";

// Keep the public driver path for callers that import it through frames.
pub use super::component::CorpusFrames;

impl ConceptDriver for CorpusFrames {
    const COMPONENT: &'static str = "corpus";
    const MOMENTS: Option<Triad<Moment>> = Some(Triad {
        a: Moment::new(
            "Which marks does the LayerForm license for these documents?",
            &[SPEC, SOURCES, DOCUMENTS, LAYER_FORMS, LAYER_TAGSETS],
        ),
        u: Moment::new(
            "Which annotations on these spans conform to the LayerForm?",
            &[TEXT, ANNOTATIONS, LAYER_FORMS, LAYER_TAGSETS],
        ),
        m: Moment::new(
            "Which broader sorts do the accepted annotations witness?",
            &[ANNOTATIONS, LAYER_FORMS, LAYER_TAGSETS],
        ),
    });
    const SPEC_TABLE: Option<&'static str> = Some(SPEC);

    fn schemas() -> Vec<FrameSchema> {
        let text = || DataType::String;
        vec![
            FrameSchema::closed(SPEC, ["id", "subject", "scope"].map(|key| (key, text()))),
            FrameSchema::open(
                SOURCES,
                [
                    (SOURCE_COL_URI, text()),
                    (SOURCE_COL_HASH, text()),
                    (SOURCE_COL_MEDIA_TYPE, text()),
                    (SOURCE_COL_LEN, DataType::UInt64),
                ],
            ),
            FrameSchema::open(DOCUMENTS, [(DOCUMENT_COL_SOURCE, text())]),
            FrameSchema::open(
                ANNOTATIONS,
                [
                    (ANNOTATION_COL_DOCUMENT, text()),
                    (ANNOTATION_COL_SPAN_START, DataType::UInt64),
                    (ANNOTATION_COL_SPAN_END, DataType::UInt64),
                    (ANNOTATION_COL_SPAN_UNIT, text()),
                    (ANNOTATION_COL_VALUE, text()),
                    (ANNOTATION_COL_LAYER, text()),
                    (ANNOTATION_COL_ANNOTATOR, text()),
                    (ANNOTATION_COL_GUIDELINE_VERSION, text()),
                    (ANNOTATION_COL_DERIVATION, text()),
                ],
            ),
            FrameSchema::open(TEXT, [(DOCUMENT_COL_FILEID, text()), ("text", text())]),
            FrameSchema::closed(
                LAYER_FORMS,
                [
                    ("layer", text()),
                    ("licensed", text()),
                    ("reading", text()),
                    ("separator", text()),
                    ("guideline_version", text()),
                ],
            ),
            FrameSchema::closed(
                LAYER_TAGSETS,
                [("layer", text()), ("node", text()), ("above", text())],
            ),
        ]
    }

    fn optional_schemas() -> Vec<FrameSchema> {
        let mut schemas = vec![FrameSchema::closed(
            MODEL,
            ["id", "kind", "input", "output", "description", "force"].map(|name| (name, DataType::String)),
        )];
        schemas.extend(FeatStructFrames::schemas(SEED_NODES, SEED_EDGES));
        schemas
    }

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        let c = Self::COMPONENT;
        let mut records: Vec<LayerFormRecord> = self
            .layers
            .iter()
            .map(LayerForm::to_record)
            .collect::<Result<_, _>>()
            .map_err(|e| refused(e.to_string()))?;
        records.sort_by(|a, b| a.layer.cmp(&b.layer));

        let mut separator = Vec::with_capacity(records.len());
        let (mut tag_layer, mut tag_node, mut tag_above) = (Vec::new(), Vec::new(), Vec::new());
        for record in &records {
            separator.push(match record.reading {
                ValueReading::Whole => None,
                ValueReading::After(c) => Some(c.to_string()),
            });
            let (nodes, aboves) = record.taxonomy.dag().edge_columns();
            for (node, above) in nodes.into_iter().zip(aboves) {
                tag_layer.push(record.layer.clone());
                tag_node.push(node);
                tag_above.push(above);
            }
        }
        let reading = records.iter().zip(&separator).map(|(_, sep)| {
            if sep.is_some() { READING_AFTER } else { READING_WHOLE }
        });

        let spec = self.corpus.spec();
        let frames = ConceptFrames::new()
            .with(SPEC, Table::new(c)
                .text("id", [&spec.id])
                .text("subject", [&spec.subject])
                .text("scope", [&spec.scope])
                .build()?)
            .with_base(SOURCES, self.corpus.sources().clone())
            .with_base(DOCUMENTS, self.corpus.documents().clone())
            .with_base(ANNOTATIONS, self.corpus.annotations().clone())
            .with_base(TEXT, BaseFrame::of(self.corpus.dataset().table().clone()))
            .with_base(
                LAYER_FORMS,
                Table::new(c)
                    .text("layer", records.iter().map(|r| r.layer.clone()))
                    .text("licensed", records.iter().map(|r| r.licensed.clone()))
                    .text("reading", reading)
                    .opt_text("separator", separator.clone())
                    .text("guideline_version", records.iter().map(|r| r.guideline_version.clone()))
                    .build_base()?,
            )
            .with_base(
                LAYER_TAGSETS,
                Table::new(c)
                    .text("layer", tag_layer)
                    .text("node", tag_node)
                    .opt_text("above", tag_above)
                    .build_base()?,
            );
        let Some(principle) = spec.principle() else {
            return Ok(frames);
        };
        let (nodes, edges) = FeatStructFrames::from_structs([
            (principle.spec.id.0.as_str(), &principle.seed),
        ]).to_bases()?;
        Ok(frames
            .with_base(MODEL, principle.header(c)?)
            .with_base(SEED_NODES, nodes)
            .with_base(SEED_EDGES, edges))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let c = Self::COMPONENT;
        let base = |name: &str| frames.base(name).expect("checked").clone();
        let row = frames.rows(c, SPEC)?;
        row.one()?;
        let field = |name: &str| {
            let value = row.text(name)?.remove(0);
            if value.trim().is_empty() {
                return Err(refused(format!("empty CorpusSpec {name}")));
            }
            Ok(value)
        };
        let mut spec = super::CorpusSpec::new(field("id")?, field("subject")?, field("scope")?);
        if [MODEL, SEED_NODES, SEED_EDGES].iter().any(|name| frames.get(name).is_some()) {
            let seeds = FeatStructFrames::read_named(frames, c, SEED_NODES, SEED_EDGES)?;
            if seeds.featstruct_ids() != [spec.subject.as_str()] {
                return Err(refused("expected one Seed for the declared Model"));
            }
            let seed = seeds.get(&spec.subject).map_err(refused)?
                .ok_or_else(|| refused("missing Model Seed"))?;
            let principle = ModelPrinciple::read_header(frames.rows(c, MODEL)?, seed)?;
            let lowered = super::CorpusSpec::lowered(spec.id.clone(), principle);
            if lowered.subject != spec.subject || lowered.scope != spec.scope {
                return Err(refused("CorpusSpec does not match its stored Model declaration"));
            }
            spec = lowered;
        }
        let corpus = Corpus::from_frames(
            spec,
            base(SOURCES),
            base(DOCUMENTS),
            base(ANNOTATIONS),
            Dataset::new(base(TEXT).into_dataframe()),
        );

        // The tagset rows, grouped by layer.
        let tagsets = frames.rows(c, LAYER_TAGSETS)?;
        let mut by_layer: BTreeMap<String, (Vec<String>, Vec<Option<String>>)> = BTreeMap::new();
        for ((layer, node), above) in tagsets
            .text("layer")?
            .into_iter()
            .zip(tagsets.text("node")?)
            .zip(tagsets.opt_text("above")?)
        {
            let entry = by_layer.entry(layer).or_default();
            entry.0.push(node);
            entry.1.push(above);
        }

        // One Form per `layer_forms` row, its tagset rebuilt and re-pinned.
        let forms = frames.rows(c, LAYER_FORMS)?;
        let layer = forms.distinct("layer")?;
        let (licensed, reading) = (forms.text("licensed")?, forms.text("reading")?);
        let (separator, guideline) = (forms.opt_text("separator")?, forms.text("guideline_version")?);
        let mut layers = Vec::with_capacity(layer.len());
        for (row, name) in layer.iter().enumerate() {
            let reading = match (reading[row].as_str(), separator[row].as_deref()) {
                (READING_WHOLE, None) => ValueReading::Whole,
                (READING_AFTER, Some(sep)) if sep.chars().count() == 1 => {
                    ValueReading::After(sep.chars().next().expect("one character"))
                }
                (other, sep) => {
                    return Err(refused(format!(
                        "layer `{name}`: reading `{other}` with separator {sep:?} is not `whole` (no separator) or `after` (one character)"
                    )))
                }
            };
            let (nodes, aboves) = by_layer
                .remove(name)
                .ok_or_else(|| refused(format!("layer `{name}` has no tagset rows in `{LAYER_TAGSETS}`")))?;
            let hierarchy = Graph::from_edge_rows(nodes.into_iter().zip(aboves))
                .map_err(|e| refused(format!("layer `{name}`: {e}")))?;
            let taxonomy = Taxonomy::from_dag(hierarchy)
                .map_err(|e| refused(format!("layer `{name}`: {e}")))?;
            layers.push(
                LayerForm::from_record(LayerFormRecord {
                    layer: name.clone(),
                    licensed: licensed[row].clone(),
                    reading,
                    taxonomy,
                    guideline_version: guideline[row].clone(),
                })
                .map_err(|e| refused(e.to_string()))?,
            );
        }
        if let Some(orphan) = by_layer.keys().next() {
            return Err(refused(format!(
                "`{LAYER_TAGSETS}` has rows for layer `{orphan}`, which `{LAYER_FORMS}` does not declare"
            )));
        }
        Ok(Self { corpus, layers })
    }

    fn graph_sources(
        frames: &ConceptFrames,
        view: &str,
    ) -> Result<crate::collections::dataset::base_frame::graph_source::GraphSources, FrameError>
    {
        let include_forms = match view {
            "provenance" => false,
            "layer_form" => true,
            _ => return Err(refused(format!("unknown graph view `{view}`"))),
        };
        let component = Self::from_frames(frames)?;
        component.corpus.provenance_sources(&component.layers, include_forms)
    }
}

fn refused(ground: impl Into<String>) -> FrameError {
    FrameError::refused(CorpusFrames::COMPONENT, ground)
}

/// Build the working text Dataset with one row per Document occurrence.
pub(super) fn text_dataset(
    entries: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
) -> Result<Dataset, FrameError> {
    let (fileids, texts): (Vec<_>, Vec<_>) = entries.into_iter().unzip();
    Table::new(CorpusFrames::COMPONENT)
        .text(DOCUMENT_COL_FILEID, fileids)
        .text("text", texts)
        .build()
        .map(Dataset::new)
}

/// Source table columns.
pub const SOURCE_COL_URI: &str = "uri";
pub const SOURCE_COL_HASH: &str = "hash";
pub const SOURCE_COL_MEDIA_TYPE: &str = "media_type";
pub const SOURCE_COL_LEN: &str = "len";

pub(super) fn source_table<I>(rows: I) -> Result<BaseFrame, FrameError>
where
    I: IntoIterator<Item = Source>,
{
    let mut uris = Vec::new();
    let mut hashes = Vec::new();
    let mut mimes = Vec::new();
    let mut lens = Vec::<u64>::new();
    for row in rows {
        uris.push(row.uri);
        hashes.push(row.hash.0);
        mimes.push(row.media_type.0);
        lens.push(row.len);
    }
    Table::new("corpus")
        .text(SOURCE_COL_URI, uris)
        .text(SOURCE_COL_HASH, hashes)
        .text(SOURCE_COL_MEDIA_TYPE, mimes)
        .u64(SOURCE_COL_LEN, lens)
        .build_base()
}

/// The distinguished Feature `source : Source` — required on every
/// document row. Stored as the source's `ContentHash` string.
pub const DOCUMENT_COL_SOURCE: &str = "source";

/// The Document's identity by place: its path relative to the corpus root, as
/// an NLTK `fileid`. Distinct from `source`, the content hash that is the
/// witness identity of its [`Source`](crate::collections::dataset::corpus::source::Source):
/// two files with identical text are two Documents over one Source.
pub const DOCUMENT_COL_FILEID: &str = "fileid";

pub(super) fn document_table<I>(entries: I) -> Result<BaseFrame, FrameError>
where
    I: IntoIterator<Item = (String, ContentHash)>,
{
    let (fileids, hashes): (Vec<String>, Vec<String>) = entries
        .into_iter()
        .map(|(fileid, hash)| (fileid, hash.0))
        .unzip();
    Table::new("corpus")
        .text(DOCUMENT_COL_FILEID, fileids)
        .text(DOCUMENT_COL_SOURCE, hashes)
        .build_base()
}

fn span_unit_str(unit: SpanUnit) -> &'static str {
    match unit {
        SpanUnit::Char => "char",
        SpanUnit::Byte => "byte",
        SpanUnit::Token => "token",
        SpanUnit::Time => "time",
        SpanUnit::Page => "page",
    }
}

/// Annotation table columns.
pub const ANNOTATION_COL_DOCUMENT: &str = "document";
pub const ANNOTATION_COL_SPAN_START: &str = "span_start";
pub const ANNOTATION_COL_SPAN_END: &str = "span_end";
pub const ANNOTATION_COL_SPAN_UNIT: &str = "span_unit";
pub const ANNOTATION_COL_VALUE: &str = "value";
pub const ANNOTATION_COL_LAYER: &str = "layer";
pub const ANNOTATION_COL_ANNOTATOR: &str = "annotator";
pub const ANNOTATION_COL_GUIDELINE_VERSION: &str = "guideline_version";
pub const ANNOTATION_COL_DERIVATION: &str = "derivation";

/// Frame-level access object for annotation records.
///
pub(super) fn annotation_table<I>(records: I) -> Result<BaseFrame, FrameError>
where
    I: IntoIterator<Item = AnnotationRecord>,
{
    let mut document = Vec::<String>::new();
    let mut span_start = Vec::<u64>::new();
    let mut span_end = Vec::<u64>::new();
    let mut span_unit = Vec::<String>::new();
    let mut value = Vec::<String>::new();
    let mut layer = Vec::<String>::new();
    let mut annotator = Vec::<String>::new();
    let mut guideline_version = Vec::<String>::new();
    let mut derivation = Vec::<String>::new();

    for r in records {
        document.push(r.document);
        span_start.push(r.span_start);
        span_end.push(r.span_end);
        span_unit.push(span_unit_str(r.span_unit).to_owned());
        value.push(r.value);
        layer.push(r.layer);
        annotator.push(r.annotator);
        guideline_version.push(r.guideline_version);
        derivation.push(r.derivation);
    }

    Table::new("corpus")
        .text(ANNOTATION_COL_DOCUMENT, document)
        .u64(ANNOTATION_COL_SPAN_START, span_start)
        .u64(ANNOTATION_COL_SPAN_END, span_end)
        .text(ANNOTATION_COL_SPAN_UNIT, span_unit)
        .text(ANNOTATION_COL_VALUE, value)
        .text(ANNOTATION_COL_LAYER, layer)
        .text(ANNOTATION_COL_ANNOTATOR, annotator)
        .text(ANNOTATION_COL_GUIDELINE_VERSION, guideline_version)
        .text(ANNOTATION_COL_DERIVATION, derivation)
        .build_base()
}

pub const CORPUS_ARTIFACT_COL_ID: &str = "artifact_id";
pub const CORPUS_ARTIFACT_COL_KIND: &str = "artifact_kind";
pub const CORPUS_ARTIFACT_COL_LABEL: &str = "label";
pub const CORPUS_ARTIFACT_COL_PROVENANCE: &str = "provenance";
pub const CORPUS_ARTIFACT_COL_PROVENANCE_COUNT: &str = "provenance_count";

pub fn artifact_table<I>(artifacts: I) -> Result<BaseFrame, FrameError>
where
    I: IntoIterator<Item = CorpusArtifact>,
{
    let mut ids = Vec::<String>::new();
    let mut kinds = Vec::<String>::new();
    let mut labels = Vec::<String>::new();
    let mut provenance = Vec::<String>::new();
    let mut provenance_count = Vec::<u32>::new();

    for artifact in artifacts {
        ids.push(artifact.id().as_str().to_owned());
        kinds.push(artifact.kind().as_str().to_owned());
        labels.push(artifact.label().to_owned());
        provenance.push(encode_provenance(artifact.provenance()));
        provenance_count.push(artifact.provenance().len() as u32);
    }

    Table::new("corpus")
        .text(CORPUS_ARTIFACT_COL_ID, ids)
        .text(CORPUS_ARTIFACT_COL_KIND, kinds)
        .text(CORPUS_ARTIFACT_COL_LABEL, labels)
        .text(CORPUS_ARTIFACT_COL_PROVENANCE, provenance)
        .u32(CORPUS_ARTIFACT_COL_PROVENANCE_COUNT, provenance_count)
        .build_base()
}

fn encode_provenance(values: &[MediatorProvenance]) -> String {
    values
        .iter()
        .map(|value| {
            format!(
                "{}:{}:{}:{}:{}:{}",
                value.mediator_id().kind().as_str(),
                value.mediator_id().value(),
                value
                    .artifact_kind()
                    .map(|k| k.as_str())
                    .unwrap_or("unspecified"),
                value.layer(),
                value.version(),
                value.derivation(),
            )
        })
        .collect::<Vec<_>>()
        .join("|")
}

#[cfg(test)]
mod table_tests {
    use super::*;
    use crate::collections::dataset::corpus::CorpusArtifactKind;

    #[test]
    fn corpus_artifact_frame_builds_from_artifacts() {
        let artifact = CorpusArtifact::from_model(
            "corpus:selection:1",
            CorpusArtifactKind::Selection,
            "selected examples",
            "model:reader",
            "test",
            "fixture",
        );

        let frame = artifact_table(vec![artifact]).expect("frame");
        assert_eq!(frame.row_count(), 1);
        assert!(frame
            .column_names()
            .iter()
            .any(|name| name == CORPUS_ARTIFACT_COL_PROVENANCE));
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::collections::dataframe::{col, lit, when};
    use crate::collections::dataset::core::frame::testing::{refusal, round_trip};
    use crate::collections::dataset::language::tagger::LookupTagger;
    use crate::collections::dataset::language::tokenizer::WhitespaceTokenizer;

    fn s(text: &str) -> String {
        text.to_string()
    }

    fn tagset() -> Taxonomy {
        Taxonomy::from_edges(
            [("N", "word"), ("V", "word"), ("NN", "N"), ("VBZ", "V"), ("DT", "word")]
                .map(|(a, b)| (s(a), s(b))),
        )
        .expect("tagset")
    }

    fn legacy_document_table<I>(hashes: I) -> Result<BaseFrame, FrameError>
    where
        I: IntoIterator<Item = ContentHash>,
    {
        let strs: Vec<String> = hashes.into_iter().map(|h| h.0).collect();
        Table::new("corpus")
            .text(DOCUMENT_COL_SOURCE, strs)
            .build_base()
    }

    fn tagged() -> CorpusFrames {
        let form = LayerForm::new("pos", tagset(), "word")
            .expect("form")
            .with_reading(ValueReading::After('/'));
        let mut corpus = Corpus::from_texts(&["the dog barks", "a cat purrs"]).expect("corpus");
        let tagger = LookupTagger::new(HashMap::from([
            (s("the"), s("DT")),
            (s("a"), s("DT")),
            (s("dog"), s("NN")),
            (s("cat"), s("NN")),
            (s("barks"), s("VBZ")),
        ]));
        corpus
            .annotate_tags(
                &WhitespaceTokenizer,
                &tagger,
                &form.provenance("lookup", "dictionary").expect("provenance"),
            )
            .expect("annotated");
        CorpusFrames::new(corpus, vec![form])
    }

    #[test]
    fn provenance_view_queries_annotations_and_their_document_witnesses() {
        use crate::collections::dataset::dsl::functions::graph::{
            gql_col, matching, node, outgoing,
        };
        let before = tagged();
        let frames = before.frames().unwrap();
        let fingerprint = frames.fingerprint();
        let graph = CorpusFrames::graph_sources(&frames, "provenance")
            .unwrap()
            .collect_graph()
            .unwrap();
        assert_eq!(graph.nodes().row_count(), 12); // Corpus, 2 Sources, 2 Documents, 6 Annotations, Layer.
        let query = crate::gql_return!(matching(node("d").with_label("Document"), [
            outgoing("r", node("a").with_label("Annotation")).with_type("HAS_ANNOTATION"),
        ]).where_expr(gql_col("a", "value").eq(lit("dog/NN")));
            d.fileid as fileid, d.hash as witness, a.value as value, a.annotator as annotator);
        let result = frames
            .query::<CorpusFrames>("provenance", query.clone(), None)
            .unwrap();
        let rows = crate::collections::dataset::core::table::Rows::of(
            "corpus",
            "result",
            result.dataframe(),
        );
        assert_eq!(rows.text("fileid").unwrap(), ["doc/0"]);
        assert_eq!(rows.text("value").unwrap(), ["dog/NN"]);
        assert_eq!(rows.text("annotator").unwrap(), ["lookup"]);
        assert_eq!(frames.fingerprint(), fingerprint);
        assert_eq!(
            CorpusFrames::from_frames(&frames).unwrap().layers,
            before.layers
        );
        assert!(frames
            .query::<CorpusFrames>("unknown", query.clone(), None)
            .is_err());
        let tampered = frames.replacing(
            LAYER_FORMS,
            frames
                .get(LAYER_FORMS)
                .unwrap()
                .with_columns(&[lit("wrong pin").alias("guideline_version")])
                .unwrap(),
        );
        assert!(tampered
            .query::<CorpusFrames>("provenance", query, None)
            .is_err());
    }

    #[test]
    fn layer_form_view_preserves_an_annotation_whose_reading_has_no_sort_node() {
        use crate::collections::dataset::dsl::functions::graph::{matching, node};

        let frames = tagged().frames().unwrap();
        let annotations = frames.get(ANNOTATIONS).unwrap();
        let frames = frames.replacing(
            ANNOTATIONS,
            annotations
                .with_columns(&[when(col("value").eq(lit("dog/NN")))
                    .then(lit("dog/UNLISTED"))
                    .otherwise(col("value"))
                    .alias("value")])
                .unwrap(),
        );
        let graph = CorpusFrames::graph_sources(&frames, "layer_form")
            .unwrap()
            .collect_graph()
            .unwrap();
        let unknown = graph
            .nodes()
            .filter(col("value").eq(lit("dog/UNLISTED")))
            .unwrap();
        assert_eq!(unknown.row_count(), 1);
        let id = unknown.dataframe().column("id").unwrap().str().unwrap().get(0).unwrap();
        let links = graph
            .links()
            .filter(col("kind").eq(lit("READS_AS")).and(col("source").eq(lit(id))))
            .unwrap();
        assert_eq!(links.row_count(), 0);
        let query = crate::gql_return!(matching(node("a").with_label("Annotation")
            .with_property("value", lit("dog/UNLISTED")), []); a.read_sort as reading);
        let result = frames.query::<CorpusFrames>("layer_form", query, None).unwrap();
        let reading = result.node().property("reading").unwrap();
        assert_eq!(reading.str().unwrap().get(0), Some("UNLISTED"));
    }

    #[test]
    fn provenance_view_preserves_document_occurrences_over_one_source_and_empty_corpora() {
        use crate::collections::dataset::dsl::functions::graph::{matching, node, outgoing};
        let stored = CorpusFrames::new(Corpus::from_texts(&["same", "same"]).unwrap(), vec![]);
        let frames = stored.frames().unwrap();
        let graph = CorpusFrames::graph_sources(&frames, "provenance")
            .unwrap()
            .collect_graph()
            .unwrap();
        assert_eq!(graph.nodes().row_count(), 4);
        let query = crate::gql_return!(matching(node("d").with_label("Document"), [
            outgoing("r", node("s").with_label("Source")).with_type("GROUNDED_IN"),
        ]); d.fileid as fileid, s.hash as hash);
        let result = frames
            .query::<CorpusFrames>("provenance", query, None)
            .unwrap();
        let rows = crate::collections::dataset::core::table::Rows::of(
            "corpus",
            "result",
            result.dataframe(),
        );
        assert_eq!(rows.text("fileid").unwrap(), ["doc/0", "doc/1"]);
        let hashes = rows.text("hash").unwrap();
        assert_eq!(hashes[0], hashes[1]);
        let empty = CorpusFrames::new(Corpus::from_texts::<&str>(&[]).unwrap(), vec![])
            .frames()
            .unwrap();
        assert_eq!(empty.get(SPEC).unwrap().row_count(), 1);
        assert_eq!(empty.get(DOCUMENTS).unwrap().row_count(), 0);
        let graph = CorpusFrames::graph_sources(&empty, "provenance")
            .unwrap()
            .collect_graph()
            .unwrap();
        assert_eq!(graph.nodes().row_count(), 1);
        assert_eq!(graph.links().row_count(), 0);
    }

    #[test]
    fn provenance_view_preserves_annotation_provenance_and_refuses_dangling_references() {
        use crate::collections::dataset::dsl::functions::graph::{matching, node};
        let frames = tagged().frames().unwrap();
        let annotations = frames.get(ANNOTATIONS).unwrap();
        let second = annotations
            .with_columns(&[
                lit("second").alias("annotator"),
                lit("older").alias("guideline_version"),
            ])
            .unwrap();
        let both = frames.replacing(ANNOTATIONS, annotations.vstack(&second).unwrap());
        let query = crate::gql_return!(matching(node("a").with_label("Annotation"), []);
            a.annotator as annotator, a.guideline_version as guideline);
        let result = both
            .query::<CorpusFrames>("provenance", query.clone(), None)
            .unwrap();
        assert_eq!(result.row_count(), 12);
        let rows = crate::collections::dataset::core::table::Rows::of(
            "corpus",
            "result",
            result.dataframe(),
        );
        assert_eq!(
            rows.text("guideline")
                .unwrap()
                .iter()
                .filter(|pin| pin.as_str() == "older")
                .count(),
            6
        );
        assert_eq!(
            rows.text("annotator")
                .unwrap()
                .iter()
                .filter(|name| name.as_str() == "second")
                .count(),
            6
        );
        let bad = frames.replacing(
            DOCUMENTS,
            frames
                .get(DOCUMENTS)
                .unwrap()
                .with_columns(&[lit("missing").alias("source")])
                .unwrap(),
        );
        assert!(bad
            .query::<CorpusFrames>("provenance", query.clone(), None)
            .is_err());
        let bad = frames.replacing(
            ANNOTATIONS,
            annotations
                .with_columns(&[lit("missing").alias("document")])
                .unwrap(),
        );
        assert!(bad
            .query::<CorpusFrames>("provenance", query.clone(), None)
            .is_err());
        // A layer reference remains meaningful without a declared Form.
        let no_form = CorpusFrames::new(tagged().corpus, vec![]).frames().unwrap();
        assert_eq!(
            no_form
                .query::<CorpusFrames>("provenance", query, None)
                .unwrap()
                .row_count(),
            6
        );
    }

    #[test]
    fn provenance_view_resolves_legacy_hash_keys_and_refuses_ambiguous_occurrences() {
        use crate::collections::dataset::corpus::{AnnotationRecord, ContentHash, SpanUnit};
        use crate::collections::dataset::dsl::functions::graph::{matching, node, outgoing};
        let corpus = Corpus::from_texts(&["same"]).unwrap();
        let hash = corpus
            .document_witnesses()
            .unwrap()
            .into_values()
            .next()
            .unwrap();
        let form = LayerForm::new("pos", tagset(), "word").unwrap();
        let annotations = annotation_table([AnnotationRecord::new(
            hash.clone(),
            0,
            4,
            SpanUnit::Byte,
            "NN",
            &form.provenance("legacy", "manual").unwrap(),
        )])
        .unwrap();
        let legacy = |count| {
            CorpusFrames::new(
                Corpus::from_frames(
                    corpus.spec().clone(),
                    corpus.sources().clone(),
                    legacy_document_table(std::iter::repeat_n(
                        ContentHash(hash.clone()),
                        count,
                    ))
                    .unwrap(),
                    annotations.clone(),
                    corpus.dataset().clone(),
                ),
                vec![form.clone()],
            )
            .frames()
            .unwrap()
        };
        let query = crate::gql_return!(matching(node("d").with_label("Document"), [
            outgoing("r", node("a").with_label("Annotation")).with_type("HAS_ANNOTATION"),
        ]); d.name as key, a.annotator as annotator);
        let result = legacy(1)
            .query::<CorpusFrames>("provenance", query.clone(), None)
            .unwrap();
        let rows = crate::collections::dataset::core::table::Rows::of(
            "corpus",
            "result",
            result.dataframe(),
        );
        assert_eq!(rows.text("key").unwrap(), [hash.clone()]);
        assert!(legacy(2)
            .query::<CorpusFrames>("provenance", query, None)
            .unwrap_err()
            .ground()
            .contains("ambiguous legacy Document"));
    }

    #[test]
    fn a_corpus_and_its_layer_forms_round_trip_through_seven_frames() {
        let before = tagged();
        assert_eq!(
            before.frames().expect("frames").names().collect::<Vec<_>>(),
            ["corpus_spec", "sources", "documents", "annotations", "text", "layer_forms", "layer_tagsets"]
        );
        let after = round_trip(&before);
        assert_eq!(after.corpus.spec(), before.corpus.spec());
        assert_eq!(after.layers, before.layers);
        for (a, b) in [
            (after.corpus.sources().dataframe(), before.corpus.sources().dataframe()),
            (after.corpus.documents().dataframe(), before.corpus.documents().dataframe()),
            (after.corpus.annotations().dataframe(), before.corpus.annotations().dataframe()),
            (after.corpus.dataset().table(), before.corpus.dataset().table()),
        ] {
            assert_eq!(a.fingerprint(), b.fingerprint());
        }
        // The layer reads the same under the rebuilt Form.
        let valuation = after.corpus.layer_valuation(&after.layers[0]).expect("valuation");
        assert!(valuation.stale_guidelines().is_empty());
    }

    #[test]
    fn the_fingerprint_changes_with_the_corpus_the_layers_and_the_tagset() {
        let base = tagged();
        let fingerprint = base.fingerprint().unwrap();
        // Another layer Form (the tagset widened): another fingerprint.
        let (wider, _) = base.layers[0].extended_with([(s("JJ"), s("word"))]).expect("wider");
        let changed = CorpusFrames::new(base.corpus.clone(), vec![wider]);
        assert_ne!(changed.fingerprint().unwrap(), fingerprint);
        // No layers at all: still frames (typed and empty), and another fingerprint.
        let bare = CorpusFrames::new(base.corpus.clone(), vec![]);
        assert_eq!(bare.frames().unwrap().get("layer_forms").unwrap().row_count(), 0);
        assert_eq!(round_trip(&bare).layers.len(), 0);
        assert_ne!(bare.fingerprint().unwrap(), fingerprint);
    }

    #[test]
    fn in_memory_corpus_reconstruction_retains_the_source_query_path() {
        use crate::collections::dataframe::{col, lit};
        use crate::collections::dataset::base_frame::BaseFrame;

        let frames = tagged().frames().unwrap();
        let sources = frames.get(SOURCES).unwrap();
        let lazy = sources.lazy().filter(col(SOURCE_COL_LEN).gt(lit(0u64)));
        let plan = lazy.plan();
        let queried = BaseFrame::new(sources.clone(), lazy, plan);
        let expected = queried.plan().to_bytes().unwrap();
        assert!(queried.plan().kinds().contains(&"Filter"));

        let frames = frames.with_base(SOURCES, queried);
        let rebuilt = CorpusFrames::from_frames(&frames).unwrap().frames().unwrap();
        assert_eq!(rebuilt.base(SOURCES).unwrap().plan().to_bytes().unwrap(), expected);
    }

    #[test]
    fn a_tagset_edited_in_its_frame_without_its_pin_is_refused() {
        let frames = tagged().frames().expect("frames");
        // Someone moves VBZ from below V to below word: the same sorts, another hierarchy.
        let tagsets = frames.get("layer_tagsets").unwrap();
        let edited = tagsets
            .with_columns(&[when(col("node").eq(lit("VBZ"))).then(lit("word")).otherwise(col("above")).alias("above")])
            .unwrap();
        let ground = refusal::<CorpusFrames>(&frames.replacing("layer_tagsets", edited));
        assert!(ground.contains("pinned as"), "{ground}");
    }

    #[test]
    fn missing_malformed_orphaned_and_doubled_frames_are_refused_with_their_grounds() {
        let frames = tagged().frames().expect("frames");

        let root = frames.get(SPEC).unwrap();
        assert!(CorpusFrames::from_frames(&frames.replacing(SPEC, root.head(0))).is_err());
        assert!(CorpusFrames::from_frames(&frames.replacing(SPEC, root.vstack(root).unwrap())).is_err());
        let mut no_spec = ConceptFrames::new();
        for (name, frame) in frames.iter().filter(|(name, _)| *name != SPEC) {
            no_spec = no_spec.with(name, frame.clone());
        }
        assert!(refusal::<CorpusFrames>(&no_spec).contains("`corpus_spec` is missing"));

        // A frame missing.
        let mut without = ConceptFrames::new();
        for (name, frame) in frames.iter().filter(|(name, _)| *name != "annotations") {
            without = without.with(name, frame.clone());
        }
        assert!(refusal::<CorpusFrames>(&without).contains("`annotations` is missing"));

        // A column of the wrong dtype.
        let wrong = frames.get("sources").unwrap().with_columns(&[col("len").cast(DataType::String)]).unwrap();
        assert!(refusal::<CorpusFrames>(&frames.replacing("sources", wrong)).contains("column `len`"));

        // Tagset rows for a layer that is not declared, and a layer declared twice.
        let forms = frames.get("layer_forms").unwrap();
        assert!(refusal::<CorpusFrames>(&frames.replacing("layer_forms", forms.head(0))).contains("does not declare"));
        assert!(refusal::<CorpusFrames>(&frames.replacing("layer_forms", forms.vstack(forms).unwrap())).contains("`pos` is given twice"));
    }
}
