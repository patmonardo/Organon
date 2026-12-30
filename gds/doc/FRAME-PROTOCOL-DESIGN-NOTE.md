# Design note: the Frame protocol (`core/frame.rs`)

Status: historical draft, 2026-11-13. Parts have since been implemented; the
proposed moves below are not a statement of current code. Layer: Kernel.
Target: rationale coherence. The lifecycle of Falsity
(`ADR-2026-11-13-LIFECYCLE-OF-FALSITY.md`) is parked and is not assumed here.

For the current implemented schema and folder layout, see `FRAME-SCHEMA-MAP.md`.

## 1. Decisions taken (author)

- **Roots (author, 2026-11-13).** The LogicFrame is the root of the **Subject Frames** (`bf`, `mf`, `lf`); the Form Server is the root of
  the **Object Frames** (GraphFrame, TaskFrame). This protocol covers the Subject Frames only. The new MetaFrame and LogicFrame are not yet locked.

- `core/frame.rs` defines the top-level lifecycle protocol and takes over most of what `core/folder.rs` does.
  `folder.rs` is "a weak abstraction" and becomes a util beneath it.
- `bf`, `mf` and `lf` are each a **Begin:End Frame** with a triad of Concept sub-frames. Their roots
  (`base_frame/base.rs`, `meta_frame/meta.rs`, `logic_frame/logic.rs`) each manifest the root protocol; only they link
  to `core/frame.rs`. The LogicFrame is the root that drives the Dyad `(BaseFrame, MetaFrame)`.
- Each Concept triad has a `frames.rs` that is a **driver** connecting its Concept to the frame bus.
- Nothing under `.frame/` is JSON or TXT: only DataFrames.
- The root layer is rigid and precise; the Concept layer is more general.
- **Two buses, kept different** ("like vijnana vs jnana"). The **Concept Bus** (`dataset/core/bus.rs`, existing)
  carries Concepts, which are Datasets and are *revisable*. The **Idea Bus** is new: the RealityBus packaged for
  instances, which are *unitary*.

## 2. What `folder.rs` does today (2,239 lines, including tests)

It mixes four things:

1. **File layout:** `.frame/{bf,mf,lf,history}`, numbered files, `frame.json` (JSON, to go).
2. **The stage lifecycle:** `write_stage` (the record is written last, so a stage exists when its record does; the
   chain check `Chain`), `verify` (`Tampered`, `Missing`, the lf chain, proof replay), `resume`, `then`.
3. **Per-Component serialization:** `write_corpus`/`read_corpus`, `read_model`, `read_modules`, `read_lf`,
   `LogicRecord`, `ProofRecord`, ... (mostly JSON, to go).
4. **Restoring a MetaFrame from disk:** `Restored`, `restored`, `replay`, `build`, `restore`.

Only (1) belongs in a folder util, and only its Parquet reading and writing. (2) is the Idea-root protocol. (3) belongs to
each Concept's `frames.rs`. (4) is the MetaFrame's own (`meta_frame/meta.rs`).

## 3. The protocol (sketch, signatures not final)

```rust
// core/frame.rs

/// Which Frame of the vertical triad.
pub enum Level { Base, Meta, Logic }          // bf, mf, lf

/// One Begin:End Frame: a unitary instance of a stage.
pub trait Frame {
    fn level(&self) -> Level;
    /// The fingerprint the stage began from.
    fn beginning(&self) -> &str;
    /// The fingerprint it concluded as. Defined over the Concept frames below.
    fn end(&self) -> Result<String, FrameError>;
    /// The triad: this Frame's Concept frames, as named DataFrames.
    fn concepts(&self) -> Result<Vec<(ConceptName, ConceptFrames)>, FrameError>;
}

/// What a Concept contributes: named DataFrames, in the Concept's own schema.
pub struct ConceptFrames { /* name -> GDSDataFrame */ }
```

The Idea-root verbs, implemented once in `core/frame.rs` and used by all three roots:

- `write(frame)`: write the Concept frames, then the instance record last.
- `read(level, stage)`: read an instance back; every Concept frame is checked by the Concept driver.
- `verify()`: every Concept frame still gives its fingerprint, `End` is recomputed, and each Beginning equals the
  previous End.
- `resume()` and `then`: the End of the last instance is the Beginning of the next.

The **Idea Bus** message is the instance itself: its Beginning and End fingerprints, the level, the stage number and the
Concept frames. It carries no correlation id, no revision and no plugin request. Its identity is the fingerprint chain.
Once written, an instance is not revised, only chained forward.

The **Concept driver** (`<concept>/frames.rs`) is the Concept's side:

```rust
pub trait ConceptDriver: Sized {
    fn name() -> ConceptName;
    fn to_frames(&self) -> Result<ConceptFrames, FrameError>;
    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError>;   // refuses a malformed frame, with a ground
    fn fingerprint(&self) -> Result<String, FrameError>;                  // over its frames
}
```

