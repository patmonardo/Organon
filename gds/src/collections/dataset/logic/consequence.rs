//! Consequence: what follows from a Corpus layer.
//!
//! A layer read under its Form is a Valuation (`corpus::layer`). Here the same layer is read as a
//! first-order *model*, so that [`Formula`]s can be judged against it and proved from it:
//!
//! - the **individuals** are the annotated tokens, named from their place (`tok_doc_0_4_7`);
//! - each **sort** of the layer's tagset is a unary predicate, and a token is in the predicate of every
//!   sort at or above its tag: `NN(t)` makes `N(t)` and `word(t)` true, because the tagset subsumes;
//! - the tagset is also given as **axioms**, so the prover can derive the same: `all x.(NN(x) -> N(x))`,
//!   and, for sorts that no sort is both of (a clash under unification), `all x.-(A(x) & B(x))`.
//!
//! Two questions, two answers. [`FirstOrder::holds`] asks whether a formula is *true of this Corpus* (the
//! model, by Tarski satisfaction: empirical adequacy). [`FirstOrder::prove`] asks whether it *follows
//! from* the layer's facts and the tagset (the prover: consequence), and leaves a [`ProofTrace`] that
//! names its premises by fingerprint, so it can be [replayed](ProofTrace::replay) and found stale when
//! the layer, its guideline or the tagset has changed.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use sha2::{Digest, Sha256};

use crate::collections::dataset::corpus::{
    LayerValuation, ANNOTATION_COL_DOCUMENT, ANNOTATION_COL_SPAN_END, ANNOTATION_COL_SPAN_START,
    ANNOTATION_COL_VALUE,
};
use crate::collections::dataset::language::module::ModulePayload;
use crate::collections::dataset::language::taxonomy::{TaxonomyError, BOT};
use crate::collections::dataset::language::{Description, DescriptionError};
use crate::collections::dataset::logic::system::Logic;
use crate::collections::dataset::logic::formula::Formula;
use crate::collections::dataset::logic::manifest::{LogicElement, LogicElementKind};
use crate::ml::nlp::inference::api::{InferenceError, Prover};
use crate::ml::nlp::inference::resolution::ResolutionProver;
use crate::ml::nlp::inference::tableau::{TableauProver, DEPTH_LIMIT, STEP_LIMIT};
use crate::ml::nlp::sem::evaluate::{Assignment, Denotation, EvalError, EvalValue, Model, Valuation};
use crate::ml::nlp::sem::logic::{parse, Expression};

/// What stops a layer being read as a model, or a formula being judged against it.
#[derive(Debug)]
pub enum ConsequenceError {
    Taxonomy(TaxonomyError),
    /// The layer's annotations could not be read.
    Frame(String),
    /// A sort or a token cannot be written as a symbol of the logic.
    Symbol { what: String, reason: String },
    /// Two tokens would have the same name.
    Ambiguous { name: String },
    /// The formula did not parse, so it has no meaning to judge.
    Unparsed { text: String, error: String },
    Eval(EvalError),
    Inference(InferenceError),
    /// The module named is not an admitted Signature module.
    NoSignature(String),
    Description(DescriptionError),
}

impl fmt::Display for ConsequenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Taxonomy(e) => write!(f, "consequence: {e}"),
            Self::Frame(e) => write!(f, "consequence: {e}"),
            Self::Symbol { what, reason } => {
                write!(f, "consequence: `{what}` is not a symbol of the logic: {reason}")
            }
            Self::Ambiguous { name } => {
                write!(f, "consequence: two tokens would both be named `{name}`")
            }
            Self::Unparsed { text, error } => {
                write!(f, "consequence: `{text}` does not parse: {error}")
            }
            Self::Eval(e) => write!(f, "consequence: {e}"),
            Self::Inference(e) => write!(f, "consequence: {e}"),
            Self::NoSignature(id) => {
                write!(f, "consequence: `{id}` is not an admitted Signature module")
            }
            Self::Description(e) => write!(f, "consequence: {e}"),
        }
    }
}

