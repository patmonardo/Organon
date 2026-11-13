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

use std::collections::BTreeMap;

use crate::collections::dataframe::pl::DataType;
use crate::collections::dataset::core::frame::{ConceptDriver, ConceptFrames, FrameError, FrameSchema};
use crate::collections::dataset::core::table::Table;
use crate::collections::dataset::corpus::{
    AnnotationFrame, Corpus, DocumentFrame, LayerForm, LayerFormRecord, SourceFrame, ValueReading,
};
use crate::collections::dataset::language::taxonomy::Taxonomy;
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

fn refused(ground: impl Into<String>) -> FrameError {
    FrameError::refused(CorpusFrames::CONCEPT, ground)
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
