# Current `.frame` schema map

The Component ownership boundary is specified in
[Frame Components as Object Containers](ADR-2026-11-17-FRAME-COMPONENT-OBJECT-CONTAINERS.md).

Status: implemented layout version 2. Layer: Kernel, with Logic consequences.
Target: conceptual validity. The empirical check is a saved stage that reads back;
reflexive consistency is the recorded admission and refusal; mediation is the
stage chain and its revision evidence.

## Pipeline Frames and Persisted Objects

**Pipeline Frame → three Components → each Component's Object Frames.**

BaseFrame, MetaFrame, and LogicFrame are root Pipeline Frames. Each manages its
three Components: the established Kernel **3 × 3 plane**. Concept determines
each Component's object system. [Reality and the Two Truth Pipeline](REALITY-ABSOLUTE-PIPELINE-DESIGN.md)
records the proposed Kernel and Agent cubes, their shared Being–Essence–Concept
articulation, and the distinct Kernel–Reality–Agent mediation. This map
covers persistence; it does not claim implementation of that Reality architecture.

BaseFrame's runtime positions are Node, Link, and Path. They hold the
DataFrame appearance, deferred Feature computation, and lowered execution plan.
Each Component defines and reconstructs its persisted objects through its own
`ConceptDriver`. Version 2 saves them under `bf/node`, `bf/link`, and `bf/path`.
The object table names are still `dataframe`, `lazyframe`, and `plan`.
Version 1 folders use their original directory names when opened.

Each Component owns a collection of named Polars tables, called **Persisted
Object Frames**. The tables represent Persisted Objects; their schemas and
reconstruction rules belong to the Component's `frames.rs`. `ConceptDriver`
preserves and validates that state. The number of tables is independent of the
Component triads, and objects and tables need not correspond one to one.