impl std::error::Error for ConsequenceError {}

impl From<TaxonomyError> for ConsequenceError {
    fn from(e: TaxonomyError) -> Self {
        Self::Taxonomy(e)
    }
}
impl From<EvalError> for ConsequenceError {
    fn from(e: EvalError) -> Self {
        Self::Eval(e)
    }
}
impl From<DescriptionError> for ConsequenceError {
    fn from(e: DescriptionError) -> Self {
        Self::Description(e)
    }
}
impl From<InferenceError> for ConsequenceError {
    fn from(e: InferenceError) -> Self {
        Self::Inference(e)
    }
}

/// The native provers there are. Neither is complete in general (the tableau is bounded in its
/// instantiations, the resolution in its steps), so "not proved" is not "refuted". The tableau
/// splits on every universal premise it instantiates, so it is only good for small tagsets (with
/// the disjointness axioms it can overflow the stack); resolution is the one for layers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Calculus {
    Tableau,
    Resolution,
}

impl Calculus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Tableau => "tableau",
            Self::Resolution => "resolution",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "tableau" => Some(Self::Tableau),
            "resolution" => Some(Self::Resolution),
            _ => None,
        }
    }

    fn run(
        self,
        goal: Option<&Expression>,
        assumptions: &[Expression],
    ) -> Result<crate::ml::nlp::inference::api::ProofResult, InferenceError> {
        match self {
            Self::Tableau => TableauProver::new().prove(goal, assumptions, true),
            Self::Resolution => ResolutionProver::new().prove(goal, assumptions, true),
        }
    }
}

/// An annotated token: where it is, and the sort its tag says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerToken {
    pub document: String,
    pub start: u64,
    pub end: u64,
    pub sort: String,
}

/// A layer read as a first-order model, with the facts and axioms it gives the prover.
#[derive(Debug, Clone)]
pub struct FirstOrder {
    layer: String,
    guideline: String,
    disjoint: bool,
    tokens: BTreeMap<String, LayerToken>,
    facts: Vec<Expression>,
    axioms: Vec<Expression>,
    model: Model,
}

const RESERVED: [&str; 10] = [
    "and", "or", "not", "implies", "iff", "exists", "exist", "some", "all", "forall",
];

/// A name the logic reads as the symbol it is: an identifier that is not a keyword and that the parser
/// would not take for an individual variable (`x`, `y1`).
fn symbol(what: &str) -> Result<String, ConsequenceError> {
    let refuse = |reason: &str| ConsequenceError::Symbol {
        what: what.to_string(),
        reason: reason.to_string(),
    };
    let mut chars = what.chars();
    let first = chars.next().ok_or_else(|| refuse("it is empty"))?;
    if !(first.is_ascii_alphabetic() || first == '_')
        || !what.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Err(refuse("only letters, digits and `_` are allowed, not first a digit"));
    }
    if RESERVED.contains(&what) || what == "iota" {
        return Err(refuse("it is a keyword of the logic"));
    }
    if first.is_ascii_lowercase() && chars.all(|c| c.is_ascii_digit()) {
        return Err(refuse("it reads as a variable"));
    }
    Ok(what.to_string())
}

