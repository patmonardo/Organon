//! LogicFrame is the Learning view of Corpus, Language, and Logic.
//!
//! It retains the submitted evidence and Language alongside Logic's judgments,
//! including refusals and proof attempts. Its BaseFrame–MetaFrame Dyad records
//! the stage's appearance and the determination that produced it. Advancing a
//! stage carries these results into the next Begin:End relation.
//!
//! `lf` has its own End:Beginning: [`LogicFrame::lf_end`] fingerprints the Corpus base (Documents with their
//! witnesses, CorpusSpec, layers at their guidelines), Language Structures, admitted modules
//! and their edges, formulas and proofs.

use std::fmt;

use sha2::{Digest, Sha256};

use crate::collections::dataset::base_frame::{gql_ir::AstNode, source_provider::SourceArguments, BaseFrame};
use crate::collections::dataset::core::frame::{ConceptDriver, ConceptFrames, FrameError, Judgment};
use crate::collections::dataset::corpus::{
    Corpus, CorpusError, CorpusFrames, LayerError, LayerForm, DOCUMENT_COL_FILEID,
};
use crate::collections::dataset::feature::featstruct::FeatStruct;
use crate::collections::dataset::language::module::{
    CorpusSelection, FeatureJudgment, LanguageModule,
};
use crate::collections::dataset::language::{Language, LanguageFrames, Structure};
use crate::collections::dataset::logic::{
    Calculus, ConsequenceError, FirstOrder, Formula, Logic, LogicFrames, ModuleRefusal, ProofTrace, Replay,
};
use crate::collections::dataset::meta_frame::{
    MetaFrame, MetaFrameError, MetaFrameMaterialization, StageRecord,
};
use crate::collections::dataset::plan::prep::{JudgmentInput, Subject};
use crate::collections::dataset::model::{MeaningSchema, ModelSpec};
use crate::collections::dataset::plan::{EvalMode, Plan, PlanEnv};
use crate::form::program::ProgramFeature;

/// The declaration scopes the Frame without changing a Document's witness.
fn corpus_base(corpus: &Corpus, selection: &CorpusSelection) -> String {
    let evidence = selection.fingerprint();
    let spec = corpus.spec();
    let mut hash = Sha256::new();
    for value in [&spec.id, &spec.subject, &spec.scope, &evidence] {
        hash.update((value.len() as u64).to_be_bytes());
        hash.update(value.as_bytes());
    }
    if let Some(principle) = spec.principle() {
        // Different interfaces can share a Model ID and readable scope.
        let declaration = (&principle.spec, &principle.seed, principle.force.as_str());
        hash.update(serde_json::to_vec(&declaration).expect("serializable Model declaration"));
    }
    format!("{:x}", hash.finalize())
}

/// The `lf` End: a fingerprint of the Corpus base (Documents with their witnesses, each layer at its
/// guideline), Structures, admitted modules and their edges, formulas and proofs.
pub(crate) fn lf_fingerprint(
    corpus: &Corpus,
    layers: &[LayerForm],
    language: &Language,
    logic: &Logic,
    formulas: &[Formula],
    proofs: &[ProofTrace],
) -> Result<String, LogicFrameError> {
    let mut selection = CorpusSelection::of(corpus)?;
    for form in layers {
        selection = selection.pinning(form)?;
    }
    let mut hasher = Sha256::new();
    hasher.update(format!("corpus {}\n", corpus_base(corpus, &selection)).as_bytes());
    for id in language.structures().keys() {
        hasher.update(format!("structure {id}\n"));
    }
    hasher.update(format!("logic {}\n", logic.fingerprint()).as_bytes());
    for formula in formulas {
        hasher.update(format!("formula {} {}\n", formula.kind.as_str(), formula.text).as_bytes());
    }
    for proof in proofs {
        hasher.update(
            format!(
                "proof {} {} {} {} {} {} {}\n",
                proof.layer,
                proof.guideline,
                proof.goal,
                proof.calculus.as_str(),
                proof.disjoint,
                proof.proved,
                proof.premises
            )
            .as_bytes(),
        );
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// Prove again, over the Corpus and layer Forms as they are, what `proof` proved (or failed to).
pub(crate) fn replay_proof(
    corpus: &Corpus,
    layers: &[LayerForm],
    proof: &ProofTrace,
) -> Result<Replay, LogicFrameError> {
    let form = layers
        .iter()
        .find(|form| form.layer() == proof.layer)
        .ok_or_else(|| LogicFrameError::UnknownLayer(proof.layer.clone()))?;
    let guideline = form.guideline_version()?;
    if guideline != proof.guideline {
        return Ok(Replay::Stale { found: guideline });
    }
    let reading = FirstOrder::of(&Corpus::judge(corpus, form)?, proof.disjoint)?;
    Ok(proof.replay(&reading)?)
}

/// A LogicFrame that cannot be built or advanced.
#[derive(Debug)]
pub enum LogicFrameError {
    MetaFrame(MetaFrameError),
    Corpus(CorpusError),
    Layer(LayerError),
    Consequence(ConsequenceError),
    /// Continuation requires the completed MetaFrame stage.
    MissingMaterialization,
    /// The MetaFrame's full input is not the Corpus's working Dataset.
    SourceMismatch {
        corpus: String,
        plan: String,
    },
    /// A Feature cannot be lifted as a Corpus-grounded judgment.
    FeatureBridge(String),
    /// A layer was named that this LogicFrame has no Form for.
    UnknownLayer(String),
}

impl fmt::Display for LogicFrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MetaFrame(e) => write!(f, "logic frame: {e}"),
            Self::Corpus(e) => write!(f, "logic frame: {e}"),
            Self::Layer(e) => write!(f, "logic frame: {e}"),
            Self::Consequence(e) => write!(f, "logic frame: {e}"),
            Self::MissingMaterialization => {
                write!(f, "logic frame: continuation requires a realized MetaFrame")
            }
            Self::SourceMismatch { corpus, plan } => write!(
                f,
                "logic frame: MetaFrame Plan source {plan} differs from Corpus Dataset {corpus}"
            ),
            Self::FeatureBridge(reason) => write!(f, "logic frame: feature bridge: {reason}"),
            Self::UnknownLayer(layer) => {
                write!(f, "logic frame: no Form was declared for layer `{layer}`")
            }
        }
    }
}

