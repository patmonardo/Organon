//! `LanguageModule`: an applied Corpus feature, with the base it was fitted from.
//!
//! A Language module is a named, versioned determination derived from a *Corpus selection*: a
//! Vocabulary, a Taxonomy or Signature, a tagger fitted from a tag layer, a language model. It is
//! the second moment of the LogicFrame's triad `<Corpus, Language, Logic>`: what a pipeline step
//! makes of the Corpus, and what the Logic then relates to other modules.
//!
//! Three things make it a record and not just a fitted object:
//!
//! - **Its base is explicit.** A [`CorpusSelection`] names the Documents it was fitted from, each with
//!   its place *and its witness* (the content hash of its Source), and the guideline each annotation
//!   layer was pinned at. Change a document's text, drop a document, or annotate a layer under another
//!   guideline, and the selection (and so the module) is a different thing.
//! - **Its provenance names the pipeline step** that produced it, beside the selection: a module is a
//!   step's product, not a floating artifact.
//! - **Its Form is stated.** What it *provides* and *requires* are [`Port`]s: an attribute, a sort, and
//!   the tagset the sort is read in. The Logic types the edges between modules by them (the same rule
//!   as typed Feature edges), so a module that reads `N` is not fed by one that only promises `word`.
//!
//! A module's [`fingerprint`](LanguageModule::fingerprint) covers its kind, its content, its ports and
//! its provenance, so it changes when any of them does. [`LanguageModule::drift`] says whether the
//! Corpus still matches the base a module was fitted from.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::collections::dataset::core::signature::{Signature, SignatureError};
use crate::collections::dataset::core::taxonomy::{Taxonomy, TaxonomyError};
use crate::collections::dataset::corpus::{
    Corpus, CorpusError, LayerError, LayerForm, ValueReading,
};
use crate::collections::dataset::language::lm::Vocabulary;
use crate::collections::dataset::language::tagger::UnigramTagger;
use crate::collections::dataset::language::tokenizer::Tokenizer;

/// The content hash of a word-to-tag lexicon and its default tag.
fn lexicon_fingerprint(entries: &BTreeMap<String, String>, default: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(format!("default {default}\n").as_bytes());
    for (word, tag) in entries {
        hasher.update(format!("{word}\t{tag}\n").as_bytes());
    }
    hex(&hasher.finalize())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A module that cannot be fitted, or a base that no longer holds.
#[derive(Debug)]
pub enum ModuleError {
    Corpus(CorpusError),
    Layer(LayerError),
    Taxonomy(TaxonomyError),
    Signature(SignatureError),
    /// The Corpus no longer matches the selection the module was to be fitted from.
    Drifted(Drift),
    /// The layer's values carry no words (it reads whole values), so no tagger can be fitted from it.
    LayerHasNoWords(String),
    /// The selection names a layer the Corpus has no annotations for.
    NoSuchLayer(String),
    /// A stored module does not give the fingerprint it was stored with.
    FingerprintMismatch {
        id: String,
        stored: String,
        recomputed: String,
    },
}

impl fmt::Display for ModuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Corpus(e) => write!(f, "module: {e}"),
            Self::Layer(e) => write!(f, "module: {e}"),
            Self::Taxonomy(e) => write!(f, "module: {e}"),
            Self::Signature(e) => write!(f, "module: {e}"),
            Self::Drifted(drift) => write!(f, "module: the Corpus has drifted from its base: {drift}"),
            Self::LayerHasNoWords(layer) => write!(
                f,
                "module: layer `{layer}` reads whole values, so its annotations carry no words to fit a tagger from"
            ),
            Self::NoSuchLayer(layer) => write!(f, "module: the Corpus has no layer `{layer}`"),
            Self::FingerprintMismatch { id, stored, recomputed } => write!(
                f,
                "module `{id}`: stored as {stored} but its content gives {recomputed}"
            ),
        }
    }
}

impl std::error::Error for ModuleError {}

impl From<CorpusError> for ModuleError {
    fn from(e: CorpusError) -> Self {
        Self::Corpus(e)
    }
}
impl From<LayerError> for ModuleError {
    fn from(e: LayerError) -> Self {
        Self::Layer(e)
    }
}
impl From<TaxonomyError> for ModuleError {
    fn from(e: TaxonomyError) -> Self {
        Self::Taxonomy(e)
    }
}
impl From<SignatureError> for ModuleError {
    fn from(e: SignatureError) -> Self {
        Self::Signature(e)
    }
}

/// How a Corpus differs from a [`CorpusSelection`] taken of it earlier.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Drift {
    /// Documents the selection names that the Corpus no longer has.
    pub missing: BTreeSet<String>,
    /// Documents whose Source is not the witness the selection recorded.
    pub changed: BTreeSet<String>,
    /// Layers the selection pinned at a guideline the Corpus has no annotation under.
    pub unpinned_layers: BTreeSet<String>,
}

impl Drift {
    /// Whether the Corpus still matches the selection.
    pub fn is_current(&self) -> bool {
        self.missing.is_empty() && self.changed.is_empty() && self.unpinned_layers.is_empty()
    }
}

impl fmt::Display for Drift {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "missing {:?}, changed {:?}, layers no longer at their pinned guideline {:?}",
            self.missing, self.changed, self.unpinned_layers
        )
    }
}

/// The base of a module: which Documents (by place, with the witness of each), and which annotation
/// layers at which guideline.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CorpusSelection {
    /// `fileid` to the content hash of its Source.
    documents: BTreeMap<String, String>,
    /// layer to the guideline version it is pinned at.
    layers: BTreeMap<String, String>,
}

