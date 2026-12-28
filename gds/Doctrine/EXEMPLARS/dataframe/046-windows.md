# Exemplar 046 — How does the run return to the event?

**Resume here.** Open the [RustScript](../../../examples.old/dataframe_windows.rs)
beside the [recording](../../../fixtures.old/collections/dataframe/dataframe_windows.json).
Find event 102. Its signal is 12. Is that above the mean of its run?

```sh
bash gds/Doctrine/workbench.sh run windows after
bash gds/Doctrine/workbench.sh run windows before
```

The two commands return the same five visible event IDs. They differ in
when they exclude event 101, whose signal is 20.

| Filter placement | Red signals used | Mean | Deviation of 102 | Previous event |
|---|---|---:|---:|---|
| After the window | 12, 20, 4 | 12 | 0 | 101 |
| Before the window | 12, 4 | 8 | +4 | None |

The observation is unchanged. Its relation to the group changes. A
judgment about an individual therefore needs the scope of its comparison.

## Design and Components

```mermaid
flowchart LR
  F["Frame · interleaved event IDs"] --> L["LazyFrame · partition by run"]
  L --> G["GroupBy · one mean per run"]
  L --> W["Window · one mean per event"]
  G --> P["Plan checks · compare by run"]
  W --> P
  P --> R["Frame · event, mean, deviation"]
```

[Exemplar 045](045-scope.md) reduced each run to one row. Here we
return the same determination to each member of the run.

```rust
col("signal").mean().over([col("run")])?.alias("run_mean")
```

In a second projection we can now ask `expr!(signal > run_mean)`.
The mean describes the entire partition, including later events.
It would be inappropriate as a baseline restricted to the past.

## Which event came before this one?

The first red event to arrive is 102. Its predecessor by clock time
is 101, the third row in the input. The clock ticks are unique per run.

```rust
let previous = col("event").shift(lit(1_i64)).over_with_options(
    Some([col("run")]),
    Some(([col("tick")], SortOptions::default())),
    WindowMapping::GroupsToRows,
)?;
```

The ordering governs the shift within each run. The result returns to
the original row positions. Reverse the arrival order and compare by
event ID. The same event should still have the same predecessor.

This identity claim depends on the mapping. The [mapping tests](../../../tests/dataframe_windows.rs)
also exercise `Join`, which can attach a whole list of members to each
row, and `Explode`, which can change row count and order. With
`Explode`, map identifiers alongside values.

## Check the judgment

The Kernel compares the window mean with an independent GroupBy,
checks original columns, and replays the serialized Plans. Compare
`window_rows` with `visible_events` to see exactly when 101 disappears.
The design question is whether 101 should contribute to the reference
population. The filter position records our answer.

```sh
cargo test --locked -p gds --test dataframe_windows --example dataframe_windows
```