impl std::error::Error for LogicFrameError {}

impl From<MetaFrameError> for LogicFrameError {
    fn from(e: MetaFrameError) -> Self {
        Self::MetaFrame(e)
    }
}
impl From<CorpusError> for LogicFrameError {
    fn from(e: CorpusError) -> Self {
        Self::Corpus(e)
    }
}
impl From<ConsequenceError> for LogicFrameError {
    fn from(e: ConsequenceError) -> Self {
        Self::Consequence(e)
    }
}
impl From<LayerError> for LogicFrameError {
    fn from(e: LayerError) -> Self {
        Self::Layer(e)
    }
}

/// The key Dyad: an appearance and the determination that made it. Neither is discarded.
#[derive(Debug, Clone)]
pub struct Dyad<BF = BaseFrame, MF = MetaFrame> {
    appearance: BF,
    determination: MF,
}

impl<BF, MF> Dyad<BF, MF> {
    pub fn new(appearance: BF, determination: MF) -> Self {
        Self {
            appearance,
            determination,
        }
    }

    /// The BaseFrame side: what appeared.
    pub fn appearance(&self) -> &BF {
        &self.appearance
    }

    /// The MetaFrame side: what determined it.
    pub fn determination(&self) -> &MF {
        &self.determination
    }

    pub fn into_parts(self) -> (BF, MF) {
        (self.appearance, self.determination)
    }
}

/// The root container of a Dyad, with the triad it yields: `<Corpus, Language, Logic>`.
#[derive(Debug, Clone)]
pub struct LogicFrame<BF = BaseFrame, MF = MetaFrame> {
    dyad: Dyad<BF, MF>,
    /// Every stage of the chain so far, this one last.
    history: Vec<StageRecord>,
    corpus: Corpus,
    /// The Forms of the Corpus's annotation layers.
    layers: Vec<LayerForm>,
    /// The Language modules, as given.
    language: Language,
    /// What the Logic admitted of them, and its refusals.
    logic: Logic,
    refused: Vec<ModuleRefusal>,
    formulas: Vec<Formula>,
    /// The attempts to prove the formulas from a layer, each replayable.
    proofs: Vec<ProofTrace>,
    /// The `lf` Beginning: where the previous stage's `lf` ended, or the Corpus's base for the first.
    beginning: String,
    /// The realized stage this Dyad came from, kept so the stage can be written to `.frame/`.
    realized: Option<MetaFrameMaterialization>,
}

/// Select one member of LogicFrame's Corpus–Language–Logic triad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogicFrameComponent {
    Corpus,
    Language,
    Logic,
}

impl<BF, MF> LogicFrame<BF, MF> {
    /// A snapshot using the same Component adapters that define persisted
    /// Objects. Calling this neither saves nor advances the LogicFrame.
    pub fn component_frames(
        &self,
        component: LogicFrameComponent,
    ) -> Result<ConceptFrames, FrameError> {
        match component {
            LogicFrameComponent::Corpus => {
                CorpusFrames::new(self.corpus().clone(), self.layers().to_vec()).frames()
            }
            LogicFrameComponent::Language => self.language().frames(),
            LogicFrameComponent::Logic => LogicFrames::of(
                self.logic(),
                self.refused_modules(),
                self.formulas().to_vec(),
                self.proofs().to_vec(),
            )
            .frames(),
        }
    }

    /// Read a Component-owned graph interpretation through the shared Frame
    /// query API. The returned BaseFrame holds query results and their Path.
    pub fn query_component(
        &self,
        component: LogicFrameComponent,
        view: &str,
        query: AstNode,
        args: Option<&SourceArguments>,
    ) -> Result<BaseFrame, FrameError> {
        let frames = self.component_frames(component)?;
        match component {
            LogicFrameComponent::Corpus => frames.query::<CorpusFrames>(view, query, args),
            LogicFrameComponent::Language => frames.query::<LanguageFrames>(view, query, args),
            LogicFrameComponent::Logic => frames.query::<LogicFrames>(view, query, args),
        }
    }
}

impl<BF, MF> LogicFrame<BF, MF> {
    pub fn dyad(&self) -> &Dyad<BF, MF> {
        &self.dyad
    }

    /// Every stage of the chain so far, this one last.
    pub fn history(&self) -> &[StageRecord] {
        &self.history
    }

    pub fn corpus(&self) -> &Corpus {
        &self.corpus
    }

    pub fn layers(&self) -> &[LayerForm] {
        &self.layers
    }

    /// Language as given, including modules Logic may have refused.
    pub fn language(&self) -> &Language {
        &self.language
    }

    pub fn logic(&self) -> &Logic {
        &self.logic
    }

    /// The modules the Logic refused, with their grounds.
    pub fn refused_modules(&self) -> &[ModuleRefusal] {
        &self.refused
    }

    pub fn formulas(&self) -> &[Formula] {
        &self.formulas
    }

    /// Add formulas (first-order forms read from Program Features).
    pub fn ingest_formulas<I>(&mut self, features: I)
    where
        I: IntoIterator<Item = ProgramFeature>,
    {
        self.formulas
            .extend(features.into_iter().map(Formula::from));
    }

    /// Read each formula with NLTK's logic parser; how many parsed.
    pub fn parse_formulas(&mut self) -> usize {
        Logic::parse_formulas(&mut self.formulas)
    }

    /// The proof attempts made so far, each replayable.
    pub fn proofs(&self) -> &[ProofTrace] {
        &self.proofs
    }

    /// A declared layer read as a first-order model: its tokens, its sorts as predicates, the tagset
    /// as axioms. See [`FirstOrder`].
    pub fn first_order(&self, layer: &str, disjoint: bool) -> Result<FirstOrder, LogicFrameError> {
        let form = self
            .layers
            .iter()
            .find(|form| form.layer() == layer)
            .ok_or_else(|| LogicFrameError::UnknownLayer(layer.to_string()))?;
        Ok(FirstOrder::of(
            &Corpus::judge(&self.corpus, form)?,
            disjoint,
        )?)
    }