impl CorpusSelection {
    /// Every Document of the Corpus, each with its witness.
    pub fn of(corpus: &Corpus) -> Result<Self, CorpusError> {
        Ok(Self {
            documents: corpus.document_witnesses()?,
            layers: BTreeMap::new(),
        })
    }

    /// Only the Documents whose `fileid` satisfies `keep`.
    pub fn only(mut self, keep: impl Fn(&str) -> bool) -> Self {
        self.documents.retain(|fileid, _| keep(fileid));
        self
    }

    /// Pin a layer at a guideline.
    pub fn with_layer(mut self, layer: impl Into<String>, guideline: impl Into<String>) -> Self {
        self.layers.insert(layer.into(), guideline.into());
        self
    }

    /// Pin a layer at the guideline of its Form.
    pub fn pinning(self, form: &LayerForm) -> Result<Self, LayerError> {
        let guideline = form.guideline_version()?;
        Ok(self.with_layer(form.layer(), guideline))
    }

    pub fn documents(&self) -> &BTreeMap<String, String> {
        &self.documents
    }

    pub fn layers(&self) -> &BTreeMap<String, String> {
        &self.layers
    }

    /// The content hash of the selection: each Document's place and witness, each layer's pin.
    pub fn fingerprint(&self) -> String {
        let mut hasher = Sha256::new();
        for (fileid, witness) in &self.documents {
            hasher.update(format!("doc {fileid} {witness}\n").as_bytes());
        }
        for (layer, guideline) in &self.layers {
            hasher.update(format!("layer {layer} {guideline}\n").as_bytes());
        }
        hex(&hasher.finalize())
    }

    /// How `corpus` differs from this selection: documents gone, documents whose text is not the
    /// recorded witness, layers with no annotation under the pinned guideline.
    pub fn drift(&self, corpus: &Corpus) -> Result<Drift, CorpusError> {
        let now = corpus.document_witnesses()?;
        let mut drift = Drift::default();
        for (fileid, witness) in &self.documents {
            match now.get(fileid) {
                None => {
                    drift.missing.insert(fileid.clone());
                }
                Some(current) if current != witness => {
                    drift.changed.insert(fileid.clone());
                }
                Some(_) => {}
            }
        }
        let efforts = corpus.efforts()?;
        for (layer, guideline) in &self.layers {
            let pinned = efforts
                .iter()
                .any(|effort| &effort.layer == layer && &effort.guideline_version == guideline);
            if !pinned {
                drift.unpinned_layers.insert(layer.clone());
            }
        }
        Ok(drift)
    }
}

/// What a module discloses, or needs: an attribute held at a sort, in a tagset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Port {
    pub attribute: String,
    pub sort: String,
    /// The hierarchy the sort is read in, by value, so an edge can be typed without the module that
    /// owns the tagset.
    pub tagset: Option<Taxonomy>,
}

impl Port {
    pub fn new(attribute: impl Into<String>, sort: impl Into<String>) -> Self {
        Self {
            attribute: attribute.into(),
            sort: sort.into(),
            tagset: None,
        }
    }

    pub fn in_tagset(mut self, tagset: Taxonomy) -> Self {
        self.tagset = Some(tagset);
        self
    }

    fn fingerprint(&self) -> String {
        let tagset = self
            .tagset
            .as_ref()
            .and_then(|taxonomy| taxonomy.fingerprint().ok())
            .unwrap_or_default();
        format!("{}:{}@{}", self.attribute, self.sort, tagset)
    }
}

/// What kind of determination a module is.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ModuleKind {
    FeatureJudgment,
    Vocabulary,
    Taxonomy,
    Signature,
    Tagger,
    Tokenizer,
    Parser,
    LanguageModel,
    Custom(String),
}

impl ModuleKind {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FeatureJudgment => "feature-judgment",
            Self::Vocabulary => "vocabulary",
            Self::Taxonomy => "taxonomy",
            Self::Signature => "signature",
            Self::Tagger => "tagger",
            Self::Tokenizer => "tokenizer",
            Self::Parser => "parser",
            Self::LanguageModel => "language-model",
            Self::Custom(name) => name,
        }
    }
}

/// Where a module came from: the base, and the pipeline step that made it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleProvenance {
    pub selection: CorpusSelection,
    /// The pipeline step that produced the module (a Feature, a Plan step, a named fit).
    pub step: String,
    pub derivation: String,
}

impl ModuleProvenance {
    pub fn new(
        selection: CorpusSelection,
        step: impl Into<String>,
        derivation: impl Into<String>,
    ) -> Self {
        Self {
            selection,
            step: step.into(),
            derivation: derivation.into(),
        }
    }

    pub fn fingerprint(&self) -> String {
        let mut hasher = Sha256::new();
        hasher.update(self.selection.fingerprint().as_bytes());
        hasher.update(format!("\nstep {}\nderivation {}", self.step, self.derivation).as_bytes());
        hex(&hasher.finalize())
    }
}

/// What a module is made of, where the crate can hold it. Tokenizers, parsers and language models
/// that do not expose their content are [`ModulePayload::Opaque`]: the module records a content
/// fingerprint the caller supplies.
#[derive(Debug, Clone)]
pub enum ModulePayload {
    /// One admitted MetaFrame judgment, indexed by Corpus document.
    FeatureJudgment(FeatureJudgment),
    Taxonomy(Taxonomy),
    Signature(Signature),
    Vocabulary(Vocabulary),
    /// A word-to-tag lexicon with its default tag.
    Lexicon {
        entries: BTreeMap<String, String>,
        default: String,
    },
    Opaque,
}

