# Model Pipeline Component cleanup plan

- Date: 2026-11-17
- Status: Stage-return Model and Form subgraph implemented. The remaining work concerns Model state during preparation and execution.
- Layer: Kernel, with Logic consequences for admission and refusal.
- Target: conceptual validity and rationale coherence, checked against empirical adequacy in saved stages.
- Related: [Frame Components as Object Containers](ADR-2026-11-17-FRAME-COMPONENT-OBJECT-CONTAINERS.md) and [current Frame schema map](FRAME-SCHEMA-MAP.md).

## The present split

`model/component.rs::Model` owns the spec, Form, evidenced essence, and seed
force carried forward from a stage. It defines the Form subgraph. `ModelFrames`
retains the initial seed and input evidence, reconstructs Model, and delegates
the Form view to the Component. `ModelEssence` holds prepared Features and their
preparation report.

`model/runtime.rs::Model` is a different contract: an executable tagger/parser-style adapter with `apply`, optional fit/train/update/score methods, and a `ModelSpace` registry. Its `NoOp*` implementations and DSL callers belong to that compute surface. It is not the MetaFrame's concrete Model Component. `MeaningSchema`, `FeatStruct`, the Form builder, seed checks, `FormedFrame`, and algebra each carry real behavior; their size alone does not show that any of them is redundant.

## Target boundary

The next ownership question is how the Model state that enters preparation
relates to the Model returned by the stage. The initial seed and its input
standing must remain distinguishable from evidenced essence.

The Pipeline Model's responsibility is to provide a basis and Form under which Features are judged. Plan retains control of Feature admission and lowering. `ModelEssence` may remain the *prepared judgment result* because it includes Features and a report, rather than becoming the Model Component itself. `ModelFrames` remains the persisted representation and `ConceptDriver` authority. The language compute adapter should have a distinct name and home so that `Model` can name the Pipeline Component without ambiguity.

## Ordered work

1. **Characterize one stage.** Trace `ModelSpec` plus seed and Form through `MetaFrame::build`, preparation, materialization, `ModelFrames`, folder read back, and `then`. Record which values are authored, computed, evidenced, or merely stored. Use one existing Frame fixture and one refusal case as acceptance examples.
2. **Separate the compute adapter.** Inventory external uses of `model/runtime.rs::Model` and `ModelSpace`, including DSL and prelude exports. Give that trait an explicit compute role and compatible migration path before introducing a concrete type named `Model`. Do not make its optional no-op methods part of the Pipeline Component contract.
3. **Introduce the Component by reuse.** The stage-return Model now lives in `model/component.rs`. MetaFrame and FrameFolder return that value, and the Component defines its Form subgraph.
4. **Tighten ownership.** Keep preparation and its feature report in `plan/prep.rs` until a concrete dependency shows a Model method belongs elsewhere. Keep `ModelFrames` and its semantic read-back checks in `model/frames.rs`. Update callers and documentation after the Component has one stable API; retire any wrapper that then only mirrors its fields.

## Acceptance checks

- A stage builds, materializes, saves, resumes, and advances with the same Model identity, Form, seed force, and evidenced essence.
- The seed's standing remains checked against the original input, including a recorded unreadable or refused case; a Plan cannot hide the counterexample by changing the appearance.
- Inappropriate and contradictory Features keep distinct grounds. A revision of the Form does not silently reinterpret previously recorded judgments.
- `ModelFrames` round trips and fingerprints the same state; existing `.frame` fixtures remain readable without an implicit migration.
- The language compute trait and registry remain callable through an explicit compatibility path while their callers are migrated.

Focused existing checks include the Model frames round trip and refusal tests, the folder's persistent Model, seed standing, resume and replay tests, and the MetaFrame preparation and materialization tests. Broaden testing only if a changed boundary exposes another concrete risk.
