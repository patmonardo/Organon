# Plan: rewriting `logic/` and `logic_frame/`

Status: plan, 2026-11-12. Nothing here is built. Layer: Logic (the third Frame, `lf`). Target: conceptual
validity first, then empirical adequacy. Invariants to preserve: empirical adequacy, reflexive consistency,
dialectical mediation.

## 1. Where it stands

`dataset/logic/` (about 530 lines) and `dataset/logic_frame/` (258 lines) are **speculative**. They were
written before the MetaFrame existed, and they say so (`frames.rs`: "so database design can proceed before
full inferential semantics are finalized").

| Piece | What it is | Verdict |
|---|---|---|
| `Formula` (was `LogicForm`) | a `ProgramFeature` text, optionally parsed by NLTK's `LogicParser` into an `Expression` | keep the idea (first-order forms); rename its home |
| `FormulaFrame` (was `LogicFormFrame`), `ProofTraceFrame` rows | row structs, no producer | replace by real outputs |
| `LogicElement` (`manifest.rs`) | Rule / Entailment / ProofTrace / Validity / Transformation artifacts with Plan-mediator provenance | keep as the artifact vocabulary |
| `LogicFrame<L>` | `Corpus` + a generic `L` (a language model) + `Vec<Formula>` + optional `MetaFrameMaterialization` | rewrite: `L` is the wrong shape |
| `.frame/lf/` | `corpus`, `language`, `logic` laid out; `lf/corpus` is now written (`write_corpus`); `language`, `logic` empty | fill |

Used by: `shell/core.rs`, `shell/help.rs`, the prelude (this was the state before stage 5; the Shell now uses `LogicFrame`).
Nothing else depends on them, so the rewrite is cheap to land.

What the rewrite can stand on that did not exist before: the typed feature logic (`Taxonomy`, `Signature`,
`Description`, `entails`, `cons`), the Feature DAG with typed edges, admission with refusals, the Persistent
Model, `Compatibility` proposals, layers under a Form, `Corpus` persistence, and NLTK's `sem` (`LogicParser`,
`Valuation`, `satisfy`) and `inference` (`Prover`, `ModelBuilder`; Prover9/Mace4 are installed).

## 2. The definitions to settle first (before any code)

1. **LogicFrame is the root container of the key Dyad `(BaseFrame, MetaFrame)`: `LogicFrame<BF, MF>`.** The Dyad
   is constitutive, not optional: a LogicFrame without both is not one. The LogicFrame *sets up and controls*
   it: it builds the DataFrame (source and appearance) and the MetaFrame over it, runs the materialization,
   owns the End:Beginning transition between stages (`then`), and is the only place that persists and verifies
   `.frame/`. `MetaFrameMaterialization` is already the realized Dyad (appearance and determination, neither
   discarded). **bf + mf = lf is a sublation**: the Dyad's content is lifted into the LogicFrame's own triad
   `<Corpus, Language, Logic>`, which is the empirical counterpart of mf's `<Model, Feature, Plan>`
   (Oculus §6.5), with the DataFrame as the evidence both draw on. (The same pattern as a Vijnana as the
   container of a Rupa:Dharma dyad.)
2. **A Language module is an applied Corpus feature**: a named, versioned determination *derived from a Corpus
   selection*: a Vocabulary, a Taxonomy or Signature, an n-gram LM, a Tokenizer/Tagger/Parser. It has an
   identity (a fingerprint), a provenance (which Corpus selection and guideline it was fitted from: *this is
   where Documents become the base of a Language module*), a Form (what it discloses and requires, as sorts),
   and a Valuation (how it is realized on the Corpus).
3. **Logic is the constraint-bearing system through which Language modules determine one another**
   (Oculus §6.4). Concretely: the modules form a DAG with *typed edges* (the same mechanism as typed Feature
   edges: a Parser may only depend on a Tagger whose tagset its Signature accepts), plus constraints
   (`cons`, formulas), consequence (`entails`, proof), and consistency (satisfiable together). Its verbs are
   *admit* (with a refusal and a ground), *entail*, *prove*, *explain*.
4. **Determinative here, reflective in the Agent.** The Rust Logic judges; it never invents a Mark. A proposal
   from the Agent re-enters as a `Compatibility` check. (Deferred; see §6.)
