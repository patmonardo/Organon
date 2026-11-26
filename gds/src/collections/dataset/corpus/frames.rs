//! The Corpus as frames: its Concept driver for the `lf` Frame.
//!
//! A Corpus and the Forms of its annotation layers are written as six DataFrames and rebuilt from them, with no other format:
//!
//! | frame | what it is |
//! |---|---|
//! | `sources` | the Source pool: `uri`, `hash`, `media_type`, `len` |
//! | `documents` | the Documents: `source` (the content hash it is pinned to), `fileid`, and any Document Features |
//! | `annotations` | the annotation records: span, `value`, `layer`, `annotator`, `guideline_version`, `derivation` |
//! | `text` | the working text Dataset: `fileid`, `text`, and any Feature columns |
//! | `layer_forms` | one row per layer: `layer`, `licensed`, `reading` (`whole` or `after`), `separator`, `guideline_version` |
//! | `layer_tagsets` | each layer's tagset as the edge table `Taxonomy::to_frame` writes, with the `layer` in front |
//!
//! Reading back is checking. Each layer's Form is rebuilt from its tagset rows and **re-pinned**: the guideline recomputed from
//! the tagset must equal the one stored, so a tagset edited in the frame without its pin is refused (`GuidelineMismatch`), not trusted.
//! A tagset row for a layer that has no `layer_forms` row, or a layer given twice, is refused.
//!
//! The Corpus fingerprint here is [`ConceptFrames::fingerprint`]: a content hash of all six frames. It is not
//! [`crate::collections::dataset::language::module::CorpusSelection::fingerprint`], which pins the Documents' witnesses and the layers'
//! guidelines as a *base* for Language modules; both exist and mean different things.

use std::collections::{BTreeMap, BTreeSet};

use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::core::frame::{ConceptDriver, ConceptFrames, FrameError, FrameSchema};
use crate::collections::dataset::core::table::Table;
use crate::collections::dataset::corpus::{
    AnnotationFrame, Corpus, DocumentFrame, LayerForm, LayerFormRecord, SourceFrame, ValueReading,
};
use crate::collections::dataset::core::taxonomy::Taxonomy;
use crate::collections::dataset::Dataset;

const SOURCES: &str = "sources";
const DOCUMENTS: &str = "documents";
const ANNOTATIONS: &str = "annotations";
const TEXT: &str = "text";
const LAYER_FORMS: &str = "layer_forms";
const LAYER_TAGSETS: &str = "layer_tagsets";

const READING_WHOLE: &str = "whole";
const READING_AFTER: &str = "after";

/// What the `lf` Frame's Corpus Concept holds: the Corpus and the Forms of its annotation layers.
///
/// Layers are a *set* (a Corpus has at most one Form per layer), so their frames are in layer-name order; the order they were declared in is not kept.
#[derive(Debug, Clone)]
pub struct CorpusFrames {
    pub corpus: Corpus,
    pub layers: Vec<LayerForm>,
}

impl CorpusFrames {
    pub fn new(corpus: Corpus, layers: Vec<LayerForm>) -> Self {
        Self { corpus, layers }
    }
}

impl ConceptDriver for CorpusFrames {
    const CONCEPT: &'static str = "corpus";