    /// Try to prove each parsed formula from `layer` (its facts and its tagset), keeping every
    /// attempt, proved or not; these replace the proofs made before. A formula that did not parse is
    /// no claim and is skipped. Returns the new proofs.
    pub fn prove_formulas(
        &mut self,
        layer: &str,
        calculus: Calculus,
        disjoint: bool,
    ) -> Result<&[ProofTrace], LogicFrameError> {
        let reading = self.first_order(layer, disjoint)?;
        self.proofs = Logic::prove_formulas(&reading, &self.formulas, calculus)?;
        Ok(&self.proofs)
    }

    /// Check every proof again against the Corpus and layer Forms as they are now.
    pub fn replay_proofs(&self) -> Result<Vec<Replay>, LogicFrameError> {
        self.proofs
            .iter()
            .map(|proof| replay_proof(&self.corpus, &self.layers, proof))
            .collect()
    }

    /// Carry the proofs of an earlier stage into this one: those that replay over this stage's Corpus
    /// are kept, and the rest are left behind in the stage that made them (its `lf` record still has them).
    pub(crate) fn with_proofs(mut self, proofs: Vec<ProofTrace>) -> Self {
        self.proofs = proofs
            .into_iter()
            .filter(|proof| {
                matches!(
                    replay_proof(&self.corpus, &self.layers, proof),
                    Ok(Replay::Holds)
                )
            })
            .collect();
        self
    }

    /// The `lf` Beginning of this stage.
    pub fn lf_beginning(&self) -> &str {
        &self.beginning
    }

    /// The End includes the Corpus declaration and witnesses, Language Structures,
    /// admitted modules and their edges, formulas and proof attempts.
    pub fn lf_end(&self) -> Result<String, LogicFrameError> {
        lf_fingerprint(
            &self.corpus,
            &self.layers,
            &self.language,
            &self.logic,
            &self.formulas,
            &self.proofs,
        )
    }

    /// The realized stage this LogicFrame's Dyad came from, if it was made by `build`, `open` or `then`.
    pub fn realized(&self) -> Option<&MetaFrameMaterialization> {
        self.realized.as_ref()
    }

    /// Build a Language Structure from an admitted, fully realized Feature.
    pub fn structure_from_feature(&self, feature: &str) -> Result<Structure, LogicFrameError> {
        let realized = self.realized.as_ref().ok_or_else(|| {
            LogicFrameError::FeatureBridge("this frame has no realized MetaFrame".into())
        })?;
        if realized.mode() != EvalMode::Fit {
            return Err(LogicFrameError::FeatureBridge(
                "a complete Fit stage is required".into(),
            ));
        }
        if !realized.admission().is_admitted(feature) {
            return Err(LogicFrameError::FeatureBridge(format!(
                "Feature `{feature}` was not admitted"
            )));
        }
        let produces_column = realized.meta_frame().essence().features.iter().any(|mark| {
            mark.feature.name() == Some(feature)
                && mark
                    .feature
                    .added_columns()
                    .iter()
                    .any(|name| name == feature)
        });
        if !produces_column {
            return Err(LogicFrameError::FeatureBridge(format!(
                "Feature `{feature}` does not produce a column of that name"
            )));
        }
        let column = realized
            .base_ref()
            .node()
            .keyed_column(DOCUMENT_COL_FILEID, feature)
            .map_err(LogicFrameError::FeatureBridge)?;
        let selection = CorpusSelection::of(&self.corpus)?;
        let values = column.values;
        if let Some(fileid) = values.keys().find(|id| !selection.documents().contains_key(*id)) {
            return Err(LogicFrameError::FeatureBridge(format!(
                "realized row `{fileid}` has no Corpus witness"
            )));
        }
        if values.len() != selection.documents().len() {
            return Err(LogicFrameError::FeatureBridge(
                "realized Feature does not cover every Corpus document".into(),
            ));
        }
        let stage = realized
            .history()
            .last()
            .expect("realized stage has history");
        let judgment = FeatureJudgment {
            model: stage.model.clone(),
            feature: feature.to_string(),
            stage_end: stage.end.clone(),
            data_type: column.data_type,
            values,
            inference: None,
        };
        let featstruct = realized
            .meta_frame()
            .judgment(feature)
            .and_then(|prepared| prepared.featstruct.clone());
        Ok(Structure::from_realized_feature(featstruct, judgment, selection))
    }

    /// Infer a broader sort from an admitted row Feature judgment and the
    /// realized Corpus rows. Logic owns the rule; this Frame supplies the
    /// MetaFrame mark, Form, and document-indexed attribute witnesses.
    pub fn infer_feature_subsort(
        &self,
        premise_id: &str,
        general_sort: &str,
        output_id: &str,
        output_feature: &str,
    ) -> Result<LanguageModule, LogicFrameError> {
        let premise = self.logic.module(premise_id).ok_or_else(|| {
            LogicFrameError::FeatureBridge(format!("premise `{premise_id}` is not admitted"))
        })?;
        let judgment = premise.feature_judgment().ok_or_else(|| {
            LogicFrameError::FeatureBridge(format!("`{premise_id}` is not a Feature judgment"))
        })?;
        let realized = self.realized.as_ref().ok_or_else(|| {
            LogicFrameError::FeatureBridge("this frame has no realized MetaFrame".into())
        })?;
        let current = self.structure_from_feature(&judgment.feature)?
            .module(premise_id).expect("realized Structure produces a module");
        if current.feature_judgment() != Some(judgment) {
            return Err(LogicFrameError::FeatureBridge(
                "the admitted premise differs from the current MetaFrame judgment".into(),
            ));
        }
        let row_judgment = realized
            .admitted_row_judgment(&judgment.feature)
            .map_err(LogicFrameError::FeatureBridge)?;
        let attribute = row_judgment.attribute;
        let specific_sort = row_judgment.sort;
        let taxonomy = row_judgment.taxonomy;
        let witnesses = realized
            .base_ref()
            .node()
            .keyed_column(DOCUMENT_COL_FILEID, &attribute)
            .map_err(LogicFrameError::FeatureBridge)?;
        self.logic
            .infer_subsort(
                premise_id,
                output_id,
                output_feature,
                &attribute,
                &specific_sort,
                general_sort,
                taxonomy,
                &witnesses.values,
            )
            .map_err(LogicFrameError::FeatureBridge)
    }

