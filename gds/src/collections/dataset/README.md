# Dataset

Dataset is the part of Organon’s Rust kernel where data becomes evidence for a
judgment. A graph query can select documents, a Feature can compute a value
from their text, and Logic can use a grounded judgment about a document to
derive another. Dataset gives you a way to inspect the source, the computation,
and the grounds for the result.

## Three Frames

| Frame | Components | What it holds |
| --- | --- | --- |
| **BaseFrame** | Node, Link, Path | The data as it appears, the deferred computation, and the path by which it executes. |
| **MetaFrame** | Model, Feature, Plan | The form of the work, the Features to compute, and the Plan that governs admission and execution. |
| **LogicFrame** | Corpus, Language, Logic | Source evidence, its linguistic articulation, and the judgments and inferences drawn from it. |

A `.frame` folder saves Component state across stages. You can resume from the
latest stage, inspect saved objects, and verify the recorded history.
[Frame schema map](../../../doc/FRAME-SCHEMA-MAP.md)

## Run a Dataset

Run the example from the repository root.

```sh
cargo run -p gds --example dataset_baseframe_query
```

Which references from a reading list are ready for review? BaseFrame follows
`REFERENCES` links. MetaFrame computes and displays the Features that determine
which notes pass the review rule. LogicFrame carries the selected note with its
Corpus evidence. The example replays the combined Path to reproduce the result.
[Example source](../../../examples/dataset_baseframe_query.rs)

## Oculus

Oculus is the entry point for Dataset’s NLP pipeline. The example follows
Corpus evidence through Feature evaluation and into Language and Logic. Its
saved stages show which Features the Plan admitted or refused and what Logic
derived from the admitted judgments.
[Oculus example](../../../fixtures/collections/dataset/dataset_oculus/README.md)