/// The realized values of one Feature, with the Model and stage that made them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeatureJudgment {
    pub model: String,
    pub feature: String,
    pub stage_end: String,
    pub data_type: String,
    pub values: BTreeMap<String, Option<String>>,
    /// The rule and source identity for a judgment derived by Logic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inference: Option<SubsortInference>,
}

/// What must be checked again to warrant a saved subsort conclusion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubsortInference {
    pub premise_id: String,
    pub premise_fingerprint: String,
    pub attribute: String,
    pub specific: String,
    pub general: String,
    pub taxonomy_fingerprint: String,
}

impl FeatureJudgment {
    fn fingerprint(&self) -> String {
        let bytes = serde_json::to_vec(self).expect("FeatureJudgment is serializable");
        hex(&Sha256::digest(bytes))
    }
}

/// An applied Corpus feature, with its base, its provenance and its Form.
#[derive(Debug, Clone)]
pub struct LanguageModule {
    id: String,
    kind: ModuleKind,
    payload: ModulePayload,
    content: String,
    provenance: ModuleProvenance,
    provides: Vec<Port>,
    requires: Vec<Port>,
}

impl LanguageModule {
    /// Lift a realized Feature judgment into a Corpus-grounded Language module.
    /// LogicFrame checks admission, full realization, and document alignment first.
    pub(crate) fn from_feature_judgment(
        id: impl Into<String>,
        judgment: FeatureJudgment,
        selection: CorpusSelection,
    ) -> Self {
        let content = judgment.fingerprint();
        let provenance = ModuleProvenance::new(
            selection,
            format!("feature:{}", judgment.feature),
            format!("model:{} stage:{}", judgment.model, judgment.stage_end),
        );
        let port = Port::new(judgment.feature.clone(), judgment.data_type.clone());
        Self::new(
            id,
            ModuleKind::FeatureJudgment,
            ModulePayload::FeatureJudgment(judgment),
            content,
            provenance,
        )
        .providing(port)
    }

    /// A judgment obtained by a typed subsort step from an admitted judgment.
    /// The premise fingerprint and Form are part of its provenance, and the
    /// required port makes the dependency visible to Logic's admission DAG.
    pub(crate) fn from_inferred_judgment(
        id: impl Into<String>,
        judgment: FeatureJudgment,
        premise: &LanguageModule,
        attribute: &str,
        specific: &str,
        general: &str,
        taxonomy_fingerprint: &str,
    ) -> Self {
        let selection = premise.provenance.selection.clone();
        let mut judgment = judgment;
        judgment.inference = Some(SubsortInference {
            premise_id: premise.id().to_string(),
            premise_fingerprint: premise.fingerprint(),
            attribute: attribute.to_string(),
            specific: specific.to_string(),
            general: general.to_string(),
            taxonomy_fingerprint: taxonomy_fingerprint.to_string(),
        });
        let mut module = Self::from_feature_judgment(id, judgment, selection);
        module.provenance.step = format!("infer_subsort:{}=>{}", specific, general);
        module.provenance.derivation = format!(
            "premise:{}@{} attribute:{} taxonomy:{}",
            premise.id(),
            premise.fingerprint(),
            attribute,
            taxonomy_fingerprint
        );
        module.requiring(Port::new(
            premise
                .feature_judgment()
                .expect("a Feature premise")
                .feature
                .clone(),
            premise
                .feature_judgment()
                .expect("a Feature premise")
                .data_type
                .clone(),
        ))
    }

    pub fn feature_judgment(&self) -> Option<&FeatureJudgment> {
        match &self.payload {
            ModulePayload::FeatureJudgment(judgment) => Some(judgment),
            _ => None,
        }
    }

    fn new(
        id: impl Into<String>,
        kind: ModuleKind,
        payload: ModulePayload,
        content: String,
        provenance: ModuleProvenance,
    ) -> Self {
        Self {
            id: id.into(),
            kind,
            payload,
            content,
            provenance,
            provides: Vec::new(),
            requires: Vec::new(),
        }
    }

    /// A tagset as a module (its content is the Taxonomy's fingerprint).
    pub fn from_taxonomy(
        id: impl Into<String>,
        taxonomy: Taxonomy,
        provenance: ModuleProvenance,
    ) -> Result<Self, ModuleError> {
        let content = taxonomy.fingerprint()?;
        Ok(Self::new(
            id,
            ModuleKind::Taxonomy,
            ModulePayload::Taxonomy(taxonomy),
            content,
            provenance,
        ))
    }

    /// A Signature as a module (its content is the Signature's fingerprint).
    pub fn from_signature(
        id: impl Into<String>,
        signature: Signature,
        provenance: ModuleProvenance,
    ) -> Result<Self, ModuleError> {
        let content = signature.fingerprint()?;
        Ok(Self::new(
            id,
            ModuleKind::Signature,
            ModulePayload::Signature(signature),
            content,
            provenance,
        ))
    }

    /// A module whose content the crate cannot hold (a tokenizer, a parser, a language model):
    /// the caller supplies the content fingerprint and the Form.
    pub fn opaque(
        id: impl Into<String>,
        kind: ModuleKind,
        content_fingerprint: impl Into<String>,
        provenance: ModuleProvenance,
    ) -> Self {
        Self::new(
            id,
            kind,
            ModulePayload::Opaque,
            content_fingerprint.into(),
            provenance,
        )
    }

