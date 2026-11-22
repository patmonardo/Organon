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

## Three kinds of schema

1. **A Component's Rust value** lives in its domain module: for example
   `model/`, `feature/`, `plan/component.rs`, `meta_frame/frame.rs`, and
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
