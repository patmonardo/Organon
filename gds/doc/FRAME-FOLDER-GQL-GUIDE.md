# Frame, Folder, and GQL

This guide describes the current Kernel implementation. Its target is conceptual
validity: the explanation must agree with the code. Stored stages and checks
provide empirical evidence; admission and refusal grounds support reflexive
consistency; the End:Beginning chain records continuity relevant to dialectical
mediation.

This guide is a reading map for the current code. For schemas and individual
Component graph views, see [the Frame schema map](FRAME-SCHEMA-MAP.md).

## The Frame:Component twelve

The three Pipeline Frames and their nine Components give the Frame:Component
system its twelve positions:

| Pipeline Frame | Component triad | Folder level |
| --- | --- | --- |
| BaseFrame | Node, Link, Path | `bf` |
| MetaFrame | Model, Feature, Plan | `mf` |
| LogicFrame | Corpus, Language, Logic | `lf` |

The DataFrame is the input/appearance involved in BaseFrame; it is not a fourth
Frame level or a folder named `df`. The version 2 `.frame` layout has `bf`,
`mf`, `lf`, and `history`, plus a manifest. Each Frame level has the three
Component directories listed above. Version 1 uses older directory names.
`history` holds stage records and images, not another Component triad.

The twelve describe the organization of Frames and Components. They do not
by themselves establish twelve sequential operations or mean that every stage
populates every Component. In particular, LogicFrame Components are written
when a LogicFrame stage is supplied.

## Who does what?

* The **Pipeline Frame** holds and relates its Component triad. MetaFrame
  materializes a stage; LogicFrame relates the BaseFrame and MetaFrame and
  carries Corpus, Language, and Logic.
* A **Component** owns its objects, their persisted schemas, and their
  reconstruction rules. Its `ConceptDriver` supplies those rules.
* [`core/frame.rs`](../src/collections/dataset/core/frame.rs) supplies the
  shared protocol. `ConceptFrames` collects a Component's named Object Frames
  as in-memory BaseFrames. Drivers convert Component state to and from those
  frames; an Object Frame's table is not itself another Pipeline Frame level.
* [`core/folder.rs`](../src/collections/dataset/core/folder.rs) places the
  Component frames on disk and manages persisted stages, their records,
  verification, and resumption. It uses the Components' drivers rather than
  defining all their object schemas itself.

The three Components per Frame are not a count of Parquet tables. A Component
may need multiple Object Frames; their number and schemas are Component-owned.

## From execution to a saved stage

1. MetaFrame materialization supplies a stage and a BaseFrame: Node carries
   the DataFrame appearance, Link the deferred computation, and Path the
   lowered plan. Model, Feature, and Plan supply their own persisted state.
2. `FrameFolder::write_stage` writes those Component frames; for a
   `write_logic_frame` stage it also writes Corpus, Language, and Logic.
   Component fingerprints and the stage instance record follow, with the
   instance record last. The record is how the folder identifies a stage.
3. The BaseFrame stage records Beginning and End fingerprints. The next stage
   must begin at the preceding End; the Folder checks this on write and during
   verification. BaseFrame and MetaFrame share these recorded fingerprints.
   LogicFrame instances have their own Beginning and End; verification checks
   their continuity when consecutive stages both have an `lf` instance. The
   record has no independently represented `Middle` object.
4. `read_concept` reads Parquet tables and asks the Component driver to
   reconstruct them. `verify` checks Component fingerprints, appearance and
   continuity, and replays saved Logic proofs. `resume` checks the last
   appearance and reads its Model and stage for continuation; `resume_logic`
   resumes a LogicFrame stage. `resume` does not verify the whole folder.

Restoration has limits: a Plan containing raw-expression steps cannot be
restored as a Feature-based Plan, and replay refuses Preview stages. The stage
record being written last is not a claim of general transactional guarantees.

## Where GQL enters

`core/frame.rs` imports the new BaseFrame `gql_ir::AstNode`, `GraphSources`,
`Statement`, and query arguments. `ConceptFrames::query::<D>` does the following:

```text
Component Object Frames
  → D::from_frames validates reconstruction
  → D::graph_sources supplies a named Component-owned graph view
  → Statement(query AST, graph sources)
  → BaseFrame Runner → result BaseFrame (Node, Link, Path)
```

This is a shared query interface over views supplied by Component drivers.
For example, Feature's `dependencies` view presents Features as Nodes and
their dependencies as Links. Drivers without the requested view refuse it; an
arbitrary table does not automatically become a graph. The query accepts the internal AST; this path alone does not
establish full textual GQL parsing or language conformance. See
[`Statement`](../src/collections/dataset/base_frame/statement.rs) and the
schema map for implemented views and examples.

The Folder's ordinary stage reads and writes use Parquet and `ConceptDriver`
reconstruction. `ConceptFrames::query` is a separate, read-only path over a
Component view; it does not write changes back through Component validation.
The graph view is an interpretation of Component state, not its persistence
schema. GQL does not currently manage the Folder's stage lifecycle.

## GQL–ML walkthroughs

These expositions stay within the BaseFrame–MetaFrame dyad. GQL supplies graph
bindings; ML authors Model–Feature–Plan work over that input. Run each with
`cargo run -p gds --example <name>`:

| Example | What to watch |
|---|---|
| [`dataset_gql_metaframe`](../examples/dataset_gql_metaframe.rs) | GQL input, Feature admission/refusal, queryable mediation, and executable Path |
| [`dataset_gql_metaframe_saved`](../examples/dataset_gql_metaframe_saved.rs) | Save, reopen, replay, inspect saved Features, and continue from the saved appearance |
| [`dataset_gql_ml_policies`](../examples/dataset_gql_ml_policies.rs) | Actual relationship properties feeding one reusable ML recipe under two selection policies |
| [`dataset_gql_ml_appropriateness`](../examples/dataset_gql_ml_appropriateness.rs) | Feature proposals checked against Model Form, accumulated content, and available input; the same bytes Feature admitted in a separate Model |

The policy example retains each matched Link's identity. Two Links connecting
the same Document and Topic remain separate input occurrences. All three
Feature definitions are admitted under both policies; the Plan's row selection
changes with the minimum score. Feature admission and row selection are
different operations. The score is an authored review convention.

The appropriateness example declares a Model-level measurement unit. Form
licenses characters and bytes, but the first compatible proposal establishes
characters in the accumulated content. The bytes proposal is appropriate to
Form yet contradicts that content. A third proposal exceeds Form, and a fourth
cannot resolve its missing input column. GQL reads the distinct decision
grounds from the Feature Objects. These are checks of supplied structural
proposals and executable operations; the runtime does not infer a proposal's
meaning from its expression. Running the unchanged bytes Feature in a separate
Model shows why admission depends on context.

## Reading order

1. [`core/frame.rs`](../src/collections/dataset/core/frame.rs): `ConceptDriver`,
   `ConceptFrames`, and `ConceptFrames::query`.
2. [`core/folder.rs`](../src/collections/dataset/core/folder.rs): layout,
   `write_stage_with`, `read_concept`, `verify`, and `resume`.
3. [`dataset_component_frames.rs`](../examples/dataset_component_frames.rs):
   Component frames and the Feature dependency view.
4. [`dataset_frame_folder.rs`](../examples/dataset_frame_folder.rs) and
   [`dataset_oculus.rs`](../examples/dataset_oculus.rs): saved stages and an
   Oculus example. See the schema map for further Component GQL examples.
