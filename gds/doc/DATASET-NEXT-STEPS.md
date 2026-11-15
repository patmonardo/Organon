# Dataset: next steps (2026-11-13)

**Historical planning note.** Its ALE Signature and typed structure references
describe the retired experiment. The runtime was removed on 2026-11-15; see
[ALE-ABORT-PLAN.md](ALE-ABORT-PLAN.md) for the current boundary. Recheck other
implementation claims against source before using this note as a work plan.

Architectural role: [Organon as a Science Corpora Curator](SCIENCE-CORPORA-CURATOR.md) distinguishes a Source witness, a Corpus Component, and the named Dataset that conducts a logic inquiry.

Scope: the Dataset only (the Subject system: `bf`, `mf`, `lf`, the Concepts under them). Not in scope, because they work and are not
speculative: the Form Server, Program Features, GraphFrame, TaskFrame and Shell Daemons. The Dataset is the final arbiter of Meaning:
GDSL IR arrives as records, and the Dataset decides what each statement *means* by checking it (Form before Essence), admitting or refusing it
with a ground, and judging what the data realizes. These steps make that explicit and persistent.

Everything here is a proposal for the author to reorder. Each step has an exit criterion.

## 0. Hardening what was specified yesterday (small, first)

The typed feature logic and the Model were refined only yesterday, so they are new. Known rough edges, all found while building:

1. **`TableauProver` overflowed the stack** on a tagset with the disjointness axioms. **Done:** a `max_depth` (default 200) beside the step limit; at the
   limit it gives up (not proved, `DEPTH LIMIT` in the trace, `ProofTrace::gave_up()`). Regression test confirmed to overflow without the guard.