5. **Two logics, one API.** Typed feature logic (structures: `Description`) and first-order logic (propositions:
   `Formula`, NLTK `sem`) are different languages with different decision problems. The Logic API holds both as
   kinds of `Constraint`, and does not pretend they are one calculus.

6. **The pipeline is primary; the Dataset is the Logic Database it leaves behind.** A programmable Corpus Logic
   Construction Pipeline: its steps (Plans, Features, Descriptions, Language modules, constraints) are authored as
   *data*, judged by admission, replayable over new data, and the chain of stage records is the Database's
   history. Not a pipeline derived from a database. So a Language module's provenance names the **pipeline step
   that produced it** (the mediator provenance already carries one) beside its Corpus selection, and the Logic API
   takes pipeline *definitions*, not only function calls.
7. **`LogicForm` is renamed `Formula`** (**done**, with `FormulaFrame`, `FormulaRow` and the LogicFrame's `formulas()`, `ingest_formulas()`, `parse_formulas()`) (a parsed first-order formula: a `ProgramFeature` text plus NLTK's
   `Expression`). `Form` is reserved for the Model's Form; `Formula` is NLTK's own word and removes the clash. It
   lands with the rewrite (`logic/`, `logic_frame/`, the prelude, `shell/core.rs`), not as a separate pass.

## 3. Provisional API (to be proved by §4, not frozen)

```text
LanguageModule   { id, kind, fingerprint, provenance: (CorpusSelection, step), provides: Form, requires: Form }
CorpusSelection  { fileids (or a Plan), layers (with guideline pins) }   -- fingerprinted: the base of a module
Logic            { modules: ModuleDag, constraints: Vec<Constraint>, formulas: Vec<Formula> }
   admit(&mut self, LanguageModule) -> Admission        // Admitted | Refused { reason, ground }
   entails(&self, &Constraint, &Constraint) -> bool
   prove(&self, goal) -> ProofTrace                      // delegates to ml::nlp::inference
   explain(&self, &Refusal) -> Explanation
Dyad<BF, MF>       { appearance: BF, meta: MF }                -- the key Dyad; realized form: MetaFrameMaterialization
LogicFrame<BF = BaseFrame, MF = MetaFrame> {
    dyad: Dyad<BF, MF>,                                    // constitutive, never absent
    corpus: Corpus, language: Vec<LanguageModule>, logic: Logic }   // the triad the sublation yields
   open(source, model spec, marks) / run() / then(...)   // the LogicFrame sets up and controls the Dyad
   resume(...)  verify(...)                              // End:Beginning at the lf level
```

Refusal reasons for a module follow the MetaFrame's three moments: `ill-typed` (its edges, under the Form),
`contradicts` (the constraints), `unrealizable` (its base or data), plus `stale` (its Corpus selection or
guideline changed) and `cyclic`.

## 4. Stages (each small, tested, and leaves the earlier ones working)