    /// A Vocabulary fitted from the selected Documents of `corpus`: their texts tokenized and
    /// counted. Refused if the Corpus has drifted from the selection.
    pub fn vocabulary_from<T: Tokenizer>(
        id: impl Into<String>,
        corpus: &Corpus,
        selection: CorpusSelection,
        step: impl Into<String>,
        tokenizer: &T,
        cutoff: usize,
    ) -> Result<Self, ModuleError> {
        Self::ensure_current(&selection, corpus)?;
        let mut vocabulary = Vocabulary::with_cutoff(cutoff, "<UNK>");
        for (fileid, text) in corpus.document_texts()? {
            if selection.documents.contains_key(&fileid) {
                vocabulary.update(
                    tokenizer
                        .tokenize(&text)
                        .into_iter()
                        .map(|t| t.text().to_string()),
                );
            }
        }
        let content = vocabulary.fingerprint();
        let provenance = ModuleProvenance::new(selection, step, "fitted vocabulary");
        Ok(Self::new(
            id,
            ModuleKind::Vocabulary,
            ModulePayload::Vocabulary(vocabulary),
            content,
            provenance,
        ))
    }

    /// A tagger fitted from a tag layer: for each word, the tag the layer's annotations give it
    /// most often, counting only annotations the layer's Form accepts and only in the selected
    /// Documents. The module *provides* the layer's attribute at the sort the layer licenses, in
    /// the layer's tagset; its selection is pinned at the layer's guideline. Refused if the Corpus
    /// has drifted from the selection, if the layer has no annotations in it, or if the layer's
    /// values carry no words.
    pub fn tagger_from_layer(
        id: impl Into<String>,
        corpus: &Corpus,
        form: &LayerForm,
        selection: CorpusSelection,
        step: impl Into<String>,
        attribute: &str,
    ) -> Result<Self, ModuleError> {
        if matches!(form.to_record()?.reading, ValueReading::Whole) {
            return Err(ModuleError::LayerHasNoWords(form.layer().to_string()));
        }
        let selection = selection.pinning(form)?;
        Self::ensure_current(&selection, corpus)?;

        let annotations = corpus.annotations().dataframe();
        let column = |name: &str| -> Result<Vec<String>, ModuleError> {
            Ok(annotations
                .get_column(name)
                .map_err(CorpusError::from)?
                .str()
                .map_err(CorpusError::from)?
                .into_iter()
                .map(|value| value.unwrap_or_default().to_string())
                .collect())
        };
        let (documents, layers, values) = (column("document")?, column("layer")?, column("value")?);
        let mut counts: BTreeMap<(String, String), usize> = BTreeMap::new();
        let mut seen = false;
        for ((document, layer), value) in documents.iter().zip(&layers).zip(&values) {
            if layer != form.layer() || !selection.documents.contains_key(document) {
                continue;
            }
            seen = true;
            if let (Some(word), sort) = form.read_value(value) {
                if form.accepts(sort) {
                    *counts
                        .entry((word.to_string(), sort.to_string()))
                        .or_default() += 1;
                }
            }
        }
        if !seen {
            return Err(ModuleError::NoSuchLayer(form.layer().to_string()));
        }
        // The most frequent tag for each word; ties go to the first in order.
        let mut best: BTreeMap<String, (usize, String)> = BTreeMap::new();
        for ((word, tag), count) in counts {
            match best.get(&word) {
                Some((seen, _)) if *seen >= count => {}
                _ => {
                    best.insert(word, (count, tag));
                }
            }
        }
        let entries: BTreeMap<String, String> = best
            .into_iter()
            .map(|(word, (_, tag))| (word, tag))
            .collect();
        let default = "UNK".to_string();

        let content = lexicon_fingerprint(&entries, &default);
        let provenance = ModuleProvenance::new(
            selection,
            step,
            format!("fitted from layer `{}`", form.layer()),
        );
        let mut module = Self::new(
            id,
            ModuleKind::Tagger,
            ModulePayload::Lexicon { entries, default },
            content,
            provenance,
        );
        module
            .provides
            .push(Port::new(attribute, form.licensed()).in_tagset(form.taxonomy().clone()));
        Ok(module)
    }

    fn ensure_current(selection: &CorpusSelection, corpus: &Corpus) -> Result<(), ModuleError> {
        let drift = selection.drift(corpus)?;
        if drift.is_current() {
            Ok(())
        } else {
            Err(ModuleError::Drifted(drift))
        }
    }

    pub fn providing(mut self, port: Port) -> Self {
        self.provides.push(port);
        self
    }