2. **Resolution was unsound** (Skolem witness, fixed yesterday). **Done:** a table-driven soundness test for both provers (`inference/mod.rs`,
   16 non-theorems, 7 theorems). It found a *second* unsoundness at once: the unifier did not thread bindings, so `all x.exists y.R(x,y)` proved
   `exists y.all x.R(x,y)`. Fixed in `resolution.rs` (`walk`, and the argument unified under the function part's bindings). NLTK has the same flaw.
3. **Naming** (done, `VOCABULARY-CLASHES.md`): Signature, Model, Form, Plan, Feature, Mark, Entity, Frame, Valuation, Concept, Judgment, Kernel.

## 1. The two `mod.rs` moves (mechanical, no behaviour change) (**done**)

`meta_frame/mod.rs` (2,088 lines) and `logic_frame/mod.rs` (772 lines) move their bodies into `frame.rs`; `mod.rs` keeps wiring only.
Exit: `cargo check --all-targets` and the full lib tests pass unchanged.

## 2. The Frame protocol and DataFrames-only persistence

Per `FRAME-PROTOCOL-DESIGN-NOTE.md`. In slices, one Concept at a time, deleting the old JSON as each moves:

1. `core/frame.rs`: the protocol *types* are **done** (`FrameError`, `FrameSchema`, `ConceptFrames`, `ConceptDriver`). The Idea-root verbs (Beginning, End,
   the chain check, write-record-last) wait for a second driver, so they are designed from two Concepts and not one.
2. **Corpus** (Appendix A of the note): **done**. `corpus/frames.rs` (`CorpusFrames`, six frames), `FrameFolder::write_concept`/`read_concept`; `layers.json` is gone,
   the tamper test edits a `layer_tagsets` row.
3. **Model**: **done**. `model/frames.rs` (`ModelFrames`: `model`, `form_attributes`, `form_relations`, `form_sorts`, `structure_nodes`, `structure_edges`);
   feature structures as a node and an edge table (`feature/frames.rs`, `FeatStructFrames`, a tree whose reentrance is `reentrance-def` and `reentrant`
   nodes joined on `reentrance_id`, so the round trip is exact and Polars recovers the sharing); `mf/model/*.json` is gone. (A `Signature` table for
   `cons` is not stored yet: the Form's `Signature` is derived from its `MeaningSchema`.)
4. **Feature and Plan**: **done**. `feature/frames.rs` (`FeatureFrames`: `features` with status and ground, `dependencies`, `mark_nodes`/`mark_edges`; the admission
   frame is merged into `features`) and `plan/frames.rs` (`PlanFrames`: `plan`, `plan_steps`, `plan_columns`; *our* Plan, with raw steps recorded by kind). The
   `mf/plan/*.txt` rendering is not stored. Still to do: the Polars plan under `bf/` (`.dsl` bytes and `explain.txt`) and `mf/image`.
5. **Language and Logic**: **done**. `language/frames.rs` (`LanguageFrames`: eight frames, every module re-fingerprinted on read) and `logic/frames.rs` (`LogicFrames`:
   admission outcome, formulas, proofs; the outcome is compared with re-admitting the stored modules). The Box 3 image too (`model/frames.rs`, `ImageFrames`).
6. **The instance and the manifest: done.** `core/frame.rs` has `Instance` (a row per Frame: `level`, `beginning`, `end`, `mode`) and `ConceptPrint` (the fingerprint each
   Concept's frames had when written); `history/NNNN.instance.parquet` is written last and `history/NNNN.concepts.parquet` before it; `verify` recomputes every Concept's
   fingerprint from its stored frames (`ConceptTampered`), so a frame altered after it was written is found even if it still reads. `frame.parquet` is the manifest.
   `StageEntry` is now assembled from the frames, not stored. **Left, and a decision:** the Polars plan under `bf/` (`lazyframe/*.dsl`, `plan/*.dsl`, `plan/*.explain.txt`):
   rows, a binary column, or Feature expressions as expression trees. See the note below.
7. **QA pass: done.** One toolkit (`core/table.rs`: `Table`, `Rows`; `ConceptDriver::frames()`) and one set of conventions for every driver; see Appendix B of the note.
   Frame names changed in the process (for example `plan_steps` is now `steps`); the old names are gone.
Exit per slice: write, read back, `verify`, and a tamper test, all as DataFrames.

## 2b. The Model Builder (2026-11-13): **first slice done**

`model/builder.rs` (`FormBuilder`): the Form written one *judged* edit at a time (not a relational table builder): `root_sort`, `sort_under`, `drop_sort`, `license_sort|atoms|number|flag|node`, `drop_attribute`, `agree`. A malformed edit is refused with its ground and the Form is left as it was; an accepted one returns its `Compatibility`, read off `MeaningSchema::diff`. `FormBuilder::revising(form)` judges a revision against a Form that exists, and `MetaFrame::propose_form` says what the built Form would do to the Features already marked. `LayerForm::from_form(&form, "pos")` reads the Layer Form off the Model's Form (the Corpus presupposes the Model); `LayerForm::new` stays for a Corpus curated before any Model. `examples/dataset_corpus_from_model.rs` runs that Corpus side.

**The MetaFrame is its own game (author, 2026-11-13): it plays with the DataFrame engine only, and its definition and examples invoke no Corpus and no Language.** `model/formed.rs` (`FormedFrame`): the table a Form defines (a typed column per attribute: string for atoms and sorts, integer for a number, boolean for a flag; the key an attribute), rows judged by the Form with the same `check` that judges a Feature's mark (`insert`, `update`, `delete`, `read`; an unsaid cell is no cell), `over(form, &dataframe, key)` to take a DataFrame that exists under a Form row by row, and `propose`/`adopt` so a revised Form names the rows it would refuse before it is taken. `examples/dataset_meta_frame.rs` (parts inventory) runs it, then the MetaFrame over the appearance, then relational games including a join *through the sort hierarchy*. **The algebra** (`model/algebra.rs`): `keeping` (a flag), `keeping_value`, `keeping_under` (a sort and everything below it), `showing`, `joined_with` (equality), `joined_under` (through the shared sort hierarchy), `grouped` with `Total::{Count,Sum,Min,Max}`; join and group take `Keeping::{Matched,All}`. Each is measured against the Form(s) first and refused with a ground (a flag that is not a flag, a value the attribute can never hold, keys that cannot be the same kind, a name on both sides, hierarchies that are not one, a total over a non-number); it derives the Form of its result; Polars runs it; the result is taken under the derived Form row by row (`AlgebraRefusal::Unsound` if the rule and the engine disagree: this caught a real bug in the first `joined_under` with `Keeping::All`); and every result remembers how it was told (`FormedFrame::sentence`). Not yet: left key identity through joins (a join or group has no key), `rolled_up` as an operator, row lineage, order/distinct, and the Plan does not use any of this yet. Naming: the author asked that the word "Rational" not be used in code or docs; plain names only. Limits: columns are in name order (the Form keeps no order); a node is not a column; rows are records and the DataFrame is rebuilt on read. Known layering: the Form's Taxonomy/Signature machinery lives under `language/` and `model/core.rs` has NLP kinds; ignored for now (author), to be redesigned.
Left: Features are not built by the builder (they have their own admission); a `ValueReading` is the Corpus's convention and is not in the Form; the Model's `ModelSpec` and seed are still struct literals.

## 3. One Judgment shape

The Dataset already issues judgments in five shapes (Feature `RefusalReason`, module `ModuleRefusalReason`, `Compatibility`, layer valuation
accepted/refused, proof `Replay`). Give them one row shape (subject, level, verdict, reason, ground, fingerprints) as a frame, so the Agent
(TSJSON), the persisted instance, and the future ledger all read the same thing. Exit: each existing producer emits it; no new semantics.

## 4. The Dataset's own IR (how it views GDSL)

Per `GDSL-DEFINITION-DESIGN.md` section 12 and Appendix B: a `Program` record owned by the Dataset (corpus, form, layer, model, feature, module, formula, then),
its check (reference resolution, typed edges by kind, no ring, as admission over the statement graph: the `Dag` and typed-edge code we have), and
its lowering onto the objects that exist. Exit: the program of `examples/dataset_logic_frame.rs` written as IR records runs to the same result, and an
ill-typed record is refused with the same vocabulary as step 3.

## 5. Corpus editing (the payoff)

On top of 2 to 4: layer edits as instances (an annotation edit is a stage with a Beginning and End), `Compatibility` proposals for layer Forms taken up
by the editor, curation verbs that return Judgments. Exit: edit a layer, see the stale proofs and modules named, re-judge them.

## 6. The Logic, further

Prover9 as a `Prover` and Mace4 as a `ModelBuilder` returning a `Valuation` (a countermodel for a failed proof), both installed here; the tool and version go into the
`ProofTrace` premise fingerprint. Signature-based layer Forms (parse and dependency layers). Lean is a separate slice (not installed).

## Order I would take

0, then 1, then 2.1 and 2.2 (one Concept proves the pattern), then 3, then the rest of 2, then 4, then 5 and 6. Step 4 may move earlier if the author wants
GDSL to drive the Dataset sooner; it does not depend on 2.

## The Polars plan (provisional)

The Component persistent forms are not settled (2026-11-13, author): the Dataset's persistence is simple logic for now, and richer framing (user-defined types such as a
FormDB record, Document "Defined Types" in the Corpus) waits until those needs exist. So the Polars plan is stored the simple way: Polars' own serialized bytes in
a `Binary` column of a one-row frame (`base_frame/frames.rs`: `LazyPlanFrames`, `LoweredPlanFrames`), each its own Concept of the Base; the appearance is the `dataframe`
Concept; `explain` text is derived, not stored. **Nothing under `.frame/` is now anything but Parquet.** Options for later, when a plan needs to be queried or its
Feature expressions restored without the bytes: rows per node, or Feature expressions as expression trees (a node and an edge table).
