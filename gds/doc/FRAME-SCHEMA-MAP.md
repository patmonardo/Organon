# DotFrame schema map

**DotFrame** names the folder-oriented Dataset together with its `.frame`
persistence. This map describes the schemas of the tables managed by the
folder lifecycle.

For an overview of the Frame:Component twelve, Folder lifecycle, and GQL entry,
see [DotFrame, Folder, and GQL](FRAME-FOLDER-GQL-GUIDE.md).

The Component ownership boundary is specified in
[Frame Components as Object Containers](ADR-2026-11-17-FRAME-COMPONENT-OBJECT-CONTAINERS.md).

Status: implemented layout version 3. Layer: Kernel, with Logic consequences.
Target: conceptual validity. The empirical check is a saved stage that reads back;
reflexive consistency is the recorded admission and refusal; mediation is the
stage chain and its revision evidence.

The `dataset_*` walkthroughs and their Cargo commands refer to the
[archived examples](https://github.com/patmonardo/Organon/tree/13978b362c433f50d6fb0ee17be8a9790b94ea55/gds/examples)
at `13978b36`. For current persistence checks, run
`cargo test --locked -p gds --test oculus_frames`.

## Pipeline Frames and Persisted Objects

**One Frame, one Concept, three Component Drivers, many Objects.**

[The Absolute Idea](ABSOLUTE-IDEA.md) gives the rationale.
[OCULUS](../src/collections/dataset/core/idea.rs) declares both triads.
The Rust name `ConceptDriver::COMPONENT` identifies the individual contribution.
The version 3 column `concept` retains its historical spelling on disk.

Folder layout and Polars plan compatibility are separate checks. A version 3
manifest can open even when Polars cannot decode a saved Link computation
or Path plan. Use `FrameFolder::verify` to check the saved stages. An
incompatible `DSL_SCHEMA_HASH` requires a compatible Polars reader or a new
recording from the original source.

BaseFrame, MetaFrame, and LogicFrame are root Pipeline Frames. Each manages its
three Components: the established Kernel **3 × 3 plane**. Concept determines
each Component's object system. [Reality and the Two Truth Pipeline](REALITY-ABSOLUTE-PIPELINE-DESIGN.md)
records the proposed Kernel and Agent cubes, their shared Being–Essence–Concept
articulation, and the distinct Kernel–Reality–Agent mediation. This map
covers persistence; it does not claim implementation of that Reality architecture.

BaseFrame's runtime positions are Node, Link, and Path. They hold the
DataFrame appearance, deferred Feature computation, and lowered execution plan.
Each Component defines and reconstructs its persisted objects through its own
`ConceptDriver`. Version 3 saves them under `bf/node`, `bf/link`, and `bf/path`.
The standard object tables are `properties`, `computation`, and `plan`.
Link can also save a materialized LinkColumn in `properties`.
When a stage keeps MATCH results, Path writes its saved walks to
`bf/path/properties` and `bf/path/steps`. Each walk names its Mark, records
its length and optional total weight, and refers to the Nodes and Links in
traversal order. The `walks` graph view exposes the Path properties to GQL.
The Model example saves the agreement's right-operand walk and resolves it
against the reopened Model Form.

Each Component owns a collection of named Polars tables, called **Persisted
Object Frames**. The tables represent Persisted Objects; their schemas and
reconstruction rules belong to the Component's `frames.rs`. `ConceptDriver`
preserves and validates that state. The number of tables is independent of the
Component triads, and objects and tables need not correspond one to one.

### Object Frame inventory

The nine Components declare 39 required tables. For Model, Plan, Corpus and
Logic, the first required table holds the Principle of the Component.
`ConceptDriver::SPEC_TABLE` identifies it for readers. A missing specification
table invalidates a saved Component. Its presence is an invariant. The fields
of each Spec are provisional. In particular, LogicSpec currently describes
module admission only. Feature and Language carry structural content.
Link, Path and Language can also have additional tables.

| Component | Count | Object Frame tables |
| --- | ---: | --- |
| Node | 1 | `properties` |
| Link | 1 | `computation` |
| Path | 1 | `plan` |
| Model | 5 | `model_spec`, `form_attributes`, `form_relations`, `form_sorts`, `model_features` |
| Feature | 4 | `features`, `dependencies`, `featstruct_nodes`, `featstruct_edges` |
| Plan | 4 | `plan_spec`, `steps`, `columns`, `inferences` |
| Corpus | 7 | `corpus_spec`, `sources`, `documents`, `annotations`, `text`, `layer_forms`, `layer_tagsets` |
| Language | 8 | `modules`, `selection`, `ports`, `sorts`, `declarations`, `constraints`, `counts`, `lexicon` |
| Logic | 8 | `logic_spec`, `theory`, `admitted`, `edges`, `refused`, `formulas`, `proofs`, `assumptions` |

`LanguageFrames`, `ModelFrames`, and the other Component persistence adapters
construct and reconstruct object state. They have no independent pipeline stage
lifecycle. `FrameFolder` writes and reads their tables under the owning root
level and Component name. See the [terminology decision](ADR-2026-11-17-FRAME-COMPONENT-OBJECT-CONTAINERS.md#pipeline-frames-and-persisted-object-frames).

### In-memory frames and Component graph views

`core/frame.rs::ConceptFrames` now retains named BaseFrames. Its DataFrame
accessors expose their Node appearances to the existing adapters and Parquet
IO. `with_base`/`base`/`bases` retain and inspect the computation and Path in
memory. Replacing an unrelated table preserves those paths. Content
fingerprints and the current saved table schemas still describe appearances;
this step does not persist a new execution history for every Object Frame.

Corpus is the rule system of LogicFrame. Start with
[`corpus/component.rs`](../src/collections/dataset/corpus/component.rs).
`CorpusSpec` holds the declaration. `Corpus` holds the evidence.
`CorpusFrames` brings the evidence under the layer Forms through
`from_seed`, `rules`, `expand_rules` and `grounds`.
The rule checks live in `corpus/rules.rs`, annotation operations in
`corpus/annotation.rs` and the two GQL views in `corpus/provenance.rs`.

`corpus/frames.rs` validates the six evidence tables and the required
`corpus_spec` table. Its single row holds a `CorpusSpec`
with a nonempty `id`, `subject` and `scope`. Text ingestion uses the initial
Document table fingerprint as the ID and scopes the Corpus to the supplied
documents. Use `Corpus::with_spec` to supply a domain declaration.
Revision preserves the declaration. It contributes to the initial LogicFrame
Beginning and each End while Document witnesses still identify source content.
Each later Beginning takes the preceding End. A Corpus artifact has a separate
BaseFrame builder outside these tables.

A Corpus formed from an accepted Seed saves three optional tables together.
`corpus_model` stores the Model ID, kind, input, output, description and
Seed force. `seed_nodes` and `seed_edges` preserve the typed mark under the
same ID. Rule expansion changes the layer tables while this declaration
stays fixed. Earlier seven-table corpora remain readable.

In memory, Corpus holds the source, document, and annotation BaseFrames directly
and retains them through reconstruction. The working text Dataset still crosses the
driver boundary as an appearance. The saved format remains Parquet appearances.

`ConceptFrames::query::<D>(view, query, args)` is the shared GQL query entry.
Use `FrameFolder::query_concept::<D>` to run the same query against a saved
stage. The folder reopens named BaseFrames from their Parquet appearances and
then delegates to the shared query entry. Model and Feature build their named
Object Frames as BaseFrames and reconstruct them through the shared row reader.
The driver validates reconstruction and supplies its Component-owned
`graph_sources` interpretation. An arbitrary table does not automatically
become a graph. The Feature Component defines the `dependencies` view:
Features are Nodes and their existing dependency edges are `DEPENDS_ON` Links.
Admission/refusal fields remain properties, and isolated Features remain Nodes.
Queries leave the Component's Object Frames unchanged. Inverse mutation of a
view through Component validation is a subsequent step, not implied here.

The standalone MetaFrame stores one set of `base.*.parquet` tables for the Dataset.
`ModelFrames.models`, `FeatureFrames.features` and `PlanFrames.plans` hold the
records. Form rows and Feature links carry `model_id`. The role and force belong
to the `(model_id, feature_id)` link. A Model can reference a Plan by `plan_id`.
Steps, columns and inferences use that same Plan ID and local step positions.
`Plan::spec()` gives the source-independent `PlanSpec` saved in these four
tables. `PlanSpec::bind` restores the name and ordered Feature operations on
a chosen `PlanSource`. Raw steps retain only their kind and prevent binding.
A numbered stage checks the Model's Plan reference and exposes the declaration
through `Restored::plan_spec`. Feature admission still happens under the Model's Form.
See [Plan and MetaFrame](PLAN.md#reopen-a-plan) for the distinction between
rebinding a declaration and reading the executed Path, and
[Directory](DIRECTORY.md) for a readback example and compatibility notes.

`FeatureFrames::from_materialization` captures Feature admission, status and
marks. Run `dataset_mf_feature_frames` to materialize Features, query their
dependency view and reconstruct them without opening a folder.

For a focused Feature walkthrough, run `dataset_mf_feature_gql`. It queries
decisions and dependencies alongside the separate `marks` graph, then repeats
the queries on the verified saved stage. Each `featstruct_id` matches the owning
Feature’s `feature_id` within this scope. These
records do not contain the executable Feature expressions.

The Model Component defines the `form` subgraph of the Model Mark. ModelFrames
reconstructs Model and delegates to that definition through the query API. Its Model,
attributes, permitted meanings, declared relations and taxonomy sorts are Nodes.
`HAS_ATTRIBUTE`, `ALLOWS`, `HAS_RELATION`, `HAS_SORT` and `SUBTYPE_OF` connect
them. Agreement Objects retain their scope and left/right path properties;
reading a declaration does not establish satisfaction by observations. In shared views,
Model IDs distinguish equal Form paths. The Model node's `name` retains its ModelId.
Model builds the Node and Link query tables from its Form. The combined
Plan view follows `SEED` and `USES` links from Model to Feature. The
`force` property on `SEED` is `focus` or `axiom`.
ModelFrames owns `from_materialization`, replacing the Model snapshot assembly
previously in `folder.rs`. Run `dataset_mf_model_gql` for the walkthrough.

The Form view follows an attribute to its resolved taxonomy sort through
`LICENSES_SORT`, and an agreement to its resolved attributes through
`LEFT_OPERAND` and `RIGHT_OPERAND`. Operand paths are relative to the Form that
declares them. A declaration with an unresolved reference remains inspectable
through its properties. The example runs the same traversals in RAM and after
reopening the saved Model. These relationships are projected from the existing
Model tables.

These Component views are read-only; WriteSet mutations still have no inverse mapping
through the Model's validation into its Object Frames.

Plan's `definition` view exposes its authored steps and their column and sort
references. `PlanFrames::mediation_sources` also projects the Plan together
with the Model and Feature records supplied for a stage: `UNDER_MODEL`,
`CONSIDERS`, and Feature `DEPENDS_ON` Links make the stage context queryable.
The caller must supply all three Components from the same stage; validation of
each Component does not establish that shared provenance. `CONSIDERS` includes
refused proposals. Column references are not resolved Feature identities. Run
`dataset_mf_plan_gql` to compare the live and reopened stage and its BaseFrame Path.

`MetaFrameMaterialization::stage_sources` projects the realized MetaFrame
instance together with its Model, Feature and Plan Component records. Its
`HAS_MODEL`, `HAS_FEATURE` and `HAS_PLAN` Links expose the triad; the Plan's
steps and Feature decisions and dependencies remain available in the same
graph. Beginning, End and mode are stage metadata repeated on the graph Nodes.
`MetaFrame::stage_sources` accepts the instance and Component Frames explicitly
for a reopened stage. The caller must supply records from the same stage and
verify folder provenance separately. Run `dataset_mf_gql` for the GQL
input, materialization, root view and saved-stage comparison.

Path implements the `definition` view: Path owns its ExecutionPlan and optional
GraphSources, and `HAS_PATTERN`/`HAS_ELEMENT` connect its Pattern and element
occurrences. `NEXT` preserves element order; positions preserve Pattern order.
NodeLabel, LinkType and PropertyConstraint nodes expose declared names. Element
properties describe direction, hop bounds, graph scope and matching flags.
Repeated identifiers and anonymous elements retain separate occurrence IDs.
The view does not scan the bound data graph, execute the lowered plan, or expand
opaque expressions/optimizer trees. Existing Object Frames still own those
executable definitions; cursors/bindings restart on reconstruction. Run
`dataset_bf_path_gql` to inspect a definition, match actual records and reconstruct
the Path. Persistence schemas and folder layout have not changed.

PlanFrames implements the authored Plan's `definition` view: `HAS_STEP` owns
ordered PlanStep objects, and `NEXT` connects successive occurrences. `PROJECTS`,
`READS`, `WRITES` and `INFERS_SORT` connect steps to column/sort references. These
references are not reconstructed Feature Components. Raw steps expose only the
operation names retained by existing Object Frames. View-local occurrence IDs
preserve repeated references; queries neither run nor mutate the Plan.
`dataset_mf_plan_gql` inspects these Objects before materialization, then shows the
resulting BaseFrame Path's lowered operators, optimized explanation and replay.
Plan continues to own admission/inference and lowering; Path retains the lowered
executable computation. No new optimizer, persistence schema or folder layout is
introduced. Layer: Kernel. Target: conceptual validity, checked against actual
execution, unchanged Object Frames and existing restoration rules.

`MetaFrameMaterialization::mediation().binding_sources()` now makes the existing
Model–Feature–Plan binding report queryable. Its graph contains typed binding
endpoints and recorded relation names: Model `conditions` every submitted Feature,
and admitted Features `projects` toward Plan. Refused Features retain their Model
binding without a Plan binding. This is a view of the report, not a complete stage
inventory or a new execution controller; report provenance stays separate.
`dataset_mf_gql` carries a GQL-produced BaseFrame into `Plan::from_base`,
executes named Features under a Model Form, queries the resulting bindings, and
inspects/replays the Polars realization through the BaseFrame Path. The ML Plan
and its lowered Path retain their distinct responsibilities.

`MetaFrameMaterialization::inspect()` borrows that realized BaseFrame–MetaFrame
stage and keeps both sides explicit: `base()` exposes Node/Link/Path realization,
`meta()` exposes Model/Feature/Plan determination, and `admission()` exposes the
recorded decisions. Display includes the output schema, authored Plan/source,
Feature decisions with refusal grounds, derived dependency order and operators.
Formatting does not evaluate, optimize, serialize or save a plan. Dependency
order includes refused definitions and is not a runtime event trace. The source
description refers to the authored source, not a retained copy of every resolved
input or Preview slice. Begin/End fingerprints are the actual recorded receipts.
The existing `dataset_mf_gql` walkthrough demonstrates this inspection.

CorpusFrames supplies a read-only `provenance` view. A declared Corpus exposes
`name` (its ID), `subject` and `scope` on the Corpus node.
Corpus owns Source, Document and Layer nodes. Documents are `GROUNDED_IN`
Sources and own Annotations through `HAS_ANNOTATION`. Annotations link to layers
through `IN_LAYER` and retain spans, values and their full provenance tuple.
Document and Annotation occurrence IDs are local to this view. Equal content
hashes do not merge Document occurrences, and equal annotation values do not
merge provenance records. Legacy Documents without fileids use content-hash keys;
an ambiguous annotation reference is refused rather than assigned arbitrarily.
The view checks Source/Document references and reuses layer Form reconstruction
and guideline pin checks. Undeclared annotation layers have reference nodes but
no invented Form. Layer membership does not establish value validity or guideline
currency. Working text, extra Feature columns and taxonomy edges remain in their
original Frames. Run `dataset_lf_corpus_gql` for witnesses, two annotators and layer
queries.
The opt-in `layer_form` view adds each declared layer's tagset to that graph.
`HAS_SORT` connects a layer to its sorts, `LICENSES_SORT` identifies the declared
bound, and `SUBTYPE_OF` follows a direct tagset edge. `READS_AS` connects an
annotation to a known sort as read by the current Layer Form, regardless of
the annotation's guideline pin or whether the sort falls under the licensed
bound. Unknown sorts remain visible as `read_sort` values on annotations.
Layer: Kernel; target: conceptual validity, preserving empirical witnesses and
the grounds of interpretation in queryable records.

Language owns Structures and their projections. A Structure's content ID
covers its FeatStruct, full Feature judgment and Corpus selection. Add one
directly with `Language::add_structure` or submit a Module from
`Structure::module` or `module_where`. The latter records the original Structure
even when the Module selects just one Document. Saving a Language with any
Structures adds five tables.

| Table | Content |
| --- | --- |
| `structures` | One ID per Structure, with Model, Feature, stage End and data type when realized |
| `structure_nodes`, `structure_edges` | FeatStruct trees keyed by Structure ID |
| `structure_values` | Document, witness and nullable value across the entire domain |
| `module_structures` | Direct Module to source Structure references |

On reopen, `saved.lf.language.structure(&id)` retrieves the complete Structure.
Use `saved.lf.language.modules()` to inspect submitted Modules, including refusals.
Direct projections recover values from it using their own saved selections.
Reconstruction checks IDs, witnesses and Module fingerprints. Replacing
Modules preserves Structures. Replacing Language replaces both. Earlier
module-only saves and inferred judgments retain their original payloads.

LanguageFrames supplies the `modules` view. `HAS_STRUCTURE` connects Language
to a Structure and `DERIVED_FROM` links each direct projection to its origin.
Language preserves the submission order of its Modules.
`FITTED_FROM` connects recorded Corpus witnesses, `HAS_PORT` connects
provided/required ports, `COUNTS` exposes vocabulary observations, and `MAPS`
exposes fitted lexicon entries. Module fingerprints are checked by the existing
reconstruction path before querying. Witness references do not fetch or certify
the current Corpus, and ports do not independently establish admission. Run
`dataset_lf_language_gql` to fit modules, query their records, reconstruct them and
run the restored tagger payload.

The `judgment_values` view extends `modules` for a Feature judgment produced
through Language's Structure. `HAS_JUDGMENT` connects the module to its recorded
Model, Feature, stage End and data type. `HAS_VALUE` preserves each document
occurrence, including null values. `HAS_WITNESS` follows a matching document
reference in that module's recorded Corpus selection. Values are stored as
optional strings alongside their original data type. Run `dataset_lf_language_gql_witnesses`
to inspect these records in Polars and repeat the query on a verified saved stage.

The single `logic_spec` row declares the basis of admission. The
`dependencies` mode checks module dependencies alone. The `over_corpus`
mode also checks witnesses against the identified Corpus. The local ID is
`logic:dependencies` or `logic:over_corpus:<corpus_id>`. The row stores the
result fingerprint separately. Stage replay checks both the declaration and
the admission result.

For now each saved Logic has one `theory` row, even with zero formulas.
`theory.logic_id` references `logic_spec.id`. The Theory ID appends `/theory`
to the Logic ID. The reader checks each `formulas.theory_id` and the saved
`formula_count`. This provisional Theory groups submitted formulas, including
those that fail to parse. Membership makes no claim of proof or HOL admission.
Logic snapshots written before these fields were added require a fresh recording.

LogicFrames supplies the `judgments` view. Logic owns admitted/refused
ModuleJudgment occurrences, Formula Objects and ProofAttempt Objects; admitted
judgments have `DEPENDS_ON` edges and proof attempts own ordered Assumptions.
Refusal grounds, premises fingerprints, recorded proof outcomes and traces remain
properties. Graph-reference checks reject dependencies on unadmitted modules.
Reading a receipt does not verify admission, parse a formula or replay a proof:
those operations need the Language/Corpus/layer inputs and stay with Logic.
Formula source text and proof goals remain separate records; matching their text
does not invent a Formula-to-proof identity. IDs in both views are local to one
snapshot, not a cross-Corpus graph identity contract.

The `proof_evidence` view extends `judgments` with `USES_PREMISES` links to a
shared `PremiseBasis` when attempts record the same layer, guideline,
disjointness policy, premise fingerprint and count. The basis identifies the
recorded premises. `HAS_TRACE_LINE` exposes numbered lines of stored prover
output. `gave_up` uses the existing limit detection on the proof attempt.
The `dataset_lf_logic_gql` walkthrough displays premise counts as a Polars Series
and compares the proof evidence queries before and after folder verification.

LogicFrame delegates all three views through
`query_component(LogicFrameComponent::{Corpus,Language,Logic}, view, query, args)`.
The delegation lives in LogicFrame's existing `logic.rs`. Root Pipeline Frames
do not acquire a `frames.rs`; that module belongs to Components.
`component_frames` uses the same Component adapters that define persisted Objects.
Both methods take read-only snapshots; query results are BaseFrames with executable
Paths. Run `dataset_lf_logic_gql` for an actual `meta_frame!` → LogicFrame process,
module admission/refusal, model satisfaction, proof attempts, triad queries and
proof replay. In this example, layer/tagset predicates provide the first-order
reading; module ports do not automatically become FOL denotations. Existing
schemas, layout, stage fingerprints and folder lifecycle are unchanged.

`LogicFrame::stage_sources` composes the Corpus `layer_form`, Language
`judgment_values` and Logic `proof_evidence` graphs into a single realized Stage
view. The LogicFrame node owns links to the triad and the Dyad, whose BaseFrame
and MetaFrame nodes carry their instance fingerprints. `JUDGES_MODULE` matches
a judgment's module name to Language's module identity within the Stage.
`REFERENCES_LAYER` matches a premise basis to a Corpus layer by name and
guideline pin. These links expose recorded grounds for inspection and folder
verification checks them separately. `LogicFrame::saved_stage_sources` reads the
same view from one saved slot. The Logic walkthrough compares both views.

These are Kernel changes aimed at conceptual validity: empirical inputs and
results remain visible, judgments retain their grounds, and inspection is kept
connected to explicit evaluation/replay rather than substituted for it.

## Three kinds of schema

1. **A Component's Rust value** lives in its domain module: for example
   `model/`, `feature/`, `plan/component.rs`, `meta_frame/meta.rs`, and
   `base_frame/base.rs`. This is what the program works with.
2. **Its persisted Polars tables** are declared by `ConceptDriver::schemas()`
   and `optional_schemas()`. The [Directory](../Directory/README.md) asks each
   running Component for both through `Driver::schema()`. The same driver converts with `to_frames()`
   and reconstructs and checks meaning with `from_frames()`. The common
   `FrameSchema` and `ConceptDriver` protocol is in `core/frame.rs`.
   `FrameSchema` checks column names and dtypes; `from_frames()` checks the
   stronger conditions, such as a valid Feature status or Plan step.
3. **The `.frame` layout and stage lifecycle** use the declaration in
   `core/idea.rs` through `core/folder.rs`. See `FrameFolder::open`, `write_stage`, `read_concept`, `verify`,
   `resume`, and `replay`. The manifest is `.frame/frame.parquet` with
   `version`, `level`, and `concept` columns. Each Component table is written to
   `.frame/<level>/<component>/<stage>.<table>.parquet`.

`frame.parquet` is the only file directly inside `.frame/`; it is a layout
manifest written by `folder.rs`, not a serialization of `core/frame.rs`.
There is no single `bf.parquet`, `mf.parquet`, or `lf.parquet`. Each level is
persisted through its Component tables and its row in the per-stage
`history/<stage>.instance.parquet` record. The matching
`history/<stage>.concepts.parquet` records Component, Seed history and image fingerprints.

`core/schema.rs` defines selector-based `FeatureSchema` and `ModelSchema`;
it is **not** the authority for the persisted `.frame` table schemas.
The `FeatureSpecFrame`, `FeatureGrammarFrame`, and `ModelFeatureBindingFrame`
types live in `feature/scaffolding.rs`. The saved `mf/feature` Component is
driven by `impl ConceptDriver for FeatureFrames`.

## Component `frames.rs` convention

Use `plan/frames.rs` as the model. Open with the Component's role, a table
inventory with exact persisted names, and the important read-back checks.
Place the fixed table-name constants directly after the imports. Reuse them
in schema declarations, writes, and reads. For indexed tables such as Path's
Pattern objects, document the naming pattern beside the fixed inventory.

Keep the schema, encoding, and checked reconstruction together in the
Component's `ConceptDriver`, in that order. Put optional GQL views after
reconstruction, with helpers and tests later in the file. Keep experimental
row types that the driver does not use in a separate module. Describe named GQL views in the driver and use
the Component tests for storage round trips and meaningful refusal cases.
Core handles execution history across Frames. [Stage](../src/collections/dataset/core/stage.rs)
runs the Plan and collects the BaseFrame Path. [Image](../src/collections/dataset/core/image.rs)
records the Feature decisions. [History](../src/collections/dataset/core/history.rs)
keeps the sequence of stage records, the last Fit and the saved Seed evidence.
Reading a standalone Model requires only the five `mf/model` tables.

## Where the saved tables come from

| Level / Component | Schema owner | Tables or content |
|---|---|---|
| `bf/node` | `node/frames.rs` | `properties`: the NodeColumn property table with an open schema for varying Feature columns |
| `bf/link` | `link/frames.rs` | `computation`: serialized deferred Polars plan in a `bytes` column. Optional `properties`: the materialized LinkColumn property table. |
| `bf/path` | `path/frames.rs` | `plan`: serialized lowered Polars plan in a `bytes` column |
| `mf/model` | `model/frames.rs` | `model_spec`, `form_attributes`, `form_relations`, `form_sorts`, `model_features` |
| `mf/feature` | `feature/frames.rs` | `features` with modality, requirement, subject, status and ground; `dependencies`; `featstruct_nodes`, `featstruct_edges` |
| `mf/plan` | `plan/frames.rs` | `plan_spec`, `steps`, `columns`, `inferences`: the authored Dataset Plan, distinct from `bf/path` |
| `history/seed` | `core/history.rs` | `state`, `seed_input`, `seed_outside`, `seed_unknown`, `featstruct_nodes`, `featstruct_edges` for carried or changed results |
| `history/image` | `core/image.rs` | image, models, features, constraints, queries, provenance, and ontology links |
| `lf/corpus` | `corpus/frames.rs` | `corpus_spec`, sources, documents, annotations, text, layer forms and tagsets, plus `corpus_model`, `seed_nodes` and `seed_edges` for a seeded Corpus |
| `lf/language` | `language/frames.rs` | `modules`, `selection`, `ports`, `sorts`, `counts`, `lexicon`, and legacy `declarations` and `constraints` tables for retirement errors |
| `lf/logic` | `logic/frames.rs` | `logic_spec`, `theory`, admitted modules, edges, refusals, formulas, proofs, assumptions |

Query a saved stage with `FrameFolder::concept_frames` and the existing
`ConceptFrames::query` API. Feature’s `marks` view exposes `FeatStructNode`
occurrences and the `key`, `index`, and `value` links. Reentrance IDs are
scoped to one FeatStruct. The [Directory walkthrough](DIRECTORY.md#where-does-the-seed-live)
follows a stored Seed reference to its FeatStruct.

A numbered stage records execution evidence under `history/seed`. An
unchanged named Seed is read directly from its Feature. A stage can also
begin with a FeatStruct carried from the preceding fit, and its result can
unify several Features. The history stores these values when needed for
replay. Standalone Components have no such history.

`FeatStructFrames::schemas()` in `feature/frames.rs` defines the common
node and edge encoding. `ModelFrames::schemas()`,
`FeatureFrames::schemas()`, and `PlanFrames::schemas()` give the exact columns
and Polars dtypes. The first part of each file describes what the rows mean.

## How one stage becomes files

`MetaFrame::materialize()` produces a `MetaFrameMaterialization` with the
appearance, admission, Model, Feature, authored Plan, image, and history.
`FrameFolder::write_stage()` converts each Component through its driver and
writes its tables. It writes `history/<stage>.concepts.parquet` for Concept
fingerprints and `history/<stage>.instance.parquet` for the Begin:End records
last. A stage exists only when its instance record exists. `lf/` tables are
written when the stage is saved with `write_logic_frame()`.

The saved fixtures live in `gds/fixtures/collections/dataset/`. Start with
`cargo run -p gds --example dataset_dsl_frame_inspect` for the complete LogicFrame,
or pass a fixture directory after `--` to inspect that Dataset.

| Saved fixture | What to look for | How to regenerate |
| --- | --- | --- |
| `dataset_frame_folder` | Three BaseFrame and MetaFrame stages, with Feature admission and refusal across stages. | `cargo run -p gds --example dataset_dsl_frame_folder -- --reset` replaces its saved `.frame`. |
| `dataset_logic_frame_folder` | One full stage with Corpus witnesses, Language modules, and Logic proof attempts. | Run `cargo run -p gds --example dataset_lf_logic_gql` and replace the fixture's entire `.frame` with the verified one from the printed Dataset directory. |
| `dataset_model_gql` | The Model Form and the saved walk through its right operand. | Run `cargo run -p gds --example dataset_mf_model_gql -- --save <new-directory>` and replace the fixture's entire `.frame` with the generated one. |

For a BaseFrame stage, start at `bf/node/0000.properties.parquet` for the
materialized Node table, `bf/link/0000.computation.parquet` for the deferred
computation, and `bf/path/0000.plan.parquet` for the lowered plan when present.
The `0000` prefix is the stage number. Regenerate the whole folder from the
producer so the Component tables, stage fingerprints, and history agree.
The older `FRAME-PROTOCOL-DESIGN-NOTE.md` is a draft of the intended split;
use this map and the source above for current implementation behavior.

For a GQL-fed BaseFrame–MetaFrame round trip, run
`cargo run -p gds --example dataset_mf_gql_saved`.
The walkthrough saves a stage, drops the live values, reconstructs its
BaseFrame, replays its Path, queries its saved Feature Objects, and resumes
into a second MetaFrame. It uses a new temporary folder and removes it at exit.

Path replay and stage continuation are distinct operations. In this example,
the saved Path includes the original in-memory graph snapshot and its GQL
selection. `Resumed::then` instead starts from the saved Node appearance;
it does not compose the previous Path. The resumed materialization starts a
new local history, so its inspection index can be zero even when it is saved
in folder stage one. Neither operation merges BaseFrame and MetaFrame.
