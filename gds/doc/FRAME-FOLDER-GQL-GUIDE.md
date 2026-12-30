# DotFrame, Folder, and GQL

This guide describes the current Kernel implementation. Its target is conceptual
validity: the explanation must agree with the code. Stored stages and checks
provide empirical evidence; admission and refusal grounds support reflexive
consistency; the End:Beginning chain records continuity relevant to dialectical
mediation.

This guide is a reading map for the current code. For schemas and individual
Component graph views, see [the Frame schema map](FRAME-SCHEMA-MAP.md).

## DotFrame and GraphFrame

**DotFrame** is the official name for the **folder-oriented Dataset** and its
`.frame` persistence. It is Organon's evolution of the DataFrame for **Logic
Execution**. Polars supplies the tables and computation. BaseFrame gives a
DataFrame appearance its deferred computation and execution Path. MetaFrame
and LogicFrame extend that execution through Model, Feature, and Plan, and
through Corpus, Language, and Logic. The `.frame` folder gives those Components
a filesystem layout whose saved stages can be verified and resumed.

**GraphFrame** is for **GraphDB Object Oriented Analytics**. Its design role is
to act as a **MultiDrop Super DotFrame client** and to use **Relate** for graph
database operations. Dataset owns the Logic Execution and its persisted stages.
`GraphFrame::from_dataset_stage` projects the [Concept graph](../src/collections/dataset/README.md#query-the-concept-graph)
of a saved stage into a read-only graph of its Pipeline Frames, Components,
local moments and Object Frames. A MetaFrame stage has 18 moments.
A LogicFrame stage has 27. Follow `FRAME_AXIS`, `COMPONENT_AXIS` or
`MOMENT_AXIS` between adjacent moments to vary one coordinate at a time.
Only positions present in the saved stage participate. The graph derives
these links when opened. They carry no assertion of Plan admission.
MultiDrop and the Relate backend are design direction.

## The DotFrame filesystem protocol

Dataset already implements part of the protocol. `FrameFolder::open` creates
the `.frame` directory tree or validates the existing layout manifest.
`FrameFolder` reads and writes Component Parquet tables, publishes the stage
record after its tables, and provides stage verification and resumption.
Dataset's BaseFrame Node and Link stores also use a temporary file and rename
to replace an individual Parquet file.

DotFrame depends on filesystem behavior across the entire folder. A complete
protocol still needs to establish what a reader can observe during a write, how
writers coordinate, and how the folder recovers from a partial stage write.

## The Frame:Component twelve

The three Pipeline Frames and their nine Components give the Frame:Component
system its twelve positions:

| Pipeline Frame | Component triad | Folder level |
| --- | --- | --- |
| BaseFrame | Node, Link, Path | `bf` |
| MetaFrame | Model, Feature, Plan | `mf` |
| LogicFrame | Corpus, Language, Logic | `lf` |

The DataFrame is the input/appearance involved in BaseFrame; it is not a fourth
Frame level or a folder named `df`. The version 3 `.frame` layout has `bf`,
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
* [`core/frame.rs`](../src/collections/dataset/core/frame.rs) defines the
  Oculus Frame → Component → Concept protocol. Its [driver](../src/collections/dataset/core/frame/driver.rs)
  resolves the owning Frame and all three moments of a Component. Direct
  Collect and the Concept graph both use `cell.concept()?`. For a saved
  stage, `cell.read(&folder, stage)?` returns the Component's named Object
  Frames as in-memory BaseFrames.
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

## From Model Form through Language and back

The Kernel can use an admitted Language Module to extend the next Model's
Form. The [archived study](../examples.old/logic_frame_feature_inference.rs)
illustrates this cycle over three Corpus documents. The [Oculus tests](../tests/oculus_frames.rs)
check the return both live and after reopening a Dataset.

```sh
cargo test -p gds --test oculus_frames module_form
```

| Step | What the example does |
|---|---|
| Model.Form | The Form licenses `text` as a sort under `animal`. |
| Features.FeatStruct | `Model::of_sort` and `as_feature` produce the mark `[text='dog']` and the Polars test `is_dog` from the same taxonomy. |
| Language.Structure | `structure_from_feature("is_dog")` pairs the mark with the Boolean answer for each document in the realized Corpus. |
| Language.Module | `structure.module("dogs")` retains the judgment and its Corpus witnesses. Logic checks admission. |
| Model.Form | After reopening the Dataset, `then_from_module("dogs", …)` adds the flag `is_dog` to the next Form. The next Feature can now ask `[-is_dog]`. |

The new flag permits **both** truth values. The first and third documents
say `dog`, so only the second document answers true to `[-is_dog]`.

Both `LogicFrame` and `ResumedLogic` expose `form_from_module(id)` to inspect
the proposed Form without changing the current one. `then_from_module`
applies it to a new stage. Ordinary `then` carries the existing Form unchanged.

The [return check](../src/collections/dataset/logic_frame/form.rs) covers a
direct Boolean row judgment from the current Fit. It requires a nonempty
Corpus, a complete set of matching document witnesses and a single scalar
test licensed by the Form. It compares each saved answer with the realized
column and the FeatStruct's reading of the tested attribute by document ID.
This checks the retained documents only. It establishes no universal law
over future inputs. A conflicting attribute declaration is refused.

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

## Workspace queries and stage queries

### Root Ocular Graph query

The proposed Ocular Graph gives a Program one graph reference to query. Its
definition specifies a shared Node LabelSpace, Relationship Types, Object
identities, and relationship endpoints for the nine Components in BaseFrame,
MetaFrame, and LogicFrame. Each Component owns the schemas of the Object
Frames that supply its projection. The [Object Frame inventory](FRAME-SCHEMA-MAP.md#object-frame-inventory)
lists the tables in a saved LogicFrame example.

`core/frame.rs` currently exposes `ConceptFrames::query::<D>` for a named
view of one Component. The proposed root query would resolve the graph
reference through the shared Frame protocol and use the Component drivers
to compose a single `GraphSources` pair. Polars can stack compatible Node
and Link projections and join rows where recorded keys establish an edge.
The query sees the whole logical graph, which lets the planner choose which
physical sources to scan.

### Stage access and query planning

A Stage Query is a Workspace Query whose sources project a selected stage.
The current LogicFrame Stage view brings together the Corpus, Language, and
Logic projections and references the BaseFrame and MetaFrame instances. This
already gives callers an explicit scope. A root GQL optimizer could use that
scope when the query selects a stage and use required labels, relationship
types, and properties to limit scans for a root query. Either plan must
preserve the requested graph scope and the query's matches. The root graph
definition and source selection still need to be implemented and measured.

The existing execution path takes a `GraphSources` pair and runs
`Statement::run_base`. The returned BaseFrame holds the requested result
and its executable Path. [The Nodes lesson](../examples.old/dataset_bf_node_gql.rs)
demonstrates this with explicit in-memory sources. The same execution
interface can accept graph sources composed from multiple Components.

A pre-transaction read is a separate workspace design question. It requires
sources that represent the state before the transaction's writes.

### DirectCompute and GML

The proposed flow is to resolve the Ocular Graph or a selected subgraph,
build a GraphStore projection, and supply its registered name to a GML
pipeline. [The GML Shell example](../examples.old/taskframe_shell_analytic_pipeline.rs)
already projects explicit Dataset sources and registers a `graphName`.
[DirectCompute](../src/projection/eval/form/mediation.rs) dispatches against
the supplied graph catalog. Resolving the Ocular Graph is the missing step.

`GraphSources::collect_graph_store` collects the source tables and builds
a separate in-memory topology with mapped IDs. This is the graph copy
boundary, although some property columns are shared through Polars clones.
The adapter currently translates relationship kinds to GraphStore types
and carries Node labels as properties. A GML pipeline that selects native
GraphStore Node labels needs that label mapping at the projection boundary.
Measure source scans, graph projection, and algorithm execution separately
before deciding whether to reuse a projected store.

## GQL lessons

These archived studies follow a graph binding through to a judgment
that can be reopened and inspected. The [Doctrine index](../Doctrine/INDEX.md)
lists the current Oculus study.

| Question | Example |
|---|---|
| How do we bind Nodes and follow Links? | [Nodes](../examples.old/dataset_bf_node_gql.rs), [Links](../examples.old/dataset_bf_link_gql.rs), [expressions](../examples.old/dataset_bf_path_gql_expressions.rs) |
| What does analytical CRUD change, and what survives reopening? | [RAM writes and explicit snapshots](../examples.old/dataset_bf_path_gql_write_set.rs), [Node table CRUD](../examples.old/dataset_bf_node_gql_crud.rs), [Link table CRUD](../examples.old/dataset_bf_link_gql_crud.rs) |
| What determines a Feature's admission or realization? | [MetaFrame mediation](../examples.old/dataset_mf_gql.rs), [appropriateness](../examples.old/dataset_mf_feature_gql_appropriateness.rs), [policies](../examples.old/dataset_mf_feature_gql_policies.rs), [Form revision](../examples.old/dataset_mf_model_gql_form_revision.rs), [two Bases](../examples.old/dataset_mf_gql_two_bases.rs) |
| Can we query the same modeling objects in RAM and on disk? | [MetaFrame save and continuation](../examples.old/dataset_mf_gql_saved.rs), [LogicFrame save and verification](../examples.old/dataset_lf_logic_gql.rs) |

The write-set lesson applies create, update, and delete batches to an in-memory
graph, reads each result through GQL, and separately saves each version as a pair
of Parquet tables. The Node and Link lessons exercise typed writes to individual
tables and reopen after each change. These examples demonstrate analytical CRUD
with explicit persistence. The two-file snapshots have no transaction spanning
the pair.

Use GQL to follow Component-owned relationships. Model’s `form` view
shows declarations. The combined Plan view links Models to Features with
`SEED` and `USES`.
Feature's `dependencies` view follows the DAG between Features, and `marks`
follows the nested attributes inside a mark. Plan's `definition` shows authored
order. These views are read-only. Changes to the underlying modeling objects
go through the Component APIs and are saved with the resulting stage.

The MetaFrame save lesson reads stage 0 again after saving stage 1, so the prior
Essence and its use as the next Seed are both inspectable. The LogicFrame lesson
queries Corpus witnesses, Language modules, and proof outcomes again from disk.
The saved records keep their stage boundaries.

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
3. [`dataset_mf_feature_frames.rs`](../examples.old/dataset_mf_feature_frames.rs):
   Component frames and the Feature dependency view.
4. [`dataset_dsl_frame_folder.rs`](../examples.old/dataset_dsl_frame_folder.rs) and
   [`dataset_dsl_oculus.rs`](../examples.old/dataset_dsl_oculus.rs): saved stages and an
   Oculus example. See the schema map for further Component GQL examples.
