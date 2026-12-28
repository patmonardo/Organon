# Exemplar 045 — Can the witness change?

[Exemplar 044](044-predicates.md) gave each event two reports. Now we
ask about an entire run. Start with the two events in the **split** run.

| Event | Detector A | Detector B |
|---|---|---|
| 1 | Yes | No |
| 2 | No | Yes |

Every event has a witness. Neither detector witnessed every event.
The first answer permits us to pick A for event 1 and B for event 2.
The second question asks us to name a detector once and keep it fixed.

```sh
bash gds/Doctrine/workbench.sh run scope eligible
bash gds/Doctrine/workbench.sh run scope all
```

Follow the [RustScript](../../../examples.old/dataframe_scope.rs) and the
[recorded readings](../../../fixtures.old/collections/dataframe/dataframe_scope.json).
The readings are synthetic. We know the answers for the split run
before we ask Polars.

## Design · Where does the choice occur?

Let **R(e, d)** mean that detector *d* reported event *e*. The domain
of *e* is the selected events in one run. The domain of *d* is the
fixed pair A and B. A missing report has value unknown.

| Claim | Formula | Polars evaluation order |
|---|---|---|
| Every event has a witness | ∀e ∃d R(e, d) | OR across detectors, then AND down events |
| One detector witnesses every event | ∃d ∀e R(e, d) | AND down events per detector, then OR across detectors |

Read a formula from the inside out to build its expression.

```mermaid
flowchart LR
  F["Frame · event rows × detector columns"]
  subgraph L["LazyFrame · two scopes"]
    H["any_horizontal<br/>one report per event"] --> V["all per run"]
    A["all per run<br/>one answer per detector"] --> B["any_horizontal"]
  end
  F --> H
  F --> A
  V --> P["Plan · prepare and replay"]
  B --> P
  P --> R["Frame · one row per run"]
```

### First reduce across the row

```rust
let covered = any_horizontal([col("a"), col("b")])?;
let every_event = covered.filter(col("eligible")).all(false);
```

Inside a grouped aggregation, `all(false)` reduces the selected reports
for this run. Its argument is `ignore_nulls`. Passing false keeps
unknowns in the question. A known miss still settles the result.

### First reduce down each column

```rust
let per_detector = input.lazy().group_by(vec![col("run")], true).agg(vec![
    col("a").filter(col("eligible")).all(false).alias("a_always"),
    col("b").filter(col("eligible")).all(false).alias("b_always"),
]);
let result = per_detector.with_columns_exprs(vec![
    any_horizontal([col("a_always"), col("b_always")])?.alias("same_detector"),
]);
```

The second projection reads the two aggregated fields. Keeping them
visible lets us ask **which** detector established the result. In
`steady` we can name A. In `split` the first event refutes B and
the second refutes A.

## Frame · Keep the size of the domain beside the answer

| Run | Recorded | Eligible | Every event has a witness | Same detector throughout | Some event has a witness |
|---|---:|---:|---|---|---|
| split | 2 | 2 | True | False | True |
| steady | 3 | 2 | True | True | True |
| gap | 2 | 2 | Unknown | Unknown | True |
| miss | 1 | 1 | False | False | False |
| idle | 1 | 0 | True | True | False |

Three experiments explain the boundaries of these claims.

1. **Inspect the gap.** The reports across detectors for events 6 and 7
   reduce to `[true, null]`. The ordinary List `all()` ignores the null
   and returns true. The new `all_kleene()` returns unknown. The study
   checks that reducing the stored List gives the same answer as the
   grouped `all(false)`. List and Array offer `any_kleene()` for the
   existential question as well.
2. **Move the filter.** Filtering inside the aggregation keeps the idle
   run. Its eligible list is empty. Every detector covers all zero
   events, so either detector satisfies the universal condition. There
   is no witnessed event. Filtering the Frame before grouping removes
   the run altogether. Compare `runs` with `runs_after_frame_filter`.
3. **Admit every recorded event.** Run with `all`. Event 5 now refutes
   both claims for steady. Event 9 does the same for idle. The reports
   are unchanged. We changed the domain of the judgment.

If a successful trial requires positive evidence, state that condition
separately. The study computes `nonempty_coverage` with
`expr!((events > 0) && every_event)`. This excludes vacuous success
while preserving the unknown result of the gap.

## Plan · What have we checked?

The Kernel compares the prepared result with serialized Plan replay.
An [independent test](../../../tests/dataframe_scope.rs) checks all
81 assignments of true, false and unknown to the four cells of a
two-event run. With false < unknown < true, AND takes the minimum and
OR takes the maximum. The test calculates both orders directly and
compares them with the grouped Polars expressions.

A fixed witness always suffices for event-by-event coverage. The split
run defeats the converse. These checks establish how the client evaluates
the claims on the stated inputs. Whether the experiment requires a single
calibrated detector throughout is a separate question of experimental
design.

```sh
cargo test --locked -p gds --test dataframe_scope --example dataframe_scope
```