    fn schemas() -> Vec<FrameSchema> {
        let text = || DataType::String;
        vec![
            FrameSchema::open(
                SOURCES,
                [
                    ("uri", text()),
                    ("hash", text()),
                    ("media_type", text()),
                    ("len", DataType::UInt64),
                ],
            ),
            FrameSchema::open(DOCUMENTS, [("source", text())]),
            FrameSchema::open(
                ANNOTATIONS,
                [
                    ("document", text()),
                    ("span_start", DataType::UInt64),
                    ("span_end", DataType::UInt64),
                    ("span_unit", text()),
                    ("value", text()),
                    ("layer", text()),
                    ("annotator", text()),
                    ("guideline_version", text()),
                    ("derivation", text()),
                ],
            ),
            FrameSchema::open(TEXT, [("fileid", text()), ("text", text())]),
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

    fn to_frames(&self) -> Result<ConceptFrames, FrameError> {
        let c = Self::CONCEPT;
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
            let tagset = record.taxonomy.to_frame().map_err(|e| refused(e.to_string()))?;
            let rows = crate::collections::dataset::core::table::Rows::of(c, LAYER_TAGSETS, &tagset);
            for (node, above) in rows.text("node")?.into_iter().zip(rows.opt_text("above")?) {
                tag_layer.push(record.layer.clone());
                tag_node.push(node);
                tag_above.push(above);
            }
        }
        let reading = records.iter().zip(&separator).map(|(_, sep)| {
            if sep.is_some() { READING_AFTER } else { READING_WHOLE }
        });

        Ok(ConceptFrames::new()
            .with(SOURCES, self.corpus.sources().dataframe().clone())
            .with(DOCUMENTS, self.corpus.documents().dataframe().clone())
            .with(ANNOTATIONS, self.corpus.annotations().dataframe().clone())
            .with(TEXT, self.corpus.dataset().table().clone())
            .with(
                LAYER_FORMS,
                Table::new(c)
                    .text("layer", records.iter().map(|r| r.layer.clone()))
                    .text("licensed", records.iter().map(|r| r.licensed.clone()))
                    .text("reading", reading)
                    .opt_text("separator", separator.clone())
                    .text("guideline_version", records.iter().map(|r| r.guideline_version.clone()))
                    .build()?,
            )
            .with(
                LAYER_TAGSETS,
                Table::new(c)
                    .text("layer", tag_layer)
                    .text("node", tag_node)
                    .opt_text("above", tag_above)
                    .build()?,
            ))
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let c = Self::CONCEPT;
        let get = |name: &str| frames.get(name).expect("checked").clone();
        let corpus = Corpus::from_frames(
            SourceFrame::from_dataframe(get(SOURCES))?,
            DocumentFrame::from_dataframe(get(DOCUMENTS))?,
            AnnotationFrame::from_dataframe(get(ANNOTATIONS))?,
            Dataset::new(get(TEXT)),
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
            let tagset = Table::new(c).text("node", nodes).opt_text("above", aboves).build()?;
            let taxonomy = Taxonomy::from_frame(&tagset).map_err(|e| refused(format!("layer `{name}`: {e}")))?;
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
        match view {
            "provenance" => provenance_graph(frames, false),
            "layer_form" => provenance_graph(frames, true),
            _ => Err(refused(format!("unknown graph view `{view}`"))),
        }
    }
}

fn refused(ground: impl Into<String>) -> FrameError {
    FrameError::refused(CorpusFrames::CONCEPT, ground)
}

/// One occurrence in the read-only Corpus projection.
struct ProvenanceNode {
    id: String,
    label: &'static str,
    text: BTreeMap<&'static str, String>,
    numbers: BTreeMap<&'static str, u64>,
}

impl ProvenanceNode {
    fn new(id: String, label: &'static str) -> Self {
        Self {
            id,
            label,
            text: BTreeMap::new(),
            numbers: BTreeMap::new(),
        }
    }
}

fn provenance_graph(
    frames: &ConceptFrames,
    include_forms: bool,
) -> Result<crate::collections::dataset::base_frame::graph_source::GraphSources, FrameError> {
    use crate::collections::dataset::base_frame::graph_source::{
        GraphSources, LinkSource, NodeSource,
    };
    // Rebuild the Component first, including re-pinning its layer Forms.
    let component = CorpusFrames::from_frames(frames)?;
    let c = CorpusFrames::CONCEPT;
    let mut nodes = vec![ProvenanceNode::new("corpus".into(), "Corpus")];
    let mut links = Vec::<(String, &'static str, String)>::new();
    let rows = frames.rows(c, SOURCES)?;
    let hashes = rows.distinct("hash")?;
    let uris = rows.text("uri")?;
    let media = rows.text("media_type")?;
    let lengths = rows.u64("len")?;
    let mut sources = BTreeSet::new();
    for (i, hash) in hashes.iter().enumerate() {
        let id = format!("source:{hash}");
        let mut node = ProvenanceNode::new(id.clone(), "Source");
        node.text.extend([
            ("hash", hash.clone()),
            ("uri", uris[i].clone()),
            ("media_type", media[i].clone()),
        ]);
        node.numbers.insert("len", lengths[i]);
        nodes.push(node);
        sources.insert(hash.clone());
        links.push(("corpus".into(), "HAS_SOURCE", id));
    }
    let rows = frames.rows(c, DOCUMENTS)?;
    let hashes = rows.text("source")?;
    let keys = if component.corpus.documents().has_fileid() {
        rows.distinct("fileid")?
    } else {
        hashes.clone()
    };
    let mut documents = BTreeMap::<String, Vec<String>>::new();
    for (i, (hash, key)) in hashes.iter().zip(&keys).enumerate() {
        if !sources.contains(hash) {
            return Err(refused(format!(
                "Document `{key}` names missing Source `{hash}`"
            )));
        }
        let id = format!("document:{i}");
        let mut node = ProvenanceNode::new(id.clone(), "Document");
        node.text.insert("name", key.clone());
        node.text.insert("hash", hash.clone());
        if component.corpus.documents().has_fileid() {
            node.text.insert("fileid", key.clone());
        }
        nodes.push(node);
        documents.entry(key.clone()).or_default().push(id.clone());
        links.push(("corpus".into(), "HAS_DOCUMENT", id.clone()));
        links.push((id, "GROUNDED_IN", format!("source:{hash}")));
    }
    let mut layers = BTreeSet::new();
    let rows = frames.rows(c, LAYER_FORMS)?;
    let layer_names = rows.text("layer")?;
    let licensed = rows.text("licensed")?;
    let guidelines = rows.text("guideline_version")?;
    let readings = rows.text("reading")?;
    let separators = rows.opt_text("separator")?;
    for (i, name) in layer_names.iter().enumerate() {
        let id = format!("layer:{name}");
        let mut node = ProvenanceNode::new(id.clone(), "Layer");
        node.text.extend([
            ("name", name.clone()),
            ("licensed", licensed[i].clone()),
            ("guideline_version", guidelines[i].clone()),
            ("reading", readings[i].clone()),
        ]);
        if let Some(separator) = &separators[i] {
            node.text.insert("separator", separator.clone());
        }
        nodes.push(node);
        layers.insert(name.clone());
        links.push(("corpus".into(), "HAS_LAYER", id));
    }
    let mut forms = BTreeMap::new();
    // Sort identities are local to a layer, even when two tagsets use the same names.
    let sort_id = |layer: &str, sort: &str| format!("sort:{}:{layer}:{sort}", layer.len());
    if include_forms {
        for form in &component.layers {
            let layer = form.layer();
            let layer_id = format!("layer:{layer}");
            forms.insert(layer, form);
            for sort in form.taxonomy().sorts() {
                let id = sort_id(layer, sort);
                let mut node = ProvenanceNode::new(id.clone(), "Sort");
                node.text.extend([("name", sort.clone()), ("layer", layer.to_owned())]);
                nodes.push(node);
                links.push((layer_id.clone(), "HAS_SORT", id));
            }
            links.push((layer_id, "LICENSES_SORT", sort_id(layer, form.licensed())));
            for (child, parent) in form.taxonomy().dag().edges() {
                links.push((
                    sort_id(layer, &child),
                    "SUBTYPE_OF",
                    sort_id(layer, &parent),
                ));
            }
        }
    }
    let rows = frames.rows(c, ANNOTATIONS)?;
    let columns = [
        "document",
        "span_unit",
        "value",
        "layer",
        "annotator",
        "guideline_version",
        "derivation",
    ];
    let texts: BTreeMap<_, _> = columns
        .into_iter()
        .map(|name| Ok((name, rows.text(name)?)))
        .collect::<Result<_, FrameError>>()?;
    let starts = rows.u64("span_start")?;
    let ends = rows.u64("span_end")?;
    for i in 0..starts.len() {
        let key = &texts["document"][i];
        let document = match documents.get(key).map(Vec::as_slice) {
            Some([id]) => id.clone(),
            Some(_) => {
                return Err(refused(format!(
                    "Annotation {i} has ambiguous legacy Document key `{key}`"
                )))
            }
            None => {
                return Err(refused(format!(
                    "Annotation {i} names missing Document `{key}`"
                )))
            }
        };
        let layer = &texts["layer"][i];
        let layer_id = format!("layer:{layer}");
        if layers.insert(layer.clone()) {
            // An annotation may name a layer without a declared Form. Do not
            // manufacture a taxonomy or claim its value has been licensed.
            let mut node = ProvenanceNode::new(layer_id.clone(), "Layer");
            node.text.insert("name", layer.clone());
            nodes.push(node);
            links.push(("corpus".into(), "HAS_LAYER", layer_id.clone()));
        }
        let id = format!("annotation:{i}");
        let mut node = ProvenanceNode::new(id.clone(), "Annotation");
        for column in columns {
            node.text.insert(column, texts[column][i].clone());
        }
        if let Some(form) = forms.get(layer.as_str()) {
            let sort = form.read_sort(&texts["value"][i]);
            node.text.insert("read_sort", sort.to_owned());
            if form.taxonomy().contains(sort) {
                links.push((id.clone(), "READS_AS", sort_id(layer, sort)));
            }
        }
        node.numbers
            .extend([("span_start", starts[i]), ("span_end", ends[i])]);
        nodes.push(node);
        links.push((document, "HAS_ANNOTATION", id.clone()));
        links.push((id, "IN_LAYER", layer_id));
    }
    let mut table = Table::new(c)
        .text("id", nodes.iter().map(|n| n.id.clone()))
        .text("label", nodes.iter().map(|n| n.label));
    let properties = [
        "name",
        "fileid",
        "hash",
        "uri",
        "media_type",
        "document",
        "span_unit",
        "value",
        "layer",
        "annotator",
        "guideline_version",
        "derivation",
        "licensed",
        "reading",
        "separator",
    ];
    for property in properties
        .into_iter()
        .chain(include_forms.then_some("read_sort"))
    {
        table = table.opt_text(
            property,
            nodes
                .iter()
                .map(|n| n.text.get(property).cloned())
                .collect(),
        );
    }
    for property in ["len", "span_start", "span_end"] {
        table = table.opt_u64(
            property,
            nodes
                .iter()
                .map(|n| n.numbers.get(property).copied())
                .collect(),
        );
    }
    let nodes = table.build()?;
    let links = Table::new(c)
        .text("id", (0..links.len()).map(|i| format!("link:{i}")))
        .text("source", links.iter().map(|l| l.0.clone()))
        .text("kind", links.iter().map(|l| l.1))
        .text("target", links.iter().map(|l| l.2.clone()))
        .build()?;
    Ok(GraphSources::new(
        NodeSource::from_lazy(nodes.lazy())?,
        LinkSource::from_lazy(links.lazy())?,
    ))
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
        let annotations = AnnotationFrame::from_records([AnnotationRecord::new(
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
                    corpus.sources().clone(),
                    DocumentFrame::from_source_hashes(std::iter::repeat_n(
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
    fn a_corpus_and_its_layer_forms_round_trip_through_six_frames() {
        let before = tagged();
        assert_eq!(
            before.frames().expect("frames").names().collect::<Vec<_>>(),
            ["sources", "documents", "annotations", "text", "layer_forms", "layer_tagsets"]
        );
        let after = round_trip(&before);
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
