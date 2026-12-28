# Exemplar 018 — Does an empty batch end the stream?

## Principle

An empty result is an observation about one batch. Exhaustion is a
statement about the source. Confusing them loses every later match.

## Read the evidence

The [example](../../../examples.old/dataset_bf_streaming_lazy.rs) starts with eight
scores and attaches a lazy transform to a StreamingDataset. Add one to each
score, keep adjusted scores greater than 20 and return the ID and adjusted score.
Predict the first batch before opening the [recording](../../../fixtures.old/collections/dataset/baseframe/dataset_bf_streaming_lazy.json).

| Input IDs | Scores | Surviving pairs of ID and adjusted score |
|---|---|---|
| 1, 2, 3 | 5, 10, 15 | none |
| 4, 5, 6 | 20, 25, 30 | (4, 21), (5, 26), (6, 31) |
| 7, 8 | 35, 40 | (7, 36), (8, 41) |

[StreamingBatchIter](../../../src/collections/dataset/base_frame/streaming.rs)
advances its offset over the input. Each call to the iterator builds and
collects the transformed slice. The first call returns a table with zero rows.
Only the fourth returns `None`. The recording preserves the empty array.

## Try it

```sh
cargo run --locked -p gds --example dataset_bf_streaming_lazy
```

Move the filter before the addition and test the original score against 20.
Which observation disappears? ID 4 is the witness that the order matters.

[Compare the batch boundaries in Exemplar 017](017-streaming-dataset-procedure.md).