    /// Give the Logic these Language modules: it admits those whose requirements are met, in a type
    /// they accept, by admitted modules and whose base is still this Corpus, and refuses the rest with
    /// their grounds. Replace the submitted modules, retaining independent Structures.
    /// Use `admit_language` to replace the whole Language.
    pub fn admit_modules(
        &mut self,
        modules: Vec<LanguageModule>,
    ) -> Result<&[ModuleRefusal], CorpusError> {
        self.admit_language(self.language.with_modules(modules))
    }

    /// Judge a Language under this Corpus while retaining every submitted module,
    /// including those Logic refuses.
    pub fn admit_language(
        &mut self,
        language: Language,
    ) -> Result<&[ModuleRefusal], CorpusError> {
        let admission = Logic::judge(&language, &self.corpus)?;
        self.language = language;
        self.logic = admission.logic;
        self.refused = admission.refused;
        Ok(&self.refused)
    }

    /// Declare the Form of an annotation layer of the Corpus.
    pub fn with_layer_form(mut self, form: LayerForm) -> Self {
        self.layers
            .retain(|existing| existing.layer() != form.layer());
        self.layers.push(form);
        self
    }
}

impl LogicFrame<BaseFrame, MetaFrame> {
    /// Set up a LogicFrame: the Corpus's working Dataset is the source, `plan` composes the Plan over
    /// it, the MetaFrame is built from the Model and its marked Features, and the Dyad is realized.
    pub fn build(
        corpus: Corpus,
        spec: ModelSpec,
        seed: Option<FeatStruct>,
        marks: Vec<JudgmentInput>,
        plan: impl FnOnce(Plan) -> Plan,
        env: &PlanEnv,
        mode: EvalMode,
    ) -> Result<Self, LogicFrameError> {
        let source = Plan::from_dataset(corpus.dataset().clone());
        let meta_frame = MetaFrame::build(spec, seed, marks, plan(source))?;
        Self::open(corpus, meta_frame, env, mode)
    }

    /// Realize an existing MetaFrame as the Dyad of a new LogicFrame over `corpus`. If the appearance
    /// still carries the Documents' `fileid` and `text`, the Corpus is revised to follow it.
    pub fn open(
        corpus: Corpus,
        meta_frame: MetaFrame,
        env: &PlanEnv,
        mode: EvalMode,
    ) -> Result<Self, LogicFrameError> {
        let beginning = corpus_base(&corpus, &CorpusSelection::of(&corpus)?);
        Self::realize(
            corpus,
            Vec::new(),
            Language::new(),
            Vec::new(),
            beginning,
            meta_frame,
            env,
            mode,
        )
    }

    pub(crate) fn realize(
        corpus: Corpus,
        layers: Vec<LayerForm>,
        language: Language,
        formulas: Vec<Formula>,
        beginning: String,
        meta_frame: MetaFrame,
        env: &PlanEnv,
        mode: EvalMode,
    ) -> Result<Self, LogicFrameError> {
        let expected_source = corpus.source_fingerprint();
        let materialization = meta_frame
            .materialize_over(env, mode, Some(&expected_source))
            .map_err(|error| match error {
                MetaFrameError::SourceMismatch { expected, actual } => {
                    LogicFrameError::SourceMismatch {
                        corpus: expected,
                        plan: actual,
                    }
                }
                other => LogicFrameError::MetaFrame(other),
            })?;
        Self::assemble(corpus, layers, language, formulas, beginning, materialization)
    }

    /// Take up an already executed stage without running its Plan a second time.
    /// Compare the full input, even when the two previews would be identical.
    pub fn from_materialization(
        corpus: Corpus,
        stage: MetaFrameMaterialization,
        language: Language,
    ) -> Result<Self, LogicFrameError> {
        let expected = corpus.source_fingerprint();
        if expected != stage.source_fingerprint {
            return Err(LogicFrameError::SourceMismatch {
                corpus: expected,
                plan: stage.source_fingerprint,
            });
        }
        let beginning = corpus_base(&corpus, &CorpusSelection::of(&corpus)?);
        Self::assemble(corpus, Vec::new(), language, Vec::new(), beginning, stage)
    }

    fn assemble(
        corpus: Corpus,
        layers: Vec<LayerForm>,
        language: Language,
        formulas: Vec<Formula>,
        beginning: String,
        materialization: MetaFrameMaterialization,
    ) -> Result<Self, LogicFrameError> {
        let history = materialization.history().to_vec();
        let corpus = corpus.follow_appearance(materialization.appearance())?;
        let admission = Logic::judge(&language, &corpus)?;
        Ok(Self {
            // The appearance member of the Dyad is the Base: the Dataset is the client around it.
            dyad: Dyad::new(materialization.base(), materialization.meta_frame().clone()),
            realized: Some(materialization),
            history,
            corpus,
            layers,
            language,
            logic: admission.logic,
            refused: admission.refused,
            formulas,
            proofs: Vec::new(),
            beginning,
        })
    }

    /// The Persistent Model of this stage: the Model, its Form, and the essence its doing evidenced.
    pub fn essence(&self) -> Option<&FeatStruct> {
        self.history
            .last()
            .and_then(|record| record.essence.as_ref())
    }

    /// Extend a copy of this Model's Form with the Boolean attribute provided
    /// by an admitted, witnessed row judgment. Leaves this stage unchanged.
    pub fn form_from_module(&self, id: &str) -> Result<MeaningSchema, LogicFrameError> {
        let stage = self.realized().ok_or(LogicFrameError::MissingMaterialization)?;
        if stage.mode() != EvalMode::Fit {
            return Err(LogicFrameError::FeatureBridge("a complete Fit stage is required".into()));
        }
        let meta = stage.meta_frame();
        super::form_from_module(
            id, &self.logic, &self.corpus, stage.base_ref().node(), meta.model_anchor(), meta.schema(),
            |name| {
                let mark = meta.judgment(name)?;
                if mark.subject != Subject::Row || !stage.admission().is_admitted(name)
                    || !mark.feature.added_columns().iter().any(|column| column == name)
                {
                    return None;
                }
                mark.featstruct.as_ref()
            },
        )
    }