`LanguageFrames`, `ModelFrames`, and the other Component persistence adapters
construct and reconstruct object state. They have no independent pipeline stage
lifecycle. `FrameFolder` writes and reads their tables under the owning root
level and Component name. See the [terminology decision](ADR-2026-11-17-FRAME-COMPONENT-OBJECT-CONTAINERS.md#pipeline-frames-and-persisted-object-frames).

### First in-memory framework migration

`core/frame.rs::ConceptFrames` now retains named BaseFrames. Its DataFrame
accessors expose their Node appearances to the existing adapters and Parquet
IO. `with_base`/`base`/`bases` retain and inspect the computation and Path in
memory. Replacing an unrelated table preserves those paths. Content
fingerprints and the current saved table schemas still describe appearances;
this step does not persist a new execution history for every Object Frame.

`ConceptFrames::query::<D>(view, query, args)` is the shared GQL query entry.
The driver validates reconstruction and supplies its Component-owned
`graph_sources` interpretation. An arbitrary table does not automatically
become a graph. FeatureFrames implements the first view, `dependencies`:
Features are Nodes and their existing dependency edges are `DEPENDS_ON` Links.
Admission/refusal fields remain properties, and isolated Features remain Nodes.
Queries leave the Component's Object Frames unchanged. Inverse mutation of a
view through Component validation is a subsequent step, not implied here.

FeatureFrames also owns `from_materialization`; the folder now delegates that
stage-to-Object-container conversion instead of constructing FeatureEntry
admission/status/mark records itself. Folder placement, layout versions and
stage IO have not changed. Run `dataset_component_frames` to materialize real
Features, query their dependency view and reconstruct them without opening a
folder. Continue the migration one Component/view at a time, then replace the
shared storage/lifecycle surface without changing those Component models.

ModelFrames now supplies the `form` view through the same query API. Its Model,
attributes, permitted meanings, declared relations and taxonomy sorts are Nodes.
`HAS_ATTRIBUTE`, `ALLOWS`, `HAS_RELATION`, `HAS_SORT` and `SUBTYPE_OF` connect
them. Agreement Objects retain their scope and left/right path properties;
reading a declaration does not establish satisfaction by observations. Graph IDs
are local to a single Model view; the Model node's `name` retains its ModelId.
The projection builds in-memory query tables from validated Object Frames. It
does not change the persisted schemas, or expose seed/evidence as graph data.
ModelFrames owns `from_materialization`, replacing the Model snapshot assembly
previously in `folder.rs`. Run `dataset_model_gql` for the walkthrough. These
Component views are read-only; WriteSet mutations still have no inverse mapping
through the Model's validation into its Object Frames.

Path implements the `definition` view: Path owns its ExecutionPlan and optional
GraphSources, and `HAS_PATTERN`/`HAS_ELEMENT` connect its Pattern and element
occurrences. `NEXT` preserves element order; positions preserve Pattern order.
NodeLabel, LinkType and PropertyConstraint nodes expose declared names. Element
properties describe direction, hop bounds, graph scope and matching flags.
Repeated identifiers and anonymous elements retain separate occurrence IDs.
The view does not scan the bound data graph, execute the lowered plan, or expand
opaque expressions/optimizer trees. Existing Object Frames still own those
executable definitions; cursors/bindings restart on reconstruction. Run
`dataset_path_gql` to inspect a definition, match actual records and reconstruct
the Path. Persistence schemas and folder layout have not changed.

PlanFrames implements the authored Plan's `definition` view: `HAS_STEP` owns
ordered PlanStep objects, and `NEXT` connects successive occurrences. `PROJECTS`,
`READS`, `WRITES` and `INFERS_SORT` connect steps to column/sort references. These
references are not reconstructed Feature Components. Raw steps expose only the
operation names retained by existing Object Frames. View-local occurrence IDs
preserve repeated references; queries neither run nor mutate the Plan.
`dataset_plan_gql` inspects these Objects before materialization, then shows the
resulting BaseFrame Path's lowered operators, optimized explanation and replay.
Plan continues to own admission/inference and lowering; Path retains the lowered
executable computation. No new optimizer, persistence schema or folder layout is
introduced. Layer: Kernel. Target: conceptual validity, checked against actual
execution, unchanged Object Frames and existing restoration rules.

## Three kinds of schema

1. **A Component's Rust value** lives in its domain module: for example
   `model/`, `feature/`, `plan/component.rs`, `meta_frame/meta.rs`, and
   `base_frame/base.rs`. This is what the program works with.
2. **Its persisted Polars tables** are declared by `ConceptDriver::schemas()`
   in that Component's `frames.rs`. The same driver converts with `to_frames()`
   and reconstructs and checks meaning with `from_frames()`. The common
   `FrameSchema` and `ConceptDriver` protocol is in `core/frame.rs`.
   `FrameSchema` checks column names and dtypes; `from_frames()` checks the
   stronger conditions, such as a valid Feature status or Plan step.
3. **The `.frame` layout and stage lifecycle** live in `core/folder.rs`:
   `LAYOUT`, `FrameFolder::open`, `write_stage`, `read_concept`, `verify`,
   `resume`, and `replay`. The manifest is `.frame/frame.parquet` with
   `version`, `level`, and `concept` columns. Each Concept table is written to
   `.frame/<level>/<concept>/<stage>.<table>.parquet`.

`frame.parquet` is the only file directly inside `.frame/`; it is a layout
manifest written by `folder.rs`, not a serialization of `core/frame.rs`.
There is no single `bf.parquet`, `mf.parquet`, or `lf.parquet`. Each level is
persisted through its Concept tables and its row in the per-stage
`history/<stage>.instance.parquet` record. The matching
`history/<stage>.concepts.parquet` records Concept fingerprints.

`core/schema.rs` defines selector-based `FeatureSchema` and `ModelSchema`;
it is **not** the authority for the persisted `.frame` table schemas.
The `FeatureSpecFrame`, `FeatureGrammarFrame`, and `ModelFeatureBindingFrame`
types near the top of `feature/frames.rs` are separate scaffolds; the saved
`mf/feature` Concept is driven by `impl ConceptDriver for FeatureFrames`.

## Where the saved tables come from

| Level / Concept | Schema owner | Tables or content |
|---|---|---|
| `bf/node` | `node/frames.rs` | `dataframe`: the appearance; open schema because Feature columns vary |
| `bf/link` | `link/frames.rs` | `lazyframe`: serialized deferred Polars plan in a `bytes` column |
| `bf/path` | `path/frames.rs` | `plan`: serialized lowered Polars plan in a `bytes` column |
| `mf/model` | `model/frames.rs` | `model`; `seed_input`, `seed_outside`, `seed_unknown`; `form_attributes`, `form_relations`, `form_sorts`; `structure_nodes`, `structure_edges` for seed and essence |
| `mf/feature` | `feature/frames.rs` | `features` with modality, requirement, subject, status and ground; `dependencies`; `mark_nodes`, `mark_edges` |
| `mf/plan` | `plan/frames.rs` | `plan`, `steps`, `columns`, `inferences`: the authored Dataset Plan, distinct from `bf/path` |
| `history/image` | `model/frames.rs` | image, models, features, constraints, queries, provenance, and ontology links |
| `lf/corpus` | `corpus/frames.rs` | sources, documents, annotations, text, layer forms and tagsets |
| `lf/language` | `language/frames.rs` | `modules`, `selection`, `ports`, `sorts`, `counts`, `lexicon`, and legacy Signature tables read only for retirement errors |
| `lf/logic` | `logic/frames.rs` | logic, admitted modules, edges, refusals, formulas, proofs, assumptions |

The common node and edge schema for `FeatStruct` values is
`FeatStructFrames::schemas()` in `feature/frames.rs`; Model uses it for seed and
essence, Feature uses it for marks. `ModelFrames::schemas()`,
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

For a concrete stage, inspect
`gds/fixtures/collections/dataset/dataset_frame_folder/.frame/` or run
`cargo run -p gds --example dataset_frame_inspect -- gds/fixtures/collections/dataset/dataset_frame_folder`
from the repo root.
The older `FRAME-PROTOCOL-DESIGN-NOTE.md` is a draft of the intended split;
use this map and the source above for current implementation behavior.