| # | Slice | Exit criterion | Reuses |
|---|---|---|---|
| 0 | Decisions in §2 agreed; vocabulary note (`Form` reserved for the Model's Form; `LogicForm` renamed `Formula`: done) | this document signed off | Oculus §6 |
| 1 (**done**, `language::module`) | `LanguageModule` record and `CorpusSelection`; adapters for Taxonomy/Signature/Vocabulary/LM; fit-from-selection constructors that pin the base | a module fitted from a layer carries a fingerprint that changes when its Corpus selection or guideline changes | `corpus::layer`, `Taxonomy`, `Signature`, `language::lm` |
| 2 (**done**, `logic::system`) | The module DAG with typed edges and admission with refusals | a Parser module is refused for a mis-typed Tagger edge, with its ground; a ring is refused at build | `core::dag`, `model::dependency`, `EdgeTyping` |
| 3 (**done**, `logic::consequence`) | Constraints and consequence: `Description`/`cons` constraints, `Formula`s over a Valuation drawn from the layers, `prove` via the existing prover; real `ProofTrace` and `LogicElement` outputs | an entailment and a proof trace produced from a Corpus layer, replayable | `Description::entails`, `ml::nlp::sem`, `ml::nlp::inference`, `logic/manifest.rs` |
| 4 (**done**, `logic_frame`, `FrameFolder::write_logic_frame`) | `LogicFrame<BF, MF>` rewrite (the Dyad as a type; the LogicFrame builds, runs and advances it) and `lf/` persistence: `lf/language`, `lf/logic`; End:Beginning at lf level (fingerprint of layers, module fingerprints and constraints); `then`, `resume`, `verify` | a LogicFrame survives a process boundary and `verify` catches a changed module | `FrameFolder`, `write_corpus` |
| 5 (**done**) | Rewire `shell/core.rs` readiness, a workbench track and one end-to-end example (`dataset_logic_frame.rs`); delete the speculative row structs | `cargo check --all-targets` clean; the old examples unaffected | the dataset workbench |

### Stages 1 and 2, as built

`language::module` (`LanguageModule`, `CorpusSelection`, `Port`, `ModuleProvenance`, `Drift`) and
`logic::system` (`Logic::admit_all`, `type_port`, `ModuleRefusalReason`). A module's base is the Documents
it was fitted from (place and witness) and each layer's guideline pin; its fingerprint covers kind,
content, ports and provenance (selection and step). A tagger is fitted from a tag layer and *provides*
the layer's Form. The Logic admits modules in dependency order with typed edges: where two modules read a
sort in different tagsets, the edge is typed by `Compatibility` (a non-breaking extension either way types
it; an incompatible tagset does not). Refusals: `duplicate`, `stale`, `unprovided`, `ill-typed`, `cyclic`,
`depends-on-refused`, kept as rows (`refusals_frame`). `Dag::order_by` is the shared stable topological
order (the Feature dependency order now uses it). Example: `dataset_lf_logic_modules`. Not yet: `lm`
(n-gram) and parser adapters beyond `opaque`, module payload persistence (stage 4), constraints and
proof (stage 3).

### Stage 4, as built

`LogicFrame<BF = BaseFrame, MF = MetaFrame>` holds `Dyad<BF, MF>` (appearance and determination), the history of
stages, the Corpus with its layer Forms, the Language modules as given, the Logic (what was admitted, and
the refusals) and the formulas. For the pair we have it builds (`build`, `open`), advances (`then`: the next
Model begins from the evidenced essence and carries the Form, the Corpus follows the new appearance, modules
are carried and re-admitted so one whose base the Corpus has left is refused stale), and fingerprints
(`lf_end`: Corpus base, Logic, formulas; the next Beginning is this End). `FrameFolder` persists it whole:
`write_logic_frame` (the stage, `lf/corpus`, `lf/language` as checked `ModuleRecord`s, `lf/logic` as a
`LogicRecord` with Beginning, End, order, edges, refusals and formulas), `read_lf` (modules checked against
their fingerprints, the Logic re-admitted and compared, the End recomputed), `resume_logic` and
`ResumedLogic::then` (across a process), and `verify` now checks the `lf` level and its chain. The earlier
earlier Corpus + LM + formulas pairing (`SemanticFrame`) is deleted (stage 5). Example:
`dataset_logic_frame` (workbench track `ds-logic-frame`).

### The Base Frame (2026-11-12)

`df` is now `bf`: `bf + mf = lf`, `dataset::base_frame`, `.frame/bf/`. `BaseFrame` is the triad
`<GDSDataFrame, GDSLazyFrame, GDSPlan>` as a value: what appeared; the Features' deferred computation of
the source (`lazyframe`); the plan as lowered with the Plan on top (`plan`). `MetaFrameMaterialization::base`
makes one, `FrameFolder` writes `bf/{dataframe,lazyframe,plan}` from it and `read_base` reads it back, and
it is the appearance member of the Dyad. The Dataset stays the client around it. No back-compat: a
`.frame/` written with `df/` is not read.

### Stage 5, as built

`GdsShell::materialize_logic_frame_from_texts` builds a `LogicFrame` (Model `model:shell`, one additive `chars`
Feature because a MetaFrame needs one, the Plan as identity), admits a `vocabulary` Language module fitted
from the texts, and ingests and parses the program's formulas. `ShellCorpusReport` now reports
`language_module_count`, `refused_module_count` and `vocabulary_size` in place of `lm_order` and
`lm_vocab_size` (no compatibility names kept). Deleted: `SemanticFrame`, `LogicError`, and `logic/frames.rs`
(`FormulaFrame`, `ProofTraceFrame` row structs); proof traces will come from stage 3's real outputs.
Shell readiness (`logic_frame_ready`) is unchanged: it is derived from the program's Features, not from the
frame. The prelude exports `LogicFrame`, `Dyad`, `LogicFrameError`.

### Stage 3, as built

`logic::consequence`. A layer read under its Form is also a first-order model (`FirstOrder`): the tokens
are the individuals (named from document and span), each sort of the tagset is a unary predicate that holds of
every token at or below it, and the tagset is given to the prover as axioms (`all x.(NN(x) -> N(x))`, and with
`disjoint` also `all x.-(A(x) & B(x))` for sorts that unify to nothing). Two questions: `holds` is truth of the
Corpus (Tarski, `ml::nlp::sem`); `prove` is consequence from the layer's facts and the tagset (`Calculus`
`Resolution` or `Tableau`), and leaves a `ProofTrace` naming its premises by fingerprint, its calculus, and the
prover's own account. `contradicts` finds a contradiction in the premises. A trace `replay`s (`Holds`, `Stale`
when the layer, guideline or tagset changed, `Differs`), and is a `LogicElement` (Entailment, or ProofTrace for a
failed attempt). The LogicFrame has `first_order`, `prove_formulas`, `replay_proofs`; proofs are part of the
`lf` End, are stored in `lf/logic`, are carried by `then` only when they replay over the new Corpus, and
`verify` replays every stored proof against the stored Corpus (`ProofNotHolding`). Structural consequence
is `Logic::entails(signature_module, premise, conclusion)` over typed feature `Description`s.
Findings on the way: (1) the native **resolution prover was unsound**: a Skolem witness with no universal
in scope was a fresh individual variable (as in NLTK), which clauses standardized apart and unification
could bind, so `P(c) |- all x.(Q(x) -> P(x))` was "proved". It is now a rigid constant (`skolemize.rs`),
with a regression test. (2) The tableau prover splits on every universal premise it instantiates, so it
fails over a whole tagset and can overflow the stack with disjointness axioms: use resolution for layers.
Still not here: a prover that is complete (Prover9/Mace4 through `ProverCommand`), `ModelBuilder` for a
countermodel to a failed proof, and Signature-based layer Forms.