    /// Apply the returned Form before judging the next stage's Features.
    pub fn then_from_module(
        &self,
        id: &str,
        spec: ModelSpec,
        marks: Vec<JudgmentInput>,
        plan: impl FnOnce(Plan) -> Plan,
        env: &PlanEnv,
        mode: EvalMode,
    ) -> Result<Self, LogicFrameError> {
        let form = self.form_from_module(id)?;
        let stage = self.realized().ok_or(LogicFrameError::MissingMaterialization)?;
        self.advance(stage.then(spec, marks, plan)?.with_schema(form), env, mode)
    }

    /// The closure step: this appearance is the source of the next MetaFrame, the next Model begins
    /// from the essence this stage evidenced and carries the Form and seed force.
    /// The Corpus follows the new appearance. The Language modules are carried and the Logic admits them again against
    /// the revised Corpus (one whose base the Corpus has left is refused as stale). The new `lf`
    /// Beginning is this stage's `lf` End.
    pub fn then(
        &self,
        spec: ModelSpec,
        marks: Vec<JudgmentInput>,
        plan: impl FnOnce(Plan) -> Plan,
        env: &PlanEnv,
        mode: EvalMode,
    ) -> Result<Self, LogicFrameError> {
        let next = self
            .realized()
            .ok_or(LogicFrameError::MissingMaterialization)?
            .then(spec, marks, plan)?;
        self.advance(next, env, mode)
    }

    fn advance(&self, next: MetaFrame, env: &PlanEnv, mode: EvalMode) -> Result<Self, LogicFrameError> {
        Ok(Self::realize(
            self.corpus.clone(),
            self.layers.clone(),
            self.language.clone(),
            self.formulas.clone(),
            self.lf_end()?,
            next,
            env,
            mode,
        )?
        .with_proofs(self.proofs.clone()))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::collections::dataframe::{col, lit};
    use crate::collections::dataset::core::frame::{Concept, Grounded};
    use crate::collections::dataset::core::taxonomy::Taxonomy;
    use crate::collections::dataset::corpus::ValueReading;
    use crate::collections::dataset::feature::featstruct::parse_featstruct;
    use crate::collections::dataset::feature::Feature;
    use crate::collections::dataset::language::module::Port;
    use crate::collections::dataset::language::tagger::LookupTagger;
    use crate::collections::dataset::language::tokenizer::WhitespaceTokenizer;
    use crate::collections::dataset::language::ModuleKind;
    use crate::collections::dataset::logic::ModuleRefusalReason;
    use crate::collections::dataset::model::builder::FormBuilder;
    use crate::collections::dataset::model::{ModelId, ModelKind, ModelView};
    use crate::form::program::ProgramFeatureKind;

    fn s(text: &str) -> String {
        text.to_string()
    }

    fn spec(id: &str) -> ModelSpec {
        ModelSpec {
            id: ModelId(id.to_string()),
            kind: ModelKind::FeatureModel,
            input: ModelView::Features,
            output: ModelView::Features,
            description: None,
        }
    }

    fn adds(name: &str, expr: crate::collections::dataframe::GDSExpr) -> JudgmentInput {
        JudgmentInput::contingent(Feature::additive(name,
            expr,
        ))
    }

    fn form() -> LayerForm {
        let tagset = Taxonomy::from_edges(
            [
                ("N", "word"),
                ("V", "word"),
                ("DET", "word"),
                ("NN", "N"),
                ("VBZ", "V"),
                ("DT", "DET"),
            ]
            .map(|(a, b)| (s(a), s(b))),
        )
        .unwrap();
        LayerForm::new("pos", tagset, "word")
            .unwrap()
            .with_reading(ValueReading::After('/'))
    }

    fn tagged(form: &LayerForm) -> Corpus {
        let mut corpus = Corpus::from_texts(&["the dog barks", "a cat purrs"]).unwrap();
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
                &form.provenance("lookup", "d").unwrap(),
            )
            .unwrap();
        corpus
    }

    fn frame(form: &LayerForm) -> LogicFrame {
        LogicFrame::build(
            tagged(form),
            spec("model:curation"),
            None,
            vec![adds("chars", col("text").str().len_chars())],
            |plan| plan,
            &PlanEnv::new(),
            EvalMode::Fit,
        )
        .expect("a LogicFrame")
        .with_layer_form(form.clone())
    }

    fn tagger_module(frame: &LogicFrame, form: &LayerForm) -> LanguageModule {
        LanguageModule::tagger_from_layer(
            "tagger",
            frame.corpus(),
            form,
            CorpusSelection::of(frame.corpus()).unwrap(),
            "fit-unigram",
            "pos",
        )
        .unwrap()
    }

    #[test]
    fn open_refuses_a_metaframe_sourced_from_another_corpus() {
        let corpus = Corpus::from_texts(&["the dog barks"]).unwrap();
        let other = Corpus::from_texts(&["a cat purrs"]).unwrap();
        let meta = MetaFrame::build(
            spec("model:foreign"),
            None,
            vec![adds("chars", col("text").str().len_chars())],
            Plan::from_dataset(other.dataset().clone()),
        )
        .unwrap();

        assert!(matches!(
            LogicFrame::open(corpus, meta, &PlanEnv::new(), EvalMode::Fit),
            Err(LogicFrameError::SourceMismatch { corpus, plan }) if corpus != plan
        ));
    }

    #[test]
    fn open_checks_a_bound_plan_source_before_previewing() {
        let corpus = Corpus::from_texts(&["the dog barks", "a cat purrs"]).unwrap();
        let other = Corpus::from_texts(&["the dog barks", "different text"]).unwrap();
        let meta = MetaFrame::build(
            spec("model:bound"),
            None,
            vec![adds("chars", col("text").str().len_chars())],
            Plan::from_var("source"),
        )
        .unwrap();
        let foreign = PlanEnv::new()
            .bind_dataset("source", other.dataset().clone())
            .with_preview_rows(1);
        assert!(matches!(
            LogicFrame::open(corpus.clone(), meta.clone(), &foreign, EvalMode::Preview),
            Err(LogicFrameError::SourceMismatch { .. })
        ));

        let own = PlanEnv::new()
            .bind_dataset("source", corpus.dataset().clone())
            .with_preview_rows(1);
        let frame = LogicFrame::open(corpus, meta, &own, EvalMode::Preview).unwrap();
        assert_eq!(frame.dyad().appearance().row_count(), 1);
    }

