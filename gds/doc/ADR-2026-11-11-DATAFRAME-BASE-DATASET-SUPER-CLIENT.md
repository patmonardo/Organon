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
  is reached through `into_inner()` or its full path.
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

- The Triple `<DataFrame, Compute, Plan>` as one type, constructed only by
  MetaFrame and read only by LogicFrame.
- `MetaFrame` requires string anchors only. The Oculus doctrine asks for a
  Principle, Grounds, evidence and return.