## 5. If only a little budget remains

Do **1 and 2** only. They carry the new idea (a module's base is a Corpus selection; modules determine one another
under typed constraints) and reuse almost entirely what exists, so they are low risk and prove the pattern the same way
the Feature DAG did. Slice 3 leans on existing NLTK code and can follow. Slices 4 and 5 are bookkeeping once 1-3 hold.

## 6. Out of scope, deliberately

- The Agent protocol (JSON/Arrow verdicts, invocation records in `.frame/` history): deferred until this lands.
- The TS SDSL and front end.
- Signature-based layer Forms (parse and dependency layers).
- The GML/GNN/GDS work.

## 7. Open decisions

1. Is a Language module a **trait** or a **data record**? Recommended: a data record with adapters, so it can be
   fingerprinted, persisted and diffed (the `LanguageModel` trait stays what it is: NLTK's `lm`).
2. What identifies a **Corpus selection**: **decided (stage 1):** each selected Document by its place *and its witness*
   (`fileid` to the content hash of its Source) plus each layer's guideline pin, fingerprinted, so editing a text, dropping
   a document or re-annotating under another guideline is a different base. A Plan that yields them is only a way to write one.
3. What is the **lf-level End:Beginning**? Recommended: a fingerprint over (the layers' guideline pins, every module
   fingerprint, the constraint set), so a change to any of them is visible as a new End.
4. Which `Formula`/`ProofTrace` shapes **survive**? Recommended: keep `Formula` and `LogicElement`; delete the
   row structs in `frames.rs` and let frames be projections of real outputs.
5. **Generic or concrete?** `LogicFrame<BF, MF>` with defaults (`BaseFrame`, `MetaFrame`) matches the pattern. Recommended: declare the
   parameters and the `Dyad` now, and write bounds (tiny traits for "an appearance" and "a determination") only
   when slice 4 needs them or a second pair appears (a GraphFrame as `D`), so the abstraction is paid for by a
   second use, not guessed.
6. Does `shell/core.rs`'s readiness account keep its name (`logic_frame_ready`)? Recommended: yes, with the new
   conditions behind it.
