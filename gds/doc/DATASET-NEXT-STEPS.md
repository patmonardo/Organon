# Dataset: next steps (2026-11-13)

Scope: the Dataset only (the Subject system: `bf`, `mf`, `lf`, the Concepts under them). Not in scope, because they work and are not
speculative: the Form Server, Program Features, GraphFrame, TaskFrame and Shell Daemons. The Dataset is the final arbiter of Meaning:
GDSL IR arrives as records, and the Dataset decides what each statement *means* by checking it (Form before Essence), admitting or refusing it
with a ground, and judging what the data realizes. These steps make that explicit and persistent.

Everything here is a proposal for the author to reorder. Each step has an exit criterion.

## 0. Hardening what was specified yesterday (small, first)

The typed feature logic and the Model were refined only yesterday, so they are new. Known rough edges, all found while building:

1. **`TableauProver` overflows the stack** on a tagset with the disjointness axioms (`logic/consequence.rs` notes it). It should return an
   error, not crash. Exit: a bounded depth and a test that gives `InferenceError`.
2. **Resolution was unsound until yesterday** (Skolem witness fixed in `ml/nlp/sem/skolemize.rs`). Add a few more soundness
   regressions (known non-theorems must not be proved). Exit: a small table-driven test of non-theorems.
3. **Naming**: TS `signature` (an entity's operational interface) is not our `Signature` (appropriateness); TS "Model" is the data layer. Note both in `Doctrine` or
   the ADR so shared records do not confuse them.

## 1. The two `mod.rs` moves (mechanical, no behaviour change)

`meta_frame/mod.rs` (2,088 lines) and `logic_frame/mod.rs` (772 lines) move their bodies into `frame.rs`; `mod.rs` keeps wiring only.
Exit: `cargo check --all-targets` and the full lib tests pass unchanged.

## 2. The Frame protocol and DataFrames-only persistence

Per `FRAME-PROTOCOL-DESIGN-NOTE.md`. In slices, one Concept at a time, deleting the old JSON as each moves:

1. `core/frame.rs` (the Idea-root protocol: Beginning, End, the triad, the chain check, write-record-last) with `BaseFrame` first.
2. **Corpus** (Appendix A of the note): `layer_forms` and `layer_tagsets` frames replace `layers.json`.
3. **Model**: `model` (the spec, one row), the schema as edge and appropriateness tables (`Taxonomy::to_frame`, a `Signature` table, `cons`),
   the essence as a `FeatStruct` node table plus an edge table (the "named subgraph").
4. **Feature and Plan**: Features as rows; our `Plan` as rows (step, kind, names, expression text); the Polars plan is *derived*, only its
   explain text and fingerprint are stored.
5. **Language and Logic**: modules (as frames by payload kind), formulas, proofs, refusals.
6. The instance record (`history`) and `folder.rs` reduced to the util.
Exit per slice: write, read back, `verify`, and a tamper test, all as DataFrames.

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