fn sanitized(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

fn atom(predicate: &str, individual: &str) -> Result<Expression, ConsequenceError> {
    parse(&format!("{predicate}({individual})")).map_err(|e| ConsequenceError::Unparsed {
        text: format!("{predicate}({individual})"),
        error: e.to_string(),
    })
}

fn axiom(text: String) -> Result<Expression, ConsequenceError> {
    parse(&text).map_err(|e| ConsequenceError::Unparsed {
        text,
        error: e.to_string(),
    })
}

impl FirstOrder {
    /// Read a layer's accepted annotations as a model. With `disjoint`, sorts that nothing is both of
    /// also get a disjointness axiom (quadratic in the tagset, and the prover pays for each).
    pub fn of(valuation: &LayerValuation, disjoint: bool) -> Result<Self, ConsequenceError> {
        let form = valuation.form();
        let taxonomy = form.taxonomy();
        let guideline = form
            .guideline_version()
            .map_err(|e| ConsequenceError::Frame(e.to_string()))?;

        // The predicates: one per sort, and none may be unwritable.
        let mut predicates: BTreeMap<String, String> = BTreeMap::new();
        for sort in taxonomy.sorts() {
            predicates.insert(sort.clone(), symbol(sort)?);
        }

        // The tokens, named from their place.
        let accepted = valuation.accepted();
        let column = |name: &str| ConsequenceError::Frame(format!("column `{name}` is not readable"));
        let documents = accepted
            .get_column(ANNOTATION_COL_DOCUMENT)
            .map_err(|_| column(ANNOTATION_COL_DOCUMENT))?;
        let documents = documents.str().map_err(|_| column(ANNOTATION_COL_DOCUMENT))?;
        let starts = accepted
            .get_column(ANNOTATION_COL_SPAN_START)
            .map_err(|_| column(ANNOTATION_COL_SPAN_START))?;
        let starts = starts.u64().map_err(|_| column(ANNOTATION_COL_SPAN_START))?;
        let ends = accepted
            .get_column(ANNOTATION_COL_SPAN_END)
            .map_err(|_| column(ANNOTATION_COL_SPAN_END))?;
        let ends = ends.u64().map_err(|_| column(ANNOTATION_COL_SPAN_END))?;
        let values = accepted
            .get_column(ANNOTATION_COL_VALUE)
            .map_err(|_| column(ANNOTATION_COL_VALUE))?;
        let values = values.str().map_err(|_| column(ANNOTATION_COL_VALUE))?;

        let mut tokens = BTreeMap::new();
        for row in 0..accepted.row_count() {
            let document = documents.get(row).unwrap_or_default().to_string();
            let (start, end) = (starts.get(row).unwrap_or(0), ends.get(row).unwrap_or(0));
            let sort = values.get(row).unwrap_or_default().to_string();
            let name = format!("tok_{}_{start}_{end}", sanitized(&document));
            let token = LayerToken {
                document,
                start,
                end,
                sort,
            };
            if tokens.insert(name.clone(), token).is_some() {
                return Err(ConsequenceError::Ambiguous { name });
            }
        }

        // The facts: each token has its sort.
        let mut facts = Vec::new();
        for (name, token) in &tokens {
            let predicate = predicates
                .get(&token.sort)
                .ok_or_else(|| ConsequenceError::Taxonomy(TaxonomyError::UnknownSort(token.sort.clone())))?;
            facts.push(atom(predicate, name)?);
        }

        // The tagset as axioms.
        let mut axioms = Vec::new();
        for (child, parent) in taxonomy.dag().edges() {
            if parent == BOT {
                continue;
            }
            let (c, p) = (&predicates[&child], &predicates[&parent]);
            axioms.push(axiom(format!("all x.({c}(x) -> {p}(x))"))?);
        }
        if disjoint {
            let sorts: Vec<&String> = taxonomy.sorts().filter(|s| s.as_str() != BOT).collect();
            for (i, a) in sorts.iter().enumerate() {
                for b in &sorts[i + 1..] {
                    if taxonomy.unify(a, b)?.is_none() {
                        let (a, b) = (&predicates[*a], &predicates[*b]);
                        axioms.push(axiom(format!("all x.-({a}(x) & {b}(x))"))?);
                    }
                }
            }
        }

        // The model: a predicate holds of the tokens whose tag is at or below its sort.
        let mut table = Valuation::new();
        for (name, _) in &tokens {
            table.set(name.clone(), Denotation::Individual(name.clone()));
        }
        for (sort, predicate) in &predicates {
            let mut members = BTreeSet::new();
            for (name, token) in &tokens {
                if taxonomy.subsumes(sort, &token.sort)? {
                    members.insert(vec![name.clone()]);
                }
            }
            table.set(predicate.clone(), Denotation::Relation(members));
        }
        let model = Model::new(tokens.keys().cloned().collect(), table)?;

        Ok(Self {
            layer: form.layer().to_string(),
            guideline,
            disjoint,
            tokens,
            facts,
            axioms,
            model,
        })
    }

    pub fn layer(&self) -> &str {
        &self.layer
    }

    /// The layer's guideline pin, `layer@fingerprint`: the Form the model was read under.
    pub fn guideline(&self) -> &str {
        &self.guideline
    }

    /// Whether the tagset's disjointness axioms are among the premises.
    pub fn disjoint(&self) -> bool {
        self.disjoint
    }

    /// The tokens by name.
    pub fn tokens(&self) -> &BTreeMap<String, LayerToken> {
        &self.tokens
    }

    pub fn facts(&self) -> &[Expression] {
        &self.facts
    }

    pub fn axioms(&self) -> &[Expression] {
        &self.axioms
    }

    pub fn model(&self) -> &Model {
        &self.model
    }

    fn goal_of<'a>(formula: &'a Formula) -> Result<&'a Expression, ConsequenceError> {
        formula.expr.as_ref().ok_or_else(|| ConsequenceError::Unparsed {
            text: formula.text.clone(),
            error: formula
                .error
                .clone()
                .unwrap_or_else(|| "it was not parsed".to_string()),
        })
    }

    /// Whether the formula is true of this Corpus: Tarski satisfaction in the model. A symbol the
    /// layer does not have is an error, not falsehood.
    pub fn holds(&self, formula: &Formula) -> Result<bool, ConsequenceError> {
        let goal = Self::goal_of(formula)?;
        let assignment = Assignment::new(self.model.domain().clone());
        match self.model.satisfy(goal, &assignment)? {
            EvalValue::Bool(truth) => Ok(truth),
            other => Err(ConsequenceError::Eval(EvalError::NotApplicable(format!(
                "`{}` is not a sentence: it denotes {other:?}",
                formula.text
            )))),
        }
    }

    /// The premises a proof from this layer rests on, as text, in a fixed order.
    fn premises(&self, assumptions: &[Formula]) -> Result<Vec<Expression>, ConsequenceError> {
        let mut premises: Vec<Expression> = self.axioms.clone();
        premises.extend(self.facts.iter().cloned());
        for formula in assumptions {
            premises.push(Self::goal_of(formula)?.clone());
        }
        Ok(premises)
    }

    /// Whether the formula follows from the layer's facts, the tagset's axioms and `assumptions`.
    /// The attempt is kept either way.
    pub fn prove(
        &self,
        goal: &Formula,
        assumptions: &[Formula],
        calculus: Calculus,
    ) -> Result<ProofTrace, ConsequenceError> {
        let target = Self::goal_of(goal)?;
        let premises = self.premises(assumptions)?;
        let result = calculus.run(Some(target), &premises)?;
        Ok(ProofTrace {
            layer: self.layer.clone(),
            guideline: self.guideline.clone(),
            goal: goal.text.clone(),
            assumptions: assumptions.iter().map(|f| f.text.clone()).collect(),
            disjoint: self.disjoint,
            calculus,
            proved: result.proved,
            premises: premise_fingerprint(&premises),
            premise_count: premises.len(),
            trace: result.proof,
        })
    }

    /// Whether the layer, the tagset and `assumptions` are jointly inconsistent: a contradiction
    /// derived from them alone. `false` is "none found", not a proof of consistency.
    pub fn contradicts(
        &self,
        assumptions: &[Formula],
        calculus: Calculus,
    ) -> Result<bool, ConsequenceError> {
        let premises = self.premises(assumptions)?;
        Ok(calculus.run(None, &premises)?.proved)
    }
}