    #[test]
    fn a_logic_frame_is_built_around_its_dyad() {
        let frame = frame(&form());

        // The Dyad: what appeared, and what determined it. Neither is dropped.
        assert_eq!(
            frame.dyad().appearance().column_names(),
            ["fileid", "text", "chars"]
        );
        assert_eq!(
            frame.dyad().determination().model_anchor(),
            "model:curation"
        );
        assert_eq!(frame.history().len(), 1);
        // The Corpus follows the appearance, and the lf chain begins at the Corpus's base.
        assert_eq!(frame.corpus().document_count(), 2);
        let selection = CorpusSelection::of(frame.corpus()).unwrap();
        assert_eq!(frame.lf_beginning(), corpus_base(frame.corpus(), &selection));
        assert_ne!(frame.lf_beginning(), selection.fingerprint());
        assert_eq!(frame.logic().spec().corpus_id(), Some(frame.corpus().conceive().spec.id.as_str()));
        assert!(frame.essence().is_none());
    }

    #[test]
    fn an_admitted_feature_becomes_a_replayable_language_judgment() {
        let mut frame = frame(&form());
        let structure = frame.structure_from_feature("chars").unwrap();
        let subset = structure.module_where("first", |id| id == "doc/0").unwrap();
        assert_eq!(subset.feature_judgment().unwrap().values.len(), 1);
        assert!(subset.feature_judgment().unwrap().values.contains_key("doc/0"));
        assert_eq!(structure.feature_judgment().unwrap().values.len(), 2);
        let language = Language::from_modules(vec![subset]);
        let submitted = language.conceive();
        assert_eq!(submitted.modules[0].id(), "first");
        let admission = Logic::judge(&language, frame.corpus()).unwrap();
        let admitted = admission.logic.conceive();
        assert_eq!(admitted.modules[0].id(), submitted.modules[0].id());
        assert_eq!(
            admission.scope().corpus_id(),
            Some(frame.corpus().spec().id.as_str())
        );
        assert_eq!(
            admission.ground().dependencies.nodes().map(String::as_str).collect::<Vec<_>>(),
            ["first"]
        );
        assert!(frame.admit_language(language).unwrap().is_empty());
        let module = frame
            .structure_from_feature("chars").map(|structure| structure.module("document-lengths").expect("realized Structure produces a module"))
            .unwrap();
        let judgment = module.feature_judgment().unwrap();
        assert_eq!(judgment.model, "model:curation");
        assert_eq!(judgment.feature, "chars");
        assert_eq!(judgment.values.len(), 2);
        let witnesses = frame.corpus().document_witnesses().unwrap();
        assert_eq!(
            judgment.values.keys().collect::<Vec<_>>(),
            witnesses.keys().collect::<Vec<_>>()
        );
        assert_eq!(module.to_record().fingerprint, module.fingerprint());
        assert_eq!(
            LanguageModule::from_record(module.to_record())
                .unwrap()
                .feature_judgment(),
            Some(judgment)
        );
        let mut altered = module.to_record();
        let crate::collections::dataset::language::module::PayloadRecord::FeatureJudgment(held) =
            &mut altered.payload
        else {
            unreachable!()
        };
        held.values.insert("doc/0".into(), Some("forged".into()));
        assert!(LanguageModule::from_record(altered).is_err());
        assert!(frame.admit_modules(vec![module]).unwrap().is_empty());
        assert_eq!(frame.logic().modules().len(), 1);
        assert!(matches!(
            frame.structure_from_feature("text").map(|structure| structure.module("forged").expect("realized Structure produces a module")),
            Err(LogicFrameError::FeatureBridge(_))
        ));

        let corpus = Corpus::from_texts(&["the dog barks", "a cat purrs"]).unwrap();
        let preview = LogicFrame::build(
            corpus,
            spec("model:preview"),
            None,
            vec![adds("chars", col("text").str().len_chars())],
            |plan| plan,
            &PlanEnv::new().with_preview_rows(1),
            EvalMode::Preview,
        )
        .unwrap();
        assert!(matches!(
            preview.structure_from_feature("chars").map(|structure| structure.module("partial").expect("realized Structure produces a module")),
            Err(LogicFrameError::FeatureBridge(_))
        ));
    }

