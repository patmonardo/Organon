# ADR: DataFrame as Base, Dataset as Super Client

- Date: 2026-11-11
- Status: Accepted
- Scope: `collections::dataframe`, `collections::dataset`, the Plan/MetaFrame lowering path

## Context

Polars treats its Python client as the premier API. Organon brings the Rust DSL
into `collections::dataframe` (`GDSDataFrame`, `GDSLazyFrame`, `GDSExpr`) so the
Rust-specific noise is absorbed once and the Python-shaped surface is available
in Rust.

Three things had drifted:

1. The bare name `DataFrame` was unowned. Polars defines one, and the interchange
   protocol defined a trait of the same name that `dataframe::*` re-exported, so
   `collections::DataFrame` resolved to a protocol trait.
2. `Plan::eval_dataset` ran each step eagerly, so Polars never saw the whole
   query and its optimizer never ran. `apply_to_lazyframe` held the real
   lowering, and the step loop was copied three times.
3. Control-plane steps (`split`, `batch`, `dataop`) were dropped without
   notice by materialization.

## Decision

- **The DataFrame stays what it is.** `GDSDataFrame` is the Base. It is not made
  philosophical. Bare `DataFrame` inside Organon is `GDSDataFrame`; Polars' type
  is reached through `into_inner()`, and only inside the dataframe layer.
- **The DataFrame is the triple `<GDSDataFrame, GDSLazyFrame, GDSPlan>`**: the Polars
  Essence. Eager data, deferred compute, and the logical plan compute is made
  of. `GDSLazyFrame::plan()` returns that plan as a `GDSPlan` over Polars'
  `DslPlan`, which can be listed, compared and persisted without running the
  query. `GDSPlan::to_bytes` serializes the plan; `GDSLazyFrame::serialize`
  does not, it collects the query and serializes the result.
- **The lowered plan has two Polars moments: authored and resolved/optimized.** `GDSPlan`
  is the `DslPlan` as authored, with no schema on its nodes. `GDSPlan::resolved()`
  and `optimized()` return a `GDSIrPlan` over Polars' IR, an arena in which every
  node carries its resolved schema (`GDSIrNode::schema`). Polars' schema is weak
  at the `LazyFrame` surface and strong in the IR; the MetaFrame Model Builder
  reads the IR rather than inventing a schema checker. A plan that reads a
  missing column fails at `resolved()`, before anything runs.
- **Features are additive.** A Feature only adds a column (`Feature::additive`);
  a `select` drops columns and a `filter` drops rows, so neither can be a
  Feature. Features then compose, and later ones may read earlier ones. Box 2
  admits each Feature before lowering it: it must be additive and its lowered
  plan must resolve against the frame (`lower_additive`). A refused Feature is
  `SkippedUnrealizable` with its ground on the receipt, the frame is left as it
  was, and Box 3 records the ground as a `realizability` constraint row. Before
  this, Box 3 reported `applied-*` for Features whose chained plan could not run.
- **`Plan` means ours, and only ours.** The `Plan` of `<Model, Feature, Plan>` is
  the only Plan anyone has to think about. Polars' plan is the *lowered plan*,
  and its types carry the `GDS` prefix (`GDSPlan`, `GDSIrPlan`) so the bare word
  never names it. Our Plan lowers to a `GDSLazyFrame`, and `GDSPlan` is what that
  lowering produced. We do not rename ours to `MetaPlan`. The GDS prefix exists
  to isolate Polars proper (see the next decision).
- **The Dataset is a client of the Polars DSL, not a wrapper of it.** Organon is
  joined at the hip with Polars and does not reimplement its DSL, so the boundary
  is proportionate. The dataframe layer exports one choke point,
  `collections::dataframe::pl`, for the Polars items nothing above it should
  spell by path (`pl::Series`, `pl::DataType`, `pl::PolarsError`, ...), like
  `import polars as pl`. The `dataset` layer and every example reach Polars only
  through `pl` or the GDS types, and `dataset::polars_boundary` is a test that
  fails if a `polars::` path reappears there. Frames and compute are GDS types in
  public signatures: a Plan lowers onto a `GDSLazyFrame` (`Plan::lower`,
  `Feature::apply_to_lazyframe`, Box 2 and Box 3), which is the Compute of the
  triple. `GDSExpr` stays a type alias of Polars' `Expr` on purpose: `Expr` is the
  shared DSL, and a newtype would mean rebuilding its whole surface. Macros in
  `dsl/macros.rs` now expand to `$crate::...::pl::Expr`, so callers no longer
  need Polars on their own path.
- **MetaFrame is the triple `<Model, Feature, Plan>`**, the Ideal DataFrame: an
  opinionated rationalization of the Polars Essence; it mediates the DataFrame.
  `LogicFrame` is `<Corpus, LM, Logic>`, the empirical moment.
  `MetaFrame { essence: ModelEssence, plan: Plan }` is deferred. `build` runs Box 1
  and admits and records: a Feature whose mark contradicts the essence is kept as
  `Impossible`, not refused. `materialize` admits each Feature (Box 2), lowers
  the Plan on top of the admitted Features as one Polars plan, resolves it before
  anything runs, collects once, and returns the expanded MetaFrame: appearance,
  `Admission`, the Box 3 image, the lowered plan (`optimized()` for the IR), and
  `mediation()`, the relations among the triple. The Principle is those
  relations and the admission law, not a fourth field.