impl Logic {
    /// Typed feature logic: whether, under the Signature of the admitted module `module` (its
    /// appropriateness and its `cons` constraints), every structure that satisfies the description
    /// `premise` satisfies `conclusion`. The structural counterpart of [`FirstOrder::prove`]; a sort or
    /// feature the Signature lacks is an error.
    pub fn entails(
        &self,
        module: &str,
        premise: &str,
        conclusion: &str,
    ) -> Result<bool, ConsequenceError> {
        let signature = match self.module(module).map(|m| m.payload()) {
            Some(ModulePayload::Signature(signature)) => signature,
            _ => return Err(ConsequenceError::NoSignature(module.to_string())),
        };
        let (premise, conclusion) = (Description::parse(premise)?, Description::parse(conclusion)?);
        Ok(premise.entails(&conclusion, signature)?)
    }
}

fn premise_fingerprint(premises: &[Expression]) -> String {
    let mut hasher = Sha256::new();
    for premise in premises {
        hasher.update(format!("{premise}\n").as_bytes());
    }
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// One attempt at proving a formula from a layer: what was asked, of what, by which calculus, and what
/// came of it. Replayable, so it can be checked again against the layer as it is now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofTrace {
    pub layer: String,
    /// The layer's guideline pin when the proof was made.
    pub guideline: String,
    pub goal: String,
    /// The extra assumptions, as formula text (the facts and axioms are named by `premises`).
    pub assumptions: Vec<String>,
    /// Whether the disjointness axioms of the tagset were premises.
    pub disjoint: bool,
    pub calculus: Calculus,
    pub proved: bool,
    /// Fingerprint of every premise: the tagset's axioms, the layer's facts, the assumptions.
    pub premises: String,
    pub premise_count: usize,
    /// The prover's own account.
    pub trace: String,
}