    #[test]
    fn admitted_dog_judgment_infers_mammal_across_the_frame_boundary() {
        let corpus = Corpus::from_texts(&["dog", "cat", "dog"]).unwrap();
        let mut form = FormBuilder::new();
        form.root_sort("animal").unwrap();
        form.sort_under("mammal", "animal").unwrap();
        form.sort_under("dog", "mammal").unwrap();
        form.sort_under("cat", "mammal").unwrap();
        form.license_sort("text", "animal").unwrap();
        let mark = JudgmentInput::optional(
            Feature::additive("is_dog",
                col("text").eq(lit("dog")),
            ),
            parse_featstruct("[text='dog']").unwrap(),
        )
        .of_each_row();
        let meta = MetaFrame::build(
            spec("model:animals"),
            None,
            vec![mark],
            Plan::from_dataset(corpus.dataset().clone()),
        )
        .unwrap()
        .with_schema(form.build().unwrap());
        let mut frame = LogicFrame::open(corpus, meta, &PlanEnv::new(), EvalMode::Fit).unwrap();
        let target = frame.structure_from_feature("is_dog").unwrap();
        let interpretation = Language::judge(&target, "Dog").unwrap();
        assert_eq!(interpretation.ground().feature, "is_dog");
        assert_eq!(interpretation.scope().documents().len(), 3);
        use crate::collections::dataset::Syllogism;
        let exists = Language::infer(interpretation, "exists x.Dog(x)").unwrap();
        assert!(*exists.conclusion());
        let interpretation = exists.into_parts().0;
        assert!(Logic::satisfies_unary(&interpretation, "exists x.-Dog(x)").unwrap());
        assert!(!Logic::satisfies_unary(&interpretation, "all x.Dog(x)").unwrap());
        assert!(Logic::satisfies_unary(&interpretation, "Dog(x)").is_err());
        assert!(Logic::satisfies_unary(
            &interpretation,
            "exists x.(Dog(x) | Cat(x))",
        ).is_err());

        let mut incomplete = interpretation.judgment().clone();
        incomplete.values.insert("doc/1".into(), None);
        let incomplete = Structure::from_realized_feature(
            None, incomplete, interpretation.selection().clone(),
        );
        assert!(matches!(
            Language::judge(&incomplete, "Dog"),
            Err(crate::collections::dataset::language::InterpretationError::Undetermined(id))
                if id == "doc/1"
        ));
        let schema = frame.dyad().determination().schema().unwrap();
        let mammal = Structure::new(parse_featstruct("[text='mammal']").unwrap());
        assert_eq!(Logic::evaluate_structure(schema, &target, &mammal), Ok(target.clone()));
        let cat = Structure::new(parse_featstruct("[text='cat']").unwrap());
        assert_eq!(
            Logic::evaluate_structure(schema, &target, &cat),
            Err(crate::collections::dataset::logic::StructureRefusal::Conflict)
        );
        assert!(frame.language().modules().is_empty());
        assert!(matches!(
            frame.infer_feature_subsort("dogs", "mammal", "mammals", "is_mammal"),
            Err(LogicFrameError::FeatureBridge(_))
        ));
        let premise = frame.structure_from_feature("is_dog").map(|structure| structure.module("dogs").expect("realized Structure produces a module")).unwrap();
        assert!(frame
            .admit_modules(vec![premise.clone()])
            .unwrap()
            .is_empty());
        let inferred = frame
            .infer_feature_subsort("dogs", "mammal", "mammals", "is_mammal")
            .unwrap();
        let values = &inferred.feature_judgment().unwrap().values;
        let rule = inferred.feature_judgment().unwrap().inference.as_ref().unwrap();
        assert_eq!(rule.premise_id, "dogs");
        assert_eq!(rule.attribute, "text");
        assert_eq!(rule.specific, "dog");
        assert_eq!(rule.general, "mammal");
        assert_eq!(values.get("doc/0"), Some(&Some("true".into())));
        assert_eq!(values.get("doc/1"), Some(&None));
        assert_eq!(values.get("doc/2"), Some(&Some("true".into())));
        assert_eq!(inferred.requires()[0].attribute, "is_dog");
        assert!(matches!(
            frame.infer_feature_subsort("dogs", "cat", "cats", "is_cat"),
            Err(LogicFrameError::FeatureBridge(_))
        ));
        assert_eq!(
            LanguageModule::from_record(inferred.to_record())
                .unwrap()
                .feature_judgment(),
            inferred.feature_judgment()
        );
        assert!(frame
            .admit_modules(vec![premise, inferred])
            .unwrap()
            .is_empty());
        assert!(frame.logic().upstream("mammals").contains("dogs"));
    }

    #[test]
    fn the_lf_end_changes_with_the_modules_the_formulas_and_the_corpus_base() {
        let form = form();
        let mut frame = frame(&form);
        let empty = frame.lf_end().unwrap();
        assert_eq!(empty, frame.lf_end().unwrap());

        let module = tagger_module(&frame, &form);
        assert!(frame
            .admit_modules(vec![module.clone()])
            .unwrap()
            .is_empty());
        let with_module = frame.lf_end().unwrap();
        assert_ne!(empty, with_module);
        assert_eq!(frame.logic().modules().len(), 1);

        frame.ingest_formulas(vec![ProgramFeature::new(
            ProgramFeatureKind::Judgment,
            "all x. (dog(x) -> animal(x))".to_string(),
            "test".to_string(),
        )]);
        assert_eq!(frame.parse_formulas(), 1);
        assert_ne!(with_module, frame.lf_end().unwrap());
    }

    #[test]
    fn modules_the_logic_cannot_admit_are_refused_and_kept() {
        let form = form();
        let mut frame = frame(&form);
        let tagger = tagger_module(&frame, &form);
        let parser = LanguageModule::opaque(
            "parser",
            ModuleKind::Parser,
            "v1",
            crate::collections::dataset::language::module::ModuleProvenance::new(
                CorpusSelection::default(),
                "authored",
                "by hand",
            ),
        )
        .requiring(Port::new("pos", "N").in_tagset(form.taxonomy().clone()));

        let refused = frame
            .admit_language(Language::from_modules(vec![tagger, parser]))
            .unwrap()
            .to_vec();

        assert_eq!(refused.len(), 1);
        assert_eq!(refused[0].reason, ModuleRefusalReason::IllTyped);
        assert_eq!(frame.language().modules().len(), 2);
        assert_eq!(frame.logic().modules().len(), 1);
    }

    #[test]
    fn then_advances_the_chain_and_carries_the_modules_the_corpus_still_supports() {
        let form = form();
        let mut one = frame(&form);
        let module = tagger_module(&one, &form);
        one.admit_modules(vec![module]).unwrap();

        // A stage that keeps every document: the module's base still holds.
        let two = one
            .then(
                spec("model:second"),
                vec![adds("long", col("chars").gt(lit(14_u32)))],
                |plan| plan,
                &PlanEnv::new(),
                EvalMode::Fit,
            )
            .expect("the next stage");

        assert_eq!(two.history().len(), 2);
        assert!(two.history()[1].beginning == two.history()[0].end);
        // The lf chain: the next Beginning is this End.
        assert_eq!(two.lf_beginning(), one.lf_end().unwrap());
        assert_eq!(two.logic().modules().len(), 1);
        assert!(two.refused_modules().is_empty());
        assert_eq!(
            two.dyad().appearance().column_names(),
            ["fileid", "text", "chars", "long"]
        );
        // `lf` ends differently only if something in it changed: here nothing did.
        assert_eq!(two.lf_end().unwrap(), one.lf_end().unwrap());
    }