A Concept may change shape across revisions (judged by `Compatibility`, as `Taxonomy`, `LayerForm` and `MeaningSchema`
are today). The root only checks that the Concept frame is still a member of the triad and that the chain holds.

## 4. Where today's pieces go

| Today | Becomes |
|---|---|
| `FrameFolder::write_stage`, `verify`, `resume`, `Chain`, `Tampered`, `Missing` | `core/frame.rs` (protocol) |
| `FrameFolder::open`, `file`, Parquet read/write, numbering | `core/folder.rs` (util) |
| `write_corpus`/`read_corpus`, `read_layer_forms` | `corpus/frames.rs` |
| `read_model`, features, plan, admission, dependencies | `model/`, `feature/`, `plan/frames.rs` |
| `FrameFolder::read_image` | `core/folder.rs` reads `history/image` through `ImageFrames` in `core/image.rs` |
| `read_modules`, taxonomies | `language/frames.rs` |
| `LogicRecord`, `ProofRecord`, formulas | `logic/frames.rs` |
| `Restored`, `restore`, `replay`, `build_*` | `meta_frame/meta.rs` |
| `write_logic_frame`, `resume_logic`, `ResumedLogic` | `logic_frame/logic.rs` (the root of the Dyad) |
| `BaseFrame` members | `base_frame/base.rs` |
| `.frame/frame.json`, `history/*.json`, `mf/*.json`, `lf/*.json`, `*.txt`, `*.dsl` | DataFrames |

## 5. Order of work

1. Move the bodies of `meta_frame/mod.rs` and `logic_frame/mod.rs` into `frame.rs` (no behaviour change; tests confirm).
2. Write `core/frame.rs` with the protocol above and a first implementor, `BaseFrame`, since it is the simplest.
3. Move each Concept's serialization to its `frames.rs` as DataFrames, one Concept at a time, with the old JSON deleted
   as each moves (no back-compatibility).
4. Reduce `folder.rs` to the util.

## 6. Open questions

1. **Polars plans as rows.** `bf/lazyframe` and `bf/plan` are Polars plan bytes. They must become rows (one per plan
   node: kind, expression text, inputs) or stay as one binary column. Rows are Polars-native but lose exact round-trip
   unless the plan can be rebuilt from them; a binary column keeps it exact.
2. **Taxonomy and Dag** already convert to and from frames; do they keep those functions as the Concept frames, with the
   drivers delegating?
3. **The two `Plan`s.** `bf` has `GDSPlan` and `mf` has `Plan`: two Concept frames, as I have assumed.
4. **Stage records.** Today a JSON record per stage; as DataFrames, one row per instance in a single `instances` table
   per level, or one table per stage?
5. **Does the LogicFrame persist `bf` and `mf` itself,** by asking each for its Concept frames, or does each root persist
   its own and the LogicFrame only orders the writes? I assume the first.

## Appendix A: the Corpus Concept frames, in detail (first driver)

**Built, 2026-11-13.** `core/frame.rs` has the protocol types (`FrameError`, `FrameSchema`, `ConceptFrames`, `ConceptDriver`); `corpus/frames.rs`
has `CorpusFrames`; `FrameFolder::write_concept` and `read_concept` are the generic util, and `write_corpus`, `read_corpus` and `read_layer_forms` use them.
The design below is what was built, with these differences: schemas are *open* for `sources`, `documents`, `annotations` and `text` (at least the
required columns, with their dtypes) and *closed* for `layer_forms` and `layer_tagsets`; `documents` requires only `source`, as `DocumentFrame` does;
layers are stored in name order.

Where it is now: `FrameFolder::write_corpus` writes four Parquet tables and one JSON file; `read_corpus` and
`read_layer_forms` read them. Only the JSON file is outside the rule.

### A.1 Frames in `lf/corpus` (after the move)