- **A Plan is closed over MetaFrames.** `MetaFrameMaterialization::then` makes the
  appearance the source of the next MetaFrame (`Plan(MetaFrame) -> MetaFrame'`),
  and each stage's record (model, admission, image, shape) is carried forward in
  `history()`; `history_refusals_frame()` is the nonappearance of every stage as
  one DataFrame. Stage boundaries are eager by design: an admitted appearance is
  a persistent Frame, so Polars does not optimize across stages. A Feature adds a
  column and never overwrites one, so a later stage that reuses a column name is
  refused with its ground.
- **A Corpus is a keyed set of DataFrames, and a build request is a MetaFrame
  stage over its working Dataset.** A Document is identified by its place, its
  `fileid` (an NLTK fileid; for `Corpus::from_folder`, the path relative to the
  root), and a Source by its content hash, the witness. Two files with the same
  text are two Documents over one Source. The working text Dataset carries the
  `fileid` beside `text`, so a stage's appearance can be read back by key:
  `Corpus::revise(&appearance)` returns a new Corpus whose documents, sources,
  annotations and working Dataset all followed the same narrowing. A revision
  cannot widen the horizon or alter a witness: an unknown document, a repeated
  one, or changed text is refused. Annotations now anchor on the `fileid`.
- **Nonappearance is kept with its reason.** `Admission` records each refused
  Feature as a `Refusal` (`ContradictsEssence`, `Unrealizable`, `Deferred`) with
  its ground, and `refusals_frame()` returns them as a DataFrame Polars can
  query. This is the abhāva queue of `Doctrine/OCULUS/oculus-metaframe-handoff.md`,
  under an engineering name per that document's vocabulary boundary. A Plan that
  reads a refused Feature's column fails at `materialize` naming the refusal.
- **The interchange trait is `InterchangeDataFrame`**, renamed at its definition.
- **Dataset is a super client of the frame**, not a second dataframe. It reaches
  the Base through `table()`, opens compute through `lazy()`, and its eager
  forwarding methods are conveniences that preserve artifacts.
- **A Plan lowers to Polars.** `Plan::lower` is the single lowering and
  `eval_dataset` lowers once and collects once. MetaPlan is the ideal view of
  Polars; it does not run beside it.
- **Materialization is strict.** A control-plane step reaching `lower` or
  `eval_dataset` is `PlanError::ControlPlaneStep`. `Plan::tabular()` is the
  explicit way to evaluate the tabular body of a mixed Plan. Report and
  streaming paths read control-plane steps as authoring hints and skip them.

## Consequences

- The optimizer sees the whole Plan. `lowering_lets_polars_optimize_the_whole_plan`
  pins this: an unused `with_columns` is eliminated and the filter is pushed to
  the scan.
- Adding a `Step` variant forces one decision, in `lower_tabular_steps`.
- A plan that mixes hints with tabular steps must say `.tabular()` to
  materialize, which is the deliberate cost of no silent no-ops.
- Framing state on `GDSDataFrame` is a shape-validated cell view. It is not
  carried across transforms, since a transform changes the shape.

## Open

- A Necessary mark whose key is not a column is still silently not enforced
  (`enforce_necessary_mark`); it should be recorded like any other ground.
- Feature domain and range are not yet declared anywhere. The MetaFrame Model
  Builder is where they are declared and checked against `GDSIrNode::schema`.
- Promote the check in `lowered_polars_plan_carries_exactly_the_authored_expressions`
  (every authored expression appears in the lowered Polars plan, and nothing
  else) into a method MetaFrame can call.
- Stages are chained eagerly. A lazy chain (carrying the lowered plan forward
  instead of the collected appearance) would let Polars optimize across stages;
  it needs a `PlanSource` that holds a plan, and it gives up the persisted Frame
  between stages. The Plan also has no Join, Union or Difference of two
  MetaFrames yet, so a MetaFrame has one lineage, not a graph.
- `Refusal` has no reason for "eliminated by optimization" or "outside the
  Corpus horizon"; those wait for the Corpus side (LogicFrame).
- A Feature still carries a `PlanSource` it never uses inside a MetaFrame; a
  Feature is closer to a bare named expression.
- `MetaFrame` is not yet connected to `ConceptEnvelope` / Oculus, and
  `LogicFrame` only holds a materialization, it does not yet read the admission.
- `annotate_*` still mutates a Corpus in place. The intended shape is that an
  admitted Feature's output is stamped as annotation rows whose
  `(layer, annotator, guideline_version, derivation)` are the Feature, the Model,
  the revision, and the ground; a Corpus would then only ever be revised.
- A dataset is a folder of text files today. How DataFrames (a Corpus's own
  frames, a MetaFrame's appearances) are laid down in that folder is undecided.
- `LogicFrame` holds a Corpus and a materialization but does not yet run a build
  request through them.
- Above the dataframe layer, Polars types still appear where there is no GDS
  wrapper: `PolarsError` / `PolarsResult` in 20 public signatures (corpus,
  language and manifest frames, `frame/series.rs`), `Series` in 3, and
  `pl::DataFrame` as the batch type of `StreamingDataset`. They are reached
  through `pl`, so the path rule holds; moving them to `GDSFrameError` and
  `GDSSeries` is possible but low value, since Organon is joined at the hip with
  Polars and does not wrap its DSL.
- Outside `collections/dataset` (`io`, `catalog`, `extensions`, `backends`) Polars
  is still imported by path. The `dataset` layer and the examples are the ones
  held to the rule.
- A Feature is still built around a `Plan` (`Feature { plan, id }`), a second use
  of the word. A Feature should be a named additive expression; 68 `Feature::new(`
  calls across 16 files and 11 `feature.plan()` uses would move.
