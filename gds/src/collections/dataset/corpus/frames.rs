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

use crate::collections::dataframe::pl::{DataType, NamedFrom, Series};
use crate::collections::dataframe::GDSDataFrame;
use crate::collections::dataset::core::frame::{ConceptDriver, ConceptFrames, FrameError, FrameSchema};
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
    FrameError::Refused {
        concept: CorpusFrames::CONCEPT.to_string(),
        ground: ground.into(),
    }
}

fn strings(frame: &GDSDataFrame, column: &str) -> Result<Vec<Option<String>>, FrameError> {
    let series = frame.get_column(column)?;
    let values = series.str()?;
    Ok(values.into_iter().map(|v| v.map(str::to_string)).collect())
}

fn text_column(
    frame: &GDSDataFrame,
    column: &str,
    frame_name: &str,
) -> Result<Vec<String>, FrameError> {
    strings(frame, column)?
        .into_iter()
        .enumerate()
        .map(|(row, value)| {
            value.ok_or_else(|| FrameError::Schema {
                concept: CorpusFrames::CONCEPT.to_string(),
                frame: frame_name.to_string(),
                ground: format!("`{column}` is null in row {row}"),
            })
        })
        .collect()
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
        // Layers in name order, so the frames (and the fingerprint) do not depend on the order they were declared in.
        let mut records: Vec<LayerFormRecord> = self
            .layers
            .iter()
            .map(LayerForm::to_record)
            .collect::<Result<_, _>>()
            .map_err(|e| refused(e.to_string()))?;
        records.sort_by(|a, b| a.layer.cmp(&b.layer));

        let mut forms = [vec![], vec![], vec![], vec![], vec![]];
        let (mut tag_layer, mut tag_node, mut tag_above): (
            Vec<String>,
            Vec<String>,
            Vec<Option<String>>,
        ) = (vec![], vec![], vec![]);
        for record in &records {
            let (reading, separator) = match record.reading {
                ValueReading::Whole => (READING_WHOLE, None),
                ValueReading::After(c) => (READING_AFTER, Some(c.to_string())),
            };
            forms[0].push(Some(record.layer.clone()));
            forms[1].push(Some(record.licensed.clone()));
            forms[2].push(Some(reading.to_string()));
            forms[3].push(separator);
            forms[4].push(Some(record.guideline_version.clone()));

            let tagset = record
                .taxonomy
                .to_frame()
                .map_err(|e| refused(e.to_string()))?;
            let nodes = text_column(&tagset, "node", LAYER_TAGSETS)?;
            let aboves = strings(&tagset, "above")?;
            for (node, above) in nodes.into_iter().zip(aboves) {
                tag_layer.push(record.layer.clone());
                tag_node.push(node);
                tag_above.push(above);
            }
        }
        let names = ["layer", "licensed", "reading", "separator", "guideline_version"];
        let layer_forms = crate::collections::dataframe::pl::DataFrame::new(
            records.len(),
            forms
                .iter()
                .zip(names)
                .map(|(values, name)| Series::new(name.into(), values.clone()).into())
                .collect(),
        )?;
        let tag_height = tag_layer.len();
        let layer_tagsets = crate::collections::dataframe::pl::DataFrame::new(
            tag_height,
            vec![
                Series::new("layer".into(), tag_layer).into(),
                Series::new("node".into(), tag_node).into(),
                Series::new("above".into(), tag_above).into(),
            ],
        )?;

        let frames = ConceptFrames::new()
            .with(SOURCES, self.corpus.sources().dataframe().clone())
            .with(DOCUMENTS, self.corpus.documents().dataframe().clone())
            .with(ANNOTATIONS, self.corpus.annotations().dataframe().clone())
            .with(TEXT, self.corpus.dataset().table().clone())
            .with(LAYER_FORMS, GDSDataFrame::new(layer_forms))
            .with(LAYER_TAGSETS, GDSDataFrame::new(layer_tagsets));
        Self::check(&frames)?;
        Ok(frames)
    }

    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError> {
        Self::check(frames)?;
        let get = |name: &str| frames.get(name).expect("checked").clone();
        let corpus = Corpus::from_frames(
            SourceFrame::from_dataframe(get(SOURCES))?,
            DocumentFrame::from_dataframe(get(DOCUMENTS))?,
            AnnotationFrame::from_dataframe(get(ANNOTATIONS))?,
            Dataset::new(get(TEXT)),
        );

        // The tagset rows, grouped by layer.
        let tagsets = get(LAYER_TAGSETS);
        let (tag_layer, tag_node) = (
            text_column(&tagsets, "layer", LAYER_TAGSETS)?,
            text_column(&tagsets, "node", LAYER_TAGSETS)?,
        );
        let tag_above = strings(&tagsets, "above")?;
        let mut by_layer: BTreeMap<String, (Vec<String>, Vec<Option<String>>)> = BTreeMap::new();
        for ((layer, node), above) in tag_layer.into_iter().zip(tag_node).zip(tag_above) {
            let entry = by_layer.entry(layer).or_default();
            entry.0.push(node);
            entry.1.push(above);
        }

        // One Form per `layer_forms` row, its tagset rebuilt and re-pinned.
        let forms = get(LAYER_FORMS);
        let columns = ["layer", "licensed", "reading", "guideline_version"]
            .map(|name| text_column(&forms, name, LAYER_FORMS));
        let [layer, licensed, reading, guideline] = columns;
        let (layer, licensed, reading, guideline) = (layer?, licensed?, reading?, guideline?);
        let separator = strings(&forms, "separator")?;

        let mut layers = Vec::with_capacity(layer.len());
        for row in 0..layer.len() {
            let name = &layer[row];
            if layers.iter().any(|form: &LayerForm| form.layer() == name) {
                return Err(refused(format!("layer `{name}` is given twice in `{LAYER_FORMS}`")));
            }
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
            let height = nodes.len();
            let tagset = crate::collections::dataframe::pl::DataFrame::new(
                height,
                vec![
                    Series::new("node".into(), nodes).into(),
                    Series::new("above".into(), aboves).into(),
                ],
            )?;
            let taxonomy = Taxonomy::from_frame(&GDSDataFrame::new(tagset))
                .map_err(|e| refused(format!("layer `{name}`: {e}")))?;
            let form = LayerForm::from_record(LayerFormRecord {
                layer: name.clone(),
                licensed: licensed[row].clone(),
                reading,
                taxonomy,
                guideline_version: guideline[row].clone(),
            })
            .map_err(|e| refused(e.to_string()))?;
            layers.push(form);
        }
        if let Some((orphan, _)) = by_layer.into_iter().next() {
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

    /// The same frames with one frame replaced.
    fn with(frames: &ConceptFrames, name: &str, replacement: GDSDataFrame) -> ConceptFrames {
        let mut out = ConceptFrames::new();
        for (existing, frame) in frames.iter() {
            out = out.with(existing, if existing == name { replacement.clone() } else { frame.clone() });
        }
        out
    }

    #[test]
    fn a_corpus_and_its_layer_forms_round_trip_through_six_frames() {
        let before = tagged();
        let frames = before.to_frames().expect("frames");
        assert_eq!(
            frames.names().collect::<Vec<_>>(),
            ["sources", "documents", "annotations", "text", "layer_forms", "layer_tagsets"]
        );
        let after = CorpusFrames::from_frames(&frames).expect("read back");

        assert_eq!(after.layers, before.layers);
        for (a, b) in [
            (after.corpus.sources().dataframe(), before.corpus.sources().dataframe()),
            (after.corpus.documents().dataframe(), before.corpus.documents().dataframe()),
            (after.corpus.annotations().dataframe(), before.corpus.annotations().dataframe()),
            (after.corpus.dataset().table(), before.corpus.dataset().table()),
        ] {
            assert_eq!(a.fingerprint(), b.fingerprint());
        }
        assert_eq!(after.fingerprint().unwrap(), before.fingerprint().unwrap());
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
        let frames = bare.to_frames().expect("frames");
        assert_eq!(frames.get("layer_forms").unwrap().row_count(), 0);
        assert_eq!(CorpusFrames::from_frames(&frames).expect("back").layers.len(), 0);
        assert_ne!(bare.fingerprint().unwrap(), fingerprint);
    }

    #[test]
    fn a_tagset_edited_in_its_frame_without_its_pin_is_refused() {
        let frames = tagged().to_frames().expect("frames");
        let tagsets = frames.get("layer_tagsets").expect("frame");
        // Someone moves VBZ from below V to below word: the same sorts, another hierarchy.
        let nodes = strings(tagsets, "node").unwrap();
        let mut aboves = strings(tagsets, "above").unwrap();
        let vbz = nodes.iter().position(|n| n.as_deref() == Some("VBZ")).expect("VBZ row");
        aboves[vbz] = Some(s("word"));
        let layers = strings(tagsets, "layer").unwrap();
        let edited = crate::collections::dataframe::pl::DataFrame::new(
            nodes.len(),
            vec![
                Series::new("layer".into(), layers).into(),
                Series::new("node".into(), nodes).into(),
                Series::new("above".into(), aboves).into(),
            ],
        )
        .unwrap();
        let tampered = with(&frames, "layer_tagsets", GDSDataFrame::new(edited));
        match CorpusFrames::from_frames(&tampered) {
            Err(FrameError::Refused { ground, .. }) => assert!(ground.contains("pinned as"), "{ground}"),
            other => panic!("expected a refusal, got {other:?}"),
        }
    }

    #[test]
    fn missing_malformed_orphaned_and_doubled_frames_are_refused_with_their_grounds() {
        let frames = tagged().to_frames().expect("frames");

        // A frame missing.
        let mut without = ConceptFrames::new();
        for (name, frame) in frames.iter().filter(|(name, _)| *name != "annotations") {
            without = without.with(name, frame.clone());
        }
        assert!(matches!(
            CorpusFrames::from_frames(&without),
            Err(FrameError::MissingFrame { .. })
        ));

        // A column of the wrong dtype.
        let sources = frames.get("sources").unwrap();
        let wrong = sources
            .with_columns(&[crate::collections::dataframe::col("len").cast(DataType::String)])
            .unwrap();
        let wrong = with(&frames, "sources", wrong);
        assert!(matches!(
            CorpusFrames::from_frames(&wrong),
            Err(FrameError::Schema { .. })
        ));

        // Tagset rows for a layer that is not declared.
        let forms = frames.get("layer_forms").unwrap();
        let empty_forms = forms.head(0);
        let orphaned = with(&frames, "layer_forms", empty_forms);
        match CorpusFrames::from_frames(&orphaned) {
            Err(FrameError::Refused { ground, .. }) => assert!(ground.contains("does not declare"), "{ground}"),
            other => panic!("expected a refusal, got {other:?}"),
        }

        // A layer declared twice.
        let doubled = with(&frames, "layer_forms", forms.vstack(forms).unwrap());
        match CorpusFrames::from_frames(&doubled) {
            Err(FrameError::Refused { ground, .. }) => assert!(ground.contains("given twice"), "{ground}"),
            other => panic!("expected a refusal, got {other:?}"),
        }
    }
}