| Frame | Columns (dtype) | Key | Status |
|---|---|---|---|
| `sources` | `uri` (str), `hash` (str), `media_type` (str), `len` (u64) | `hash` | exists |
| `documents` | `source` (str, the Source's content hash), `fileid` (str) | `fileid` | exists |
| `annotations` | `document` (str), `span_start` (u64), `span_end` (u64), `span_unit` (str), `value` (str), `layer` (str), `annotator` (str), `guideline_version` (str), `derivation` (str) | none (a span may carry several annotations) | exists |
| `text` | `fileid` (str), `text` (str), plus any Feature columns | `fileid` | exists (the working Dataset) |
| `layer_forms` | `layer` (str), `licensed` (str), `reading` (str: `whole` or `after`), `separator` (str, null when `whole`), `guideline_version` (str) | `layer` | **new**, replaces `layers.json` |
| `layer_tagsets` | `layer` (str), `node` (str), `above` (str) | (`layer`, `node`, `above`) | **new**, the tagset of each layer as `Taxonomy::to_frame` writes it, with `layer` added |

`layer_tagsets` rows are the Dag edge table `(node, above)` that `Taxonomy::to_frame` already produces, with a `layer`
column in front, so every layer's tagset is one group of rows. `bot` is implicit and not stored, as the Taxonomy already
treats it.

### A.2 The driver (`corpus/frames.rs`)

```rust
pub struct CorpusFrames { pub corpus: Corpus, pub layers: Vec<LayerForm> }   // what lf/corpus holds

impl ConceptDriver for CorpusFrames {
    fn to_frames(&self) -> Result<ConceptFrames, FrameError>;      // the six frames above
    fn from_frames(frames: &ConceptFrames) -> Result<Self, FrameError>;
    fn fingerprint(&self) -> Result<String, FrameError>;
}
```

- `to_frames`: the four existing tables from `Corpus`; `layer_forms` one row per `LayerForm`; `layer_tagsets` by
  concatenating each `layer.taxonomy().to_frame()` with a `layer` literal column.
- `from_frames`: rebuild the four tables as `Corpus::from_frames` does today. For each `layer_forms` row, collect its
  `layer_tagsets` rows into a `Taxonomy` (`Taxonomy::from_frame`), build the `LayerForm`, then **recompute the
  guideline version from the tagset and compare with the stored one**. A mismatch is refused with a ground
  (`GuidelineMismatch`), exactly as `LayerForm::from_record` does now. A tagset edited in the stored frame without
  its pin is therefore still caught.
- `fingerprint`: SHA-256 over the six frames' own fingerprints (`GDSDataFrame::fingerprint`), in the fixed order above.
  This is the Concept-frame fingerprint the `lf` End is composed from. It is not `CorpusSelection::fingerprint`, which
  pins the Documents' witnesses and the layers' guidelines as a *base*; both exist and mean different things.

### A.3 What changes in tests and callers

- `a_stored_layer_form_that_no_longer_gives_its_guideline_is_refused` edits the JSON text; it becomes an edit of a
  `layer_tagsets` row (a changed `above`), with the same expected refusal.
- `read_layer_forms` and `write_corpus` leave `folder.rs`; `FrameFolder::write_logic_frame` calls the driver.
- `examples/dataset_lf_corpus_curation.rs` and `dataset_logic_frame.rs` need no source change.

### A.4 One question this raises

`LayerForm`s belong to the `LogicFrame` (a `Vec<LayerForm>` beside the `Corpus`), but they are the Forms of the Corpus's
annotation layers and travel with it. I have put them in the Corpus Concept frame (`CorpusFrames`), as `write_corpus`
does today. The alternative is to give them their own Concept in the `Language` triad (they are tagset Taxonomies). I
would keep them with the Corpus: a layer cannot be read without its Form.

## Appendix B: the driver toolkit and conventions (QA pass, 2026-11-13)

A QA pass over every Concept's `frames.rs` found the drivers inconsistent: some (FeatStruct, Corpus, Model Form) decomposed their object into tidy tables with a
checked inverse; others (Language, Image, Logic) built parallel arrays by hand, each with its own copies of the column helpers and its own idea of when to validate.
All drivers now share one toolkit and one set of rules.

**Toolkit** (`core/table.rs`, `core/frame.rs`):

- `Table::new(concept)` builds a frame column by column (`text`, `opt_text`, `u64`, `opt_u64`, `opt_i64`, `bool`, `opt_bool`, `positions`, `bytes`); `build()` refuses
  columns of uneven length.
- `Rows::of(concept, name, frame)` reads one back (`len`, `text`, `u64`, ..., `text_pairs`, `one`, `in_order`, `distinct`); a null in a required column is a
  `Schema` fault naming the column and row.
- `ConceptDriver::frames()` is `to_frames`, then `check`, then `from_frames` on the result. `fingerprint()` is the fingerprint of *those* frames, and
  `FrameFolder` writes only what `frames()` returned, so a Concept never leaves on disk what it could not read.
- `FrameError::{refused, schema, ground}` for the three constructions; `ConceptFrames::replacing` and `ConceptFrames::rows`.
- Tests: `testing::round_trip` and `testing::refusal` (`#[cfg(test)]`), so each driver's tests say what is stored and what is refused, not how to plumb it.

**Conventions:**

1. The main table is named for the Concept (`model`, `plan`, `logic`, ...); children are prefixed only where the name is ambiguous (`form_attributes`).
2. An ordered Concept has a `position` column and is read `in_order`; a set-like Concept (Corpus layers) is written sorted by name, and the rule is documented.
3. `Schema` means the *shape* is wrong (missing frame, dtype, null in a required column). `Refused` means the content is wrong (a pin that no longer matches, an orphan
   row, a reference that does not resolve). Both carry a ground.
4. Beginning and End are not in a Concept's frames; they are in the Instance.
5. Anything derived (explain text, renderings) is not stored.
6. Reading re-derives what was derived at writing (fingerprints of layers and modules), so an edited frame is refused on read, and `verify` finds one that still reads.

Still left from this pass: the unused row scaffolds in `language/frames.rs` and `feature/frames.rs` (the old `TokenFrame` family) are legacy and not yet deleted, and the
stage lifecycle verbs still live in `FrameFolder` and not in `core/frame.rs`.
