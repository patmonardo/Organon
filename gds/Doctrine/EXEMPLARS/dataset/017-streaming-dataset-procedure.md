# Exemplar 017 — Which observations cross a batch boundary?

## Principle

A Plan can change how a Procedure divides its work while preserving the
sequence of observations. To test that claim, follow the identities across
each boundary. A count of ten would also admit one missing row and one duplicate.

## Read the evidence

The [example](../../../examples.old/dataset_bf_streaming_procedure.rs) gives ten
observations consecutive IDs. Read the two lines of the
[recording](../../../fixtures.old/collections/dataset/baseframe/dataset_bf_streaming_procedure.json)
as two executions over the same source.

| Choice | First batch | Second | Third | Fourth |
|---|---|---|---|---|
| Default size 3 | 1, 2, 3 | 4, 5, 6 | 7, 8, 9 | 10 |
| Plan with Batch(4) | 1, 2, 3, 4 | 5, 6, 7, 8 | 9, 10 | — |

ID 4 moves from the start of the second batch to the end of the first.
Flatten either sequence and you recover exactly the IDs 1 through 10 in order.
The Rust assertions check both the boundaries and the complete sequence.

[StreamingDataset::with_plan](../../../src/collections/dataset/base_frame/streaming.rs)
uses the last Batch hint in the Plan. The source is an in-memory Dataset.
This exercise establishes how the iterator partitions it.

## Try it

```sh
cargo run --locked -p gds --example dataset_bf_streaming_procedure
```

If a downstream operation keeps only the first row of each batch, which IDs
would it return in each run? The partition now matters to the answer.

[Next, follow a batch that returns no rows](018-streaming-lazy-deferred.md).