    pub fn requiring(mut self, port: Port) -> Self {
        self.requires.push(port);
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn kind(&self) -> &ModuleKind {
        &self.kind
    }

    pub fn payload(&self) -> &ModulePayload {
        &self.payload
    }

    pub fn provenance(&self) -> &ModuleProvenance {
        &self.provenance
    }

    pub fn provides(&self) -> &[Port] {
        &self.provides
    }

    pub fn requires(&self) -> &[Port] {
        &self.requires
    }

    /// The content hash of the module: its kind, its content, its ports and its provenance (the
    /// selection and the step). It changes when any of them does.
    pub fn fingerprint(&self) -> String {
        let mut hasher = Sha256::new();
        hasher
            .update(format!("kind {}\ncontent {}\n", self.kind.as_str(), self.content).as_bytes());
        for port in &self.provides {
            hasher.update(format!("provides {}\n", port.fingerprint()).as_bytes());
        }
        for port in &self.requires {
            hasher.update(format!("requires {}\n", port.fingerprint()).as_bytes());
        }
        hasher.update(format!("provenance {}", self.provenance.fingerprint()).as_bytes());
        hex(&hasher.finalize())
    }

    /// Whether `corpus` still matches the base this module was fitted from.
    pub fn drift(&self, corpus: &Corpus) -> Result<Drift, CorpusError> {
        self.provenance.selection.drift(corpus)
    }

    /// The fitted tagger, if this module is one.
    pub fn tagger(&self) -> Option<UnigramTagger> {
        match &self.payload {
            ModulePayload::Lexicon { entries, default } => Some(
                UnigramTagger::new(entries.clone().into_iter().collect())
                    .with_default(default.clone()),
            ),
            _ => None,
        }
    }

    /// The fitted vocabulary, if this module is one.
    pub fn vocabulary(&self) -> Option<&Vocabulary> {
        match &self.payload {
            ModulePayload::Vocabulary(vocabulary) => Some(vocabulary),
            _ => None,
        }
    }
}

// ---- stored form ---------------------------------------------------------------------------

/// A [`Port`] as stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortRecord {
    pub attribute: String,
    pub sort: String,
    pub tagset: Option<Taxonomy>,
}

/// What a module is made of, as stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PayloadRecord {
    FeatureJudgment(FeatureJudgment),
    Taxonomy(Taxonomy),
    Signature {
        taxonomy: Taxonomy,
        declarations: Vec<(String, String, String)>,
        constraints: Vec<(String, String)>,
    },
    Vocabulary {
        counts: BTreeMap<String, usize>,
        cutoff: usize,
        unk_label: String,
    },
    Lexicon {
        entries: BTreeMap<String, String>,
        default: String,
    },
    Opaque,
}

/// A [`LanguageModule`] as stored: everything needed to rebuild it, and the fingerprint it had.
/// Reading it back recomputes the fingerprint, so a stored module that has been altered is refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleRecord {
    pub id: String,
    pub kind: String,
    pub content: String,
    pub documents: BTreeMap<String, String>,
    pub layers: BTreeMap<String, String>,
    pub step: String,
    pub derivation: String,
    pub provides: Vec<PortRecord>,
    pub requires: Vec<PortRecord>,
    pub payload: PayloadRecord,
    pub fingerprint: String,
}

impl ModuleKind {
    /// The kind named by `name` (as [`ModuleKind::as_str`] writes it).
    pub fn parse(name: &str) -> Self {
        match name {
            "feature-judgment" => Self::FeatureJudgment,
            "vocabulary" => Self::Vocabulary,
            "taxonomy" => Self::Taxonomy,
            "signature" => Self::Signature,
            "tagger" => Self::Tagger,
            "tokenizer" => Self::Tokenizer,
            "parser" => Self::Parser,
            "language-model" => Self::LanguageModel,
            other => Self::Custom(other.to_string()),
        }
    }
}

impl LanguageModule {
    /// The module as it is stored.
    pub fn to_record(&self) -> ModuleRecord {
        let port = |port: &Port| PortRecord {
            attribute: port.attribute.clone(),
            sort: port.sort.clone(),
            tagset: port.tagset.clone(),
        };
        let payload = match &self.payload {
            ModulePayload::FeatureJudgment(judgment) => {
                PayloadRecord::FeatureJudgment(judgment.clone())
            }
            ModulePayload::Taxonomy(taxonomy) => PayloadRecord::Taxonomy(taxonomy.clone()),
            ModulePayload::Signature(signature) => PayloadRecord::Signature {
                taxonomy: signature.taxonomy().clone(),
                declarations: signature.declarations(),
                constraints: signature.constraint_texts(),
            },
            ModulePayload::Vocabulary(vocabulary) => PayloadRecord::Vocabulary {
                counts: vocabulary.counts_sorted(),
                cutoff: vocabulary.cutoff(),
                unk_label: vocabulary.unk_label().to_string(),
            },
            ModulePayload::Lexicon { entries, default } => PayloadRecord::Lexicon {
                entries: entries.clone(),
                default: default.clone(),
            },
            ModulePayload::Opaque => PayloadRecord::Opaque,
        };
        ModuleRecord {
            id: self.id.clone(),
            kind: self.kind.as_str().to_string(),
            content: self.content.clone(),
            documents: self.provenance.selection.documents.clone(),
            layers: self.provenance.selection.layers.clone(),
            step: self.provenance.step.clone(),
            derivation: self.provenance.derivation.clone(),
            provides: self.provides.iter().map(port).collect(),
            requires: self.requires.iter().map(port).collect(),
            payload,
            fingerprint: self.fingerprint(),
        }
    }