    #[test]
    fn then_keeps_the_models_focus_on_the_same_witnesses() {
        use crate::collections::dataset::model::seed::SeedForce;

        let corpus = Corpus::from_texts(&["dog", "cat"]).unwrap();
        let mut form = FormBuilder::new();
        form.root_sort("animal").unwrap();
        form.sort_under("dog", "animal").unwrap();
        form.sort_under("cat", "animal").unwrap();
        form.license_sort("text", "animal").unwrap();
        let meta = MetaFrame::build(
            spec("model:focus"),
            Some(parse_featstruct("[text='dog']").unwrap()),
            vec![adds("chars", col("text").str().len_chars())],
            Plan::from_dataset(corpus.dataset().clone()),
        )
        .unwrap()
        .with_schema(form.build().unwrap())
        .with_seed_force(SeedForce::Focus);
        let env = PlanEnv::new();
        let first = LogicFrame::open(corpus, meta, &env, EvalMode::Fit).unwrap();
        let next = first
            .then(
                spec("model:next"),
                vec![adds("long", col("chars").gt(lit(2_u32)))],
                |plan| plan,
                &env,
                EvalMode::Fit,
            )
            .unwrap();

        let report = next.realized().unwrap().judgments();
        assert!(report.tension.is_none());
        let standing = report.seed.unwrap();
        assert_eq!(standing.force, SeedForce::Focus);
        assert!(standing.verdict.contains("outside the Model's focus"));
        assert_eq!(standing.input.unwrap().outside[0].value, "cat");
    }

    #[test]
    fn a_stage_that_narrows_the_corpus_makes_the_modules_stale() {
        let form = form();
        let mut one = frame(&form);
        let module = tagger_module(&one, &form);
        one.admit_modules(vec![module]).unwrap();

        // The next stage keeps only the longer document (13 characters, not 11): the tagger was fitted from both.
        let two = one
            .then(
                spec("model:narrow"),
                vec![adds("any", col("chars").gt(lit(0_u32)))],
                |plan| plan.filter(col("chars").gt(lit(12_u32))),
                &PlanEnv::new(),
                EvalMode::Fit,
            )
            .expect("the next stage");

        assert_eq!(two.corpus().document_count(), 1);
        assert!(two.logic().modules().is_empty());
        assert_eq!(two.refused_modules()[0].reason, ModuleRefusalReason::Stale);
        // And the lf End is a new one: the Corpus base changed.
        assert_ne!(two.lf_end().unwrap(), one.lf_end().unwrap());
    }

    #[test]
    fn proofs_are_made_from_a_layer_and_go_stale_when_its_tagset_changes() {
        use crate::collections::dataset::logic::Calculus;
        let form = form();
        let mut frame = frame(&form);
        frame.ingest_formulas(vec![ProgramFeature::new(
            ProgramFeatureKind::Judgment,
            "all x.(NN(x) -> word(x))".to_string(),
            "test".to_string(),
        )]);
        frame.parse_formulas();
        let before = frame.lf_end().expect("end");

        let proofs = frame
            .prove_formulas("pos", Calculus::Resolution, false)
            .expect("proofs")
            .to_vec();
        assert_eq!(proofs.len(), 1);
        assert!(proofs[0].proved, "{}", proofs[0].trace);
        assert_ne!(
            frame.lf_end().expect("end"),
            before,
            "a proof is part of the End"
        );
        assert_eq!(frame.replay_proofs().expect("replay"), [Replay::Holds]);

        // The Form of the layer changes under the proof: another guideline, so the proof is stale.
        let (wider, _) = form
            .extended_with([(s("JJ"), s("word"))])
            .expect("a wider tagset");
        let frame = frame.with_layer_form(wider);
        assert!(matches!(
            frame.replay_proofs().expect("replay")[0],
            Replay::Stale { .. }
        ));
        // And a layer that was never declared cannot be proved from.
        assert!(matches!(
            frame.first_order("ner", false),
            Err(LogicFrameError::UnknownLayer(_))
        ));
    }
}

#[cfg(test)]
mod component_query_tests {
    use super::*;
    use crate::collections::dataframe::col;
    use crate::collections::dataset::{
        corpus::Corpus,
        dsl::functions::graph::{matching, node},
        feature::Feature,
        language::{CorpusSelection, LanguageModule, ModuleKind, ModuleProvenance, Port},
        model::{ModelId, ModelKind, ModelSpec, ModelView},
        plan::{EvalMode, JudgmentInput, PlanEnv},
    };

    #[test]
    fn root_queries_delegate_to_all_three_components_without_changing_the_stage() {
        let mut frame = LogicFrame::build(
            Corpus::from_texts(&["one", "two"]).unwrap(),
            ModelSpec {
                id: ModelId("root-gql".into()),
                kind: ModelKind::FeatureModel,
                input: ModelView::Tokens,
                output: ModelView::Features,
                description: None,
            },
            None,
            vec![JudgmentInput::contingent(Feature::additive(
                "chars",
                col("text").str().len_chars(),
            ))],
            |plan| plan,
            &PlanEnv::new(),
            EvalMode::Fit,
        )
        .unwrap();
        let vocabulary = LanguageModule::vocabulary_from(
            "vocabulary",
            frame.corpus(),
            CorpusSelection::of(frame.corpus()).unwrap(),
            "fit",
            &crate::collections::dataset::language::WhitespaceTokenizer,
            1,
        )
        .unwrap();
        let missing = LanguageModule::opaque(
            "missing",
            ModuleKind::Parser,
            "v1",
            ModuleProvenance::new(CorpusSelection::default(), "authored", "test"),
        )
        .requiring(Port::new("absent", "word"));
        frame.admit_modules(vec![vocabulary, missing]).unwrap();
        let end = frame.lf_end().unwrap();
        for (component, view, label, expected) in [
            (LogicFrameComponent::Corpus, "provenance", "Document", 2),
            (
                LogicFrameComponent::Language,
                "modules",
                "LanguageModule",
                2,
            ),
            (LogicFrameComponent::Logic, "judgments", "ModuleJudgment", 2),
        ] {
            let before = frame.component_frames(component).unwrap().fingerprint();
            let query = crate::gql_return!(matching(node("n").with_label(label), []); n.id as id);
            let result = frame
                .query_component(component, view, query.clone(), None)
                .unwrap();
            assert_eq!(result.row_count(), expected);
            assert!(frame
                .query_component(component, "unknown", query, None)
                .is_err());
            assert_eq!(
                frame.component_frames(component).unwrap().fingerprint(),
                before
            );
        }
        assert_eq!(frame.lf_end().unwrap(), end);
        assert_eq!(frame.history().len(), 1);
        assert_eq!(frame.refused_modules().len(), 1);
    }
}