/// What a replay found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Replay {
    /// The same premises, and the same outcome.
    Holds,
    /// The layer, its guideline or the tagset is not what the proof rested on.
    Stale { found: String },
    /// The same premises, but the prover now says otherwise.
    Differs { proved: bool },
}

impl ProofTrace {
    /// Whether the prover stopped at a limit (steps or depth) instead of finishing its search: such a
    /// trace is "not proved" only because it gave up, which says nothing about refutation.
    pub fn gave_up(&self) -> bool {
        !self.proved && (self.trace.contains(STEP_LIMIT) || self.trace.contains(DEPTH_LIMIT))
    }

    /// Prove it again over `layer` as it is now.
    pub fn replay(&self, layer: &FirstOrder) -> Result<Replay, ConsequenceError> {
        let parse_formula = |text: &str| -> Result<Formula, ConsequenceError> {
            let mut formula = Formula::new(
                crate::form::program::ProgramFeatureKind::Concept,
                text,
                "replay",
            );
            match parse(text) {
                Ok(expression) => formula.expr = Some(expression),
                Err(e) => formula.error = Some(e.to_string()),
            }
            Ok(formula)
        };
        let goal = parse_formula(&self.goal)?;
        let assumptions = self
            .assumptions
            .iter()
            .map(|text| parse_formula(text))
            .collect::<Result<Vec<_>, _>>()?;
        let again = layer.prove(&goal, &assumptions, self.calculus)?;
        if again.premises != self.premises {
            return Ok(Replay::Stale {
                found: again.premises,
            });
        }
        if again.proved != self.proved {
            return Ok(Replay::Differs {
                proved: again.proved,
            });
        }
        Ok(Replay::Holds)
    }

