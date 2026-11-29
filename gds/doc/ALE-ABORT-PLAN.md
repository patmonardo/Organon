# ALE abort: completed boundary

Status: ALE runtime removed on 2026-11-15. This records what was retained and
what a later Feature design may build on.

Layer: Logic, with Kernel representation and persistence consequences. Target:
conceptual validity. Empirical adequacy is checked by runnable Feature judgments;
reflexive consistency by one structure and graph authority; dialectical mediation
by retaining the Model's admissions, refusals, and revision evidence.

## Retained

- `Model`, executable `Feature`, `Plan`, and the `PlanSource` cleanup (`78edfaa`).
  Source binding stays in the Plan; Features carry operations and explicit
  structural judgment content.
- NLTK-style `FeatStruct` values, unification, reentrancy, and `MeaningSchema`
  checks over those values. `JudgmentInput::optional/required` supplies a partial
  structure; preparation and MetaFrame materialization record its standing.
- Taxonomy's concept hierarchy is retained as part of Kantian Logic, with
  operations needed by Model, Corpus, and Logic. Its sole
  graph representation is `core/graph.rs::Graph`, backed by one adjacency map.
  `dag.rs` contains the derived Polars closure and roll-up calculations (formerly
  `dag_frame.rs`);
  the slower alternate closure implementation was removed.
- NLTK-style FOL/Lambda `Expression`, semantic evaluation, and provers. The
  Corpus first-order consequence path remains. No general typed FOL/Lambda
  Feature engine is claimed.
- `FrameFolder` persistence for ordinary Feature structures, Model, Plan, and
  Language modules other than retired ALE Signatures.

## Removed

- `core/description.rs`, `core/structure.rs` (including its in-memory
  `Workspace`), `core/signature.rs`, `language/ale.rs`, and the ALE timing example.
- `MeaningSchema` conversion to ALE Signature and description-derived marks,
  `JudgmentInput::described`, and ALE description entailment in Logic.
- The former separate `core/dag.rs` object. Cycle checks, ordering, and frame
  serialization now use the graph in `core/graph.rs`; the current `core/dag.rs`
  is the renamed Polars calculation module, not that removed object.

A saved ALE Signature is recognized as a legacy payload and explicitly refused
with `ModuleError::RetiredSignature`. It is not silently reinterpreted.
The separate, older `DatasetWorkspace` folder helper under `core/workspace/`
was also removed after confirming that only its own tests and two examples used
it. `FrameFolder` remains the Dataset persistence path. Existing dataset files
on disk were not touched.

## Checked

`cargo check -p gds --all-targets` passed. `cargo test -p gds --lib` passed:
4,532 tests passed, 16 ignored after the workspace helper removal.
`dataset_lf_language_form` runs with explicit
`FeatStruct` judgments, and `dataset_mf_feature_judgment` still runs its row admissions,
refusals, empirical evidence, and revision comparisons. The old Language
Signature payload refusal has a focused test. A test expecting duplicate
Feature names to run was updated to reflect the existing name uniqueness rule.

## Future Feature work

`VOCABULARY-CLASHES.md` records the proposed Mark as a Term or Name grounded by
Reflection and borne by a Dharma. `JudgmentInput.structure` is only structural
content, not the whole Mark. Design Mark as Extension through one concrete
Model–Feature judgment, its evidence, and its revision behavior before adding a
new runtime mechanism. If a formula is needed, reuse the NLTK-style FOL/Lambda
implementation. Its full type system and `FeatBindings` integration are still
deferred.