    /// A module from its stored record. Refused if what is stored no longer gives the fingerprint
    /// it was stored with (the content, the ports or the provenance were altered).
    pub fn from_record(record: ModuleRecord) -> Result<Self, ModuleError> {
        let port = |port: PortRecord| Port {
            attribute: port.attribute,
            sort: port.sort,
            tagset: port.tagset,
        };
        let payload = match record.payload {
            PayloadRecord::FeatureJudgment(judgment) => ModulePayload::FeatureJudgment(judgment),
            PayloadRecord::Taxonomy(taxonomy) => ModulePayload::Taxonomy(taxonomy),
            PayloadRecord::Signature {
                taxonomy,
                declarations,
                constraints,
            } => {
                let mut signature = Signature::new(taxonomy, declarations)?;
                if !constraints.is_empty() {
                    let parsed: Result<Vec<_>, _> = constraints
                        .into_iter()
                        .map(|(sort, text)| {
                            crate::collections::dataset::core::description::Description::parse(
                                &text,
                            )
                            .map(|description| (sort, description))
                        })
                        .collect();
                    let parsed = parsed.map_err(|error| {
                        ModuleError::Signature(SignatureError::Constraint {
                            sort: String::new(),
                            error: crate::collections::dataset::core::structure::StructureError::UnknownSort(
                                error.to_string(),
                            ),
                        })
                    })?;
                    signature = signature.with_constraints(parsed)?;
                }
                ModulePayload::Signature(signature)
            }
            PayloadRecord::Vocabulary {
                counts,
                cutoff,
                unk_label,
            } => ModulePayload::Vocabulary(Vocabulary::from_parts(counts, cutoff, unk_label)),
            PayloadRecord::Lexicon { entries, default } => {
                ModulePayload::Lexicon { entries, default }
            }
            PayloadRecord::Opaque => ModulePayload::Opaque,
        };
        // What the payload gives, where the crate can hold it: the stored content must be it.
        let held = match &payload {
            ModulePayload::FeatureJudgment(judgment) => Some(judgment.fingerprint()),
            ModulePayload::Taxonomy(taxonomy) => taxonomy.fingerprint().ok(),
            ModulePayload::Signature(signature) => signature.fingerprint().ok(),
            ModulePayload::Vocabulary(vocabulary) => Some(vocabulary.fingerprint()),
            ModulePayload::Lexicon { entries, default } => {
                Some(lexicon_fingerprint(entries, default))
            }
            ModulePayload::Opaque => None,
        };
        if let Some(held) = held.filter(|held| *held != record.content) {
            return Err(ModuleError::FingerprintMismatch {
                id: record.id,
                stored: record.content,
                recomputed: held,
            });
        }
        let module = LanguageModule {
            id: record.id,
            kind: ModuleKind::parse(&record.kind),
            payload,
            content: record.content,
            provenance: ModuleProvenance::new(
                CorpusSelection {
                    documents: record.documents,
                    layers: record.layers,
                },
                record.step,
                record.derivation,
            ),
            provides: record.provides.into_iter().map(port).collect(),
            requires: record.requires.into_iter().map(port).collect(),
        };
        let recomputed = module.fingerprint();
        if recomputed != record.fingerprint {
            return Err(ModuleError::FingerprintMismatch {
                id: module.id,
                stored: record.fingerprint,
                recomputed,
            });
        }
        Ok(module)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::collections::dataset::language::tagger::{LookupTagger, Tagger};
    use crate::collections::dataset::language::token::{Token, TokenKind, TokenSpan};
    use crate::collections::dataset::language::tokenizer::WhitespaceTokenizer;

    fn s(text: &str) -> String {
        text.to_string()
    }

    fn tagset(extra: &[(&str, &str)]) -> Taxonomy {
        Taxonomy::from_edges(
            [
                ("N", "word"),
                ("V", "word"),
                ("DET", "word"),
                ("NN", "N"),
                ("VBZ", "V"),
                ("DT", "DET"),
            ]
            .iter()
            .chain(extra.iter())
            .map(|(a, b)| (s(a), s(b))),
        )
        .expect("tagset")
    }

    fn form(extra: &[(&str, &str)]) -> LayerForm {
        LayerForm::new("pos", tagset(extra), "word")
            .expect("form")
            .with_reading(ValueReading::After('/'))
    }

    /// Two documents, tagged by a dictionary under the given Form.
    fn tagged(form: &LayerForm) -> Corpus {
        let mut corpus = Corpus::from_texts(&["the dog barks", "a cat purrs"]).expect("corpus");
        let tagger = LookupTagger::new(HashMap::from([
            (s("the"), s("DT")),
            (s("a"), s("DT")),
            (s("dog"), s("NN")),
            (s("cat"), s("NN")),
            (s("barks"), s("VBZ")),
            (s("purrs"), s("VBZ")),
        ]));
        corpus
            .annotate_tags(
                &WhitespaceTokenizer,
                &tagger,
                &form.provenance("lookup", "dictionary").expect("provenance"),
            )
            .expect("annotated");
        corpus
    }

    fn fit(corpus: &Corpus, form: &LayerForm, selection: CorpusSelection) -> LanguageModule {
        LanguageModule::tagger_from_layer("tagger", corpus, form, selection, "fit-unigram", "pos")
            .expect("module")
    }

    // ---- the base -------------------------------------------------------------------------

    #[test]
    fn a_selection_is_the_documents_with_their_witnesses_and_the_layers_with_their_pins() {
        let corpus = Corpus::from_texts(&["alpha", "beta"]).unwrap();
        let all = CorpusSelection::of(&corpus).unwrap();

        assert_eq!(all.documents().len(), 2);
        assert!(all.documents()["doc/0"].starts_with("sha256:"));
        // Narrowing, or pinning a layer, is a different selection.
        let one = all.clone().only(|fileid| fileid == "doc/0");
        let pinned = all.clone().with_layer("pos", "pos@abc");
        assert_ne!(all.fingerprint(), one.fingerprint());
        assert_ne!(all.fingerprint(), pinned.fingerprint());
        assert_eq!(
            all.fingerprint(),
            CorpusSelection::of(&corpus).unwrap().fingerprint()
        );
    }

    #[test]
    fn a_selection_notices_when_the_corpus_drifts_from_it() {
        let selection = CorpusSelection::of(&Corpus::from_texts(&["alpha", "beta"]).unwrap())
            .unwrap()
            .with_layer("pos", "pos@abc");

        // The same texts, the layer not annotated at that guideline: only the layer is off.
        let same = Corpus::from_texts(&["alpha", "beta"]).unwrap();
        let drift = selection.drift(&same).unwrap();
        assert_eq!(drift.unpinned_layers, BTreeSet::from([s("pos")]));
        assert!(drift.missing.is_empty() && drift.changed.is_empty());

        // A document's text changed, and a document is gone.
        let edited = Corpus::from_texts(&["alpha CHANGED"]).unwrap();
        let drift = selection.drift(&edited).unwrap();
        assert_eq!(drift.changed, BTreeSet::from([s("doc/0")]));
        assert_eq!(drift.missing, BTreeSet::from([s("doc/1")]));
        assert!(!drift.is_current());
    }

    // ---- a tagger fitted from a layer -------------------------------------------------------

    #[test]
    fn a_tagger_is_fitted_from_a_tag_layer_and_provides_the_layers_form() {
        let form = form(&[]);
        let corpus = tagged(&form);

        let module = fit(&corpus, &form, CorpusSelection::of(&corpus).unwrap());

        assert_eq!(module.kind(), &ModuleKind::Tagger);
        // It provides `pos` at the sort the layer licenses, in the layer's tagset.
        assert_eq!(module.provides().len(), 1);
        assert_eq!(module.provides()[0].attribute, "pos");
        assert_eq!(module.provides()[0].sort, "word");
        assert_eq!(module.provides()[0].tagset.as_ref(), Some(form.taxonomy()));
        // Its base is pinned at the layer's guideline, and it names its step.
        assert_eq!(
            module.provenance().selection.layers()["pos"],
            form.guideline_version().unwrap()
        );
        assert_eq!(module.provenance().step, "fit-unigram");
        // And it tags: the fitted lexicon is a working tagger.
        let tagger = module.tagger().expect("a tagger");
        let tokens = vec![
            Token::new("the", TokenSpan::new(0, 3), TokenKind::Word),
            Token::new("cat", TokenSpan::new(4, 7), TokenKind::Word),
            Token::new("sleeps", TokenSpan::new(8, 14), TokenKind::Word),
        ];
        let tags: Vec<String> = tagger
            .tag_tokens(&tokens)
            .iter()
            .map(|t| t.tag().to_string())
            .collect();
        assert_eq!(tags, ["DT", "NN", "UNK"]);
    }

    #[test]
    fn the_fingerprint_changes_with_the_selection_the_guideline_the_content_and_the_step() {
        let form = form(&[]);
        let corpus = tagged(&form);
        let all = CorpusSelection::of(&corpus).unwrap();
        let base = fit(&corpus, &form, all.clone());
        let fingerprint = base.fingerprint();

        // The same fit again: the same module.
        assert_eq!(fingerprint, fit(&corpus, &form, all.clone()).fingerprint());
        // A narrower selection: another base, another module (even if it learns the same words).
        let narrower = fit(&corpus, &form, all.clone().only(|fileid| fileid == "doc/0"));
        assert_ne!(fingerprint, narrower.fingerprint());
        // Another guideline for the layer: the selection is pinned differently.
        let wider = form_with_jj();
        let other = LanguageModule::tagger_from_layer(
            "tagger",
            &annotated_under(&wider),
            &wider,
            CorpusSelection::of(&corpus).unwrap(),
            "fit-unigram",
            "pos",
        )
        .unwrap();
        assert_ne!(fingerprint, other.fingerprint());
        // Another step: the same content from a different step is a different module.
        let by_other_step = LanguageModule::tagger_from_layer(
            "tagger",
            &corpus,
            &form,
            all,
            "a-different-step",
            "pos",
        )
        .unwrap();
        assert_ne!(fingerprint, by_other_step.fingerprint());
    }

    fn form_with_jj() -> LayerForm {
        form(&[("JJ", "word")])
    }

    fn annotated_under(form: &LayerForm) -> Corpus {
        tagged(form)
    }

    #[test]
    fn the_most_frequent_tag_wins_and_unaccepted_tags_are_not_learned() {
        let form = form(&[]);
        let mut corpus =
            Corpus::from_texts(&["the dog barks", "the dog barks", "the dog barks"]).unwrap();
        // Two annotators disagree about `dog`: NN twice, `ZZ` (not in the tagset) once.
        for (tag, annotator) in [("NN", "a"), ("NN", "b"), ("ZZ", "c")] {
            let tagger = LookupTagger::new(HashMap::from([(s("dog"), s(tag))])).with_default("DT");
            corpus
                .annotate_tags(
                    &WhitespaceTokenizer,
                    &tagger,
                    &form.provenance(annotator, "x").unwrap(),
                )
                .unwrap();
        }

        let module = fit(&corpus, &form, CorpusSelection::of(&corpus).unwrap());

        let ModulePayload::Lexicon { entries, .. } = module.payload() else {
            panic!("a lexicon")
        };
        assert_eq!(entries["dog"], "NN");
    }

    #[test]
    fn a_module_cannot_be_fitted_from_a_corpus_that_has_drifted_or_a_layer_with_no_words() {
        let form = form(&[]);
        let corpus = tagged(&form);
        let selection = CorpusSelection::of(&corpus).unwrap();

        // The Corpus is edited after the selection was taken.
        let edited = Corpus::from_texts(&["the dog barks", "a cat purrs LOUDLY"]).unwrap();
        assert!(matches!(
            LanguageModule::tagger_from_layer("t", &edited, &form, selection.clone(), "fit", "pos"),
            Err(ModuleError::Drifted(_))
        ));
        // A layer that reads whole values has no words to learn.
        let whole = LayerForm::new("ner", tagset(&[]), "word").unwrap();
        assert!(matches!(
            LanguageModule::tagger_from_layer("t", &corpus, &whole, selection, "fit", "ner"),
            Err(ModuleError::LayerHasNoWords(_))
        ));
    }

    #[test]
    fn a_module_notices_when_the_corpus_has_moved_on() {
        let form = form(&[]);
        let corpus = tagged(&form);
        let module = fit(&corpus, &form, CorpusSelection::of(&corpus).unwrap());
        assert!(module.drift(&corpus).unwrap().is_current());

        let edited = Corpus::from_texts(&["the dog barks"]).unwrap();
        let drift = module.drift(&edited).unwrap();
        assert_eq!(drift.missing, BTreeSet::from([s("doc/1")]));
        assert!(!drift.unpinned_layers.is_empty());
    }

    // ---- other kinds ------------------------------------------------------------------------

    #[test]
    fn a_vocabulary_is_fitted_from_the_selected_documents_only() {
        let corpus = Corpus::from_texts(&["the dog barks", "a cat purrs"]).unwrap();
        let all = CorpusSelection::of(&corpus).unwrap();

        let both = LanguageModule::vocabulary_from(
            "v",
            &corpus,
            all.clone(),
            "fit-vocab",
            &WhitespaceTokenizer,
            1,
        )
        .unwrap();
        let first = LanguageModule::vocabulary_from(
            "v",
            &corpus,
            all.only(|fileid| fileid == "doc/0"),
            "fit-vocab",
            &WhitespaceTokenizer,
            1,
        )
        .unwrap();

        // Six words and the `<UNK>` mask; three words and the mask.
        assert_eq!(both.vocabulary().unwrap().len(), 7);
        assert_eq!(first.vocabulary().unwrap().len(), 4);
        assert!(first.vocabulary().unwrap().contains("dog"));
        assert!(!first.vocabulary().unwrap().contains("cat"));
        assert_ne!(both.fingerprint(), first.fingerprint());
    }

    #[test]
    fn a_taxonomy_a_signature_and_an_opaque_module_are_modules_too() {
        let provenance = ModuleProvenance::new(CorpusSelection::default(), "authored", "by hand");
        let taxonomy =
            LanguageModule::from_taxonomy("tags", tagset(&[]), provenance.clone()).unwrap();
        let signature = LanguageModule::from_signature(
            "sig",
            Signature::new(tagset(&[]), []).unwrap(),
            provenance.clone(),
        )
        .unwrap();
        let parser =
            LanguageModule::opaque("parser", ModuleKind::Parser, "abc123", provenance.clone())
                .requiring(Port::new("pos", "N").in_tagset(tagset(&[])));

        assert_eq!(taxonomy.kind().as_str(), "taxonomy");
        assert_eq!(signature.kind().as_str(), "signature");
        assert_eq!(parser.requires()[0].sort, "N");
        // Its Form is part of its identity: the same parser requiring another sort is another module.
        let other = LanguageModule::opaque("parser", ModuleKind::Parser, "abc123", provenance)
            .requiring(Port::new("pos", "V").in_tagset(tagset(&[])));
        assert_ne!(parser.fingerprint(), other.fingerprint());
    }

    // ---- stored form ----------------------------------------------------------------------

    #[test]
    fn every_kind_of_module_survives_its_stored_form_with_its_fingerprint() {
        let form = form(&[]);
        let corpus = tagged(&form);
        let all = CorpusSelection::of(&corpus).unwrap();
        let provenance = ModuleProvenance::new(CorpusSelection::default(), "authored", "by hand");
        let modules = vec![
            fit(&corpus, &form, all.clone()),
            LanguageModule::vocabulary_from(
                "v",
                &corpus,
                all,
                "fit-vocab",
                &WhitespaceTokenizer,
                1,
            )
            .unwrap(),
            LanguageModule::from_taxonomy("tags", tagset(&[]), provenance.clone()).unwrap(),
            LanguageModule::from_signature(
                "sig",
                Signature::new(tagset(&[]), [(s("N"), s("len"), s("word"))]).unwrap(),
                provenance.clone(),
            )
            .unwrap(),
            LanguageModule::opaque("parser", ModuleKind::Parser, "abc", provenance)
                .requiring(Port::new("pos", "N").in_tagset(tagset(&[]))),
        ];

        for module in modules {
            let json = serde_json::to_string(&module.to_record()).unwrap();
            let back = LanguageModule::from_record(serde_json::from_str(&json).unwrap())
                .unwrap_or_else(|e| panic!("{}: {e}", module.id()));
            assert_eq!(back.fingerprint(), module.fingerprint(), "{}", module.id());
            assert_eq!(back.kind(), module.kind());
        }
    }

    #[test]
    fn a_stored_module_that_was_altered_is_refused() {
        let form = form(&[]);
        let corpus = tagged(&form);
        let module = fit(&corpus, &form, CorpusSelection::of(&corpus).unwrap());

        let mut record = module.to_record();
        if let PayloadRecord::Lexicon { entries, .. } = &mut record.payload {
            entries.insert(s("dog"), s("VBZ"));
        }
        // The stored content vouches for the lexicon: it no longer matches what is stored.

        assert!(matches!(
            LanguageModule::from_record(record),
            Err(ModuleError::FingerprintMismatch { .. })
        ));
    }
}