    /// The proof as a logic artifact: an `Entailment` when it was proved, a `ProofTrace` of the failed
    /// attempt otherwise. The form says what was asked and of what.
    pub fn to_element(&self, id: impl Into<String>) -> LogicElement {
        let kind = if self.proved {
            LogicElementKind::Entailment
        } else {
            LogicElementKind::ProofTrace
        };
        let form = format!(
            "{} |- {} [{}, {}; {} premises {}]",
            self.layer,
            self.goal,
            if self.proved { "proved" } else { "not proved" },
            self.calculus.as_str(),
            self.premise_count,
            &self.premises[..12],
        );
        LogicElement::from_plan(
            id.into(),
            kind,
            form,
            "logic.consequence",
            self.guideline.clone(),
            format!("calculus:{};premises:{}", self.calculus.as_str(), self.premises),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::dataset::corpus::{Corpus, LayerForm, ValueReading};
    use crate::collections::dataset::language::tagger::LookupTagger;
    use crate::collections::dataset::language::taxonomy::Taxonomy;
    use crate::collections::dataset::language::tokenizer::WhitespaceTokenizer;
    use crate::form::program::ProgramFeatureKind;
    use std::collections::HashMap;

    fn s(text: &str) -> String {
        text.to_string()
    }

    fn formula(text: &str) -> Formula {
        let mut formula = Formula::new(ProgramFeatureKind::Concept, text, "test");
        formula.expr = Some(parse(text).expect("parses"));
        formula
    }

    fn tagged(tagset: Taxonomy) -> (Corpus, LayerForm) {
        let form = LayerForm::new("pos", tagset, "word")
            .expect("form")
            .with_reading(ValueReading::After('/'));
        let mut corpus = Corpus::from_texts(&["the dog barks", "a cat purrs"]).expect("corpus");
        let dictionary = LookupTagger::new(HashMap::from([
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
                &dictionary,
                &form.provenance("lookup", "dictionary").expect("provenance"),
            )
            .expect("tagged");
        (corpus, form)
    }

    fn tagset() -> Taxonomy {
        Taxonomy::from_edges(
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
        .expect("tagset")
    }

    fn reading(disjoint: bool) -> FirstOrder {
        let (corpus, form) = tagged(tagset());
        FirstOrder::of(&corpus.layer_valuation(&form).expect("valuation"), disjoint)
            .expect("first order")
    }

    #[test]
    fn a_layer_is_a_model_in_which_a_sort_holds_of_what_is_below_it() {
        let fo = reading(false);
        assert_eq!(fo.tokens().len(), 6);
        // Truth of the Corpus: two nouns, so some noun exists, and every noun is a word, by subsumption.
        assert!(fo.holds(&formula("exists x.N(x)")).unwrap());
        assert!(fo.holds(&formula("all x.(NN(x) -> word(x))")).unwrap());
        assert!(fo.holds(&formula("all x.(word(x))")).unwrap());
        // Not every word is a noun, and no token is both a noun and a verb.
        assert!(!fo.holds(&formula("all x.(word(x) -> N(x))")).unwrap());
        assert!(!fo.holds(&formula("exists x.(N(x) & V(x))")).unwrap());
        // A symbol the layer does not have is an error, not falsehood.
        assert!(matches!(
            fo.holds(&formula("exists x.JJ(x)")),
            Err(ConsequenceError::Eval(EvalError::Undefined(_)))
        ));
    }

    #[test]
    fn the_tagset_follows_as_axioms_and_the_prover_derives_from_the_facts() {
        let fo = reading(false);
        assert_eq!(fo.axioms().len(), 6, "one per edge into a sort other than bot");
        let token = fo.tokens().keys().next().expect("a token").clone();
        let sort = fo.tokens()[&token].sort.clone();
        // From `sort(token)` and the tagset, `word(token)` follows (every sort is below `word`).
        let goal = formula(&format!("word({token})"));
        let proof = fo.prove(&goal, &[], Calculus::Resolution).expect("proof attempt");
        assert!(proof.proved, "{sort}({token}) |- word({token}): {}", proof.trace);
        // A noun need not be a verb: that is not proved without the disjointness axioms.
        let nonsense = formula(&format!("-V({token})"));
        let unproved = fo
            .prove(&nonsense, &[], Calculus::Resolution)
            .expect("attempt");
        assert!(!unproved.proved || sort != "NN");
        // A universal claim that is false of the layer is not proved: the negated goal has a Skolem
        // witness, and that witness is not any token the facts name.
        let too_strong = formula("all x.(word(x) -> N(x))");
        assert!(!fo.prove(&too_strong, &[], Calculus::Resolution).unwrap().proved);
        // An existence claim follows from the facts, with no token named.
        let some_noun = formula("exists x.N(x)");
        assert!(fo.prove(&some_noun, &[], Calculus::Resolution).unwrap().proved);
    }

    #[test]
    fn disjointness_makes_a_noun_not_a_verb_and_inconsistency_is_found() {
        let fo = reading(true);
        let noun = fo
            .tokens()
            .iter()
            .find(|(_, t)| t.sort == "NN")
            .map(|(n, _)| n.clone())
            .expect("a noun");
        let not_verb = formula(&format!("-V({noun})"));
        assert!(fo.prove(&not_verb, &[], Calculus::Resolution).unwrap().proved);
        // Assuming the noun is a verb contradicts the tagset and the layer.
        let claim = formula(&format!("V({noun})"));
        assert!(fo.contradicts(&[claim], Calculus::Resolution).unwrap());
        assert!(!fo.contradicts(&[], Calculus::Resolution).unwrap());
    }

    #[test]
    fn a_proof_replays_and_goes_stale_when_the_layer_changes() {
        let fo = reading(false);
        let token = fo.tokens().keys().next().expect("a token").clone();
        let proof = fo
            .prove(&formula(&format!("word({token})")), &[], Calculus::Resolution)
            .unwrap();
        assert_eq!(proof.replay(&fo).unwrap(), Replay::Holds);
        assert_eq!(proof.premise_count, fo.axioms().len() + fo.facts().len());

        // The same layer over a corpus with another text is another model: the proof is stale.
        let (corpus, form) = {
            let form = LayerForm::new("pos", tagset(), "word")
                .unwrap()
                .with_reading(ValueReading::After('/'));
            let mut corpus = Corpus::from_texts(&["the dog barks"]).unwrap();
            let dictionary = LookupTagger::new(HashMap::from([
                (s("the"), s("DT")),
                (s("dog"), s("NN")),
                (s("barks"), s("VBZ")),
            ]));
            corpus
                .annotate_tags(
                    &WhitespaceTokenizer,
                    &dictionary,
                    &form.provenance("lookup", "dictionary").unwrap(),
                )
                .unwrap();
            (corpus, form)
        };
        let smaller = FirstOrder::of(&corpus.layer_valuation(&form).unwrap(), false).unwrap();
        assert!(matches!(proof.replay(&smaller).unwrap(), Replay::Stale { .. }));
    }

    #[test]
    fn the_tableau_proves_over_a_tagset_small_enough_for_its_bounds() {
        // A chain, `NN` below `N` below `word`: each further universal premise splits the tableau again.
        let chain = Taxonomy::from_edges([(s("NN"), s("N")), (s("N"), s("word"))]).unwrap();
        let form = LayerForm::new("pos", chain, "word")
            .unwrap()
            .with_reading(ValueReading::After('/'));
        let mut corpus = Corpus::from_texts(&["dog"]).unwrap();
        let dictionary = LookupTagger::new(HashMap::from([(s("dog"), s("NN"))]));
        corpus
            .annotate_tags(
                &WhitespaceTokenizer,
                &dictionary,
                &form.provenance("lookup", "dictionary").unwrap(),
            )
            .unwrap();
        let fo = FirstOrder::of(&corpus.layer_valuation(&form).unwrap(), false).unwrap();
        let token = fo.tokens().keys().next().unwrap().clone();
        let proof = fo
            .prove(&formula(&format!("word({token})")), &[], Calculus::Tableau)
            .unwrap();
        assert!(proof.proved, "{}", proof.trace);
        assert_eq!(proof.replay(&fo).unwrap(), Replay::Holds);
    }

    #[test]
    fn the_tableau_gives_up_at_its_depth_limit_instead_of_overflowing_the_stack() {
        // The full tagset with its disjointness axioms: many universal premises, each splitting the
        // tableau again. This used to overflow the stack (the step limit is reached only after
        // thousands of nested calls); now the search stops at its depth limit.
        let fo = reading(true);
        let token = fo.tokens().keys().next().expect("a token").clone();
        let proof = fo
            .prove(&formula(&format!("word({token})")), &[], Calculus::Tableau)
            .expect("an attempt, not a crash");
        assert!(proof.gave_up() || proof.proved, "{}", proof.trace);
        // A proof that was found is not a give-up.
        let easy = TableauProver::new()
            .prove(
                Some(&parse("Q(tok_a)").unwrap()),
                &[parse("all x.(P(x) -> Q(x))").unwrap(), parse("P(tok_a)").unwrap()],
                false,
            )
            .unwrap();
        assert!(easy.proved);
    }

    #[test]
    fn a_proof_is_a_logic_artifact() {
        let fo = reading(false);
        let token = fo.tokens().keys().next().expect("a token").clone();
        let proof = fo
            .prove(&formula(&format!("word({token})")), &[], Calculus::Resolution)
            .unwrap();
        let element = proof.to_element("proof-0");
        let expected = if proof.proved {
            LogicElementKind::Entailment
        } else {
            LogicElementKind::ProofTrace
        };
        assert_eq!(element.kind(), expected);
        assert!(element.form().contains("pos |-"));
        assert_eq!(element.provenance().len(), 1);
    }

    #[test]
    fn the_logic_decides_entailment_between_descriptions_under_a_signature_module() {
        use crate::collections::dataset::language::module::{
            CorpusSelection, LanguageModule, ModuleProvenance,
        };
        use crate::collections::dataset::language::signature::Signature;
        let lists = Signature::new(
            Taxonomy::from_edges(
                [
                    ("list", "bot"),
                    ("atom", "bot"),
                    ("e_list", "list"),
                    ("ne_list", "list"),
                    ("a", "atom"),
                    ("b", "atom"),
                ]
                .map(|(x, y)| (s(x), s(y))),
            )
            .unwrap(),
            [("ne_list", "hd", "bot"), ("ne_list", "tl", "list")]
                .map(|(x, y, z)| (s(x), s(y), s(z))),
        )
        .unwrap();
        let module = LanguageModule::from_signature(
            "lists",
            lists,
            ModuleProvenance::new(CorpusSelection::default(), "test", "lists"),
        )
        .unwrap();
        let logic = Logic::admit_all(vec![module], None).unwrap().logic;

        assert!(logic.entails("lists", "hd:a", "hd:atom").unwrap());
        assert!(!logic.entails("lists", "hd:atom", "hd:a").unwrap());
        // Appropriateness: a thing with a head is a non-empty list.
        assert!(logic.entails("lists", "hd:a", "ne_list").unwrap());
        assert!(matches!(
            logic.entails("lists", "hd:a", "nonsense"),
            Err(ConsequenceError::Description(_))
        ));
        assert!(matches!(
            logic.entails("nobody", "hd:a", "hd:a"),
            Err(ConsequenceError::NoSignature(_))
        ));
    }

    #[test]
    fn a_sort_that_is_not_a_symbol_is_refused_with_its_name() {
        let bad = Taxonomy::from_edges([(s("PRP$"), s("word"))]).expect("tagset");
        let form = LayerForm::new("pos", bad, "word").unwrap();
        let corpus = Corpus::from_texts(&["a"]).unwrap();
        let valuation = corpus.layer_valuation(&form).unwrap();
        match FirstOrder::of(&valuation, false) {
            Err(ConsequenceError::Symbol { what, .. }) => assert_eq!(what, "PRP$"),
            other => panic!("expected a symbol refusal, got {other:?}"),
        }
    }
}
