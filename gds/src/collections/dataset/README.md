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

An analysis can use one Frame, pass a BaseFrame into a MetaFrame Plan, or
turn a realized LogicFrame into a graph for a new BaseFrame query. The
complete cognitive cycle below is one application of the three levels.
[Oculus as a general Analytics framework](../../../doc/OCULUS-CONTROL-FLOW.md)

A `.frame` folder saves Component state across stages. You can resume from the
latest stage, inspect saved objects, and verify the recorded history.
[Frame schema map](../../../doc/FRAME-SCHEMA-MAP.md)

## Run a complete cognitive cycle

Run the example from the repository root.

```sh
cargo run -p gds --example dataset_bf_path_query
```

Which references from a reading list are ready for review? BaseFrame follows
`REFERENCES` links. MetaFrame computes and displays the Features that determine
which notes pass the review rule. LogicFrame carries the selected note with its
Corpus evidence. The example replays the combined Path to reproduce the result.
[Example source](../../../examples/dataset_bf_path_query.rs)

## Oculus

Call the level you need with an [OculusHandle](oculus.rs). Both direct calls
take Rust IR and can run in memory without Shell, a plugin or a FrameFolder.

| Call | Input | Result |
| --- | --- | --- |
| `eye.gql(&statement, None, None)?` | GQL Statement with graph sources, optional arguments and cancellation | BaseFrame with Node, Link and replayable Path |
| `eye.sml(&meta, &env, EvalMode::Fit)?` | Prepared Model, Feature and Plan with their execution environment | MetaFrame materialization with the appearance, admission decisions and history |

Here SML names the internal MetaFrame IR. A Plan can start from a Dataset.
To continue a GQL query with its Path intact, supply `Plan::from_base(base)`
when preparing the MetaFrame. For a Corpus-bound evaluation pass the prepared
MetaFrame directly to `LogicFrame::open`. It checks source identity before
running the Plan.

To inspect an existing LogicFrame, bind a new Statement to
`logic.stage_sources()?` and run it with `eye.gql`. The query returns
a BaseFrame and leaves the stage available for further questions.
[Independent calls and explicit composition](../../../tests/oculus_frames.rs)

GraphFrame can submit the same work through TaskD. Bind native inputs with
`OculusPipeline::with_analysis`. The Shell Components `analytics.gql`,
`analytics.sml`, `analytics.hol` and `analytics.inspect` can exchange
named Frame objects in the run’s Dataset.
[Shell Analytics over native Objects](../../../doc/OCULUS-CONTROL-FLOW.md#shell-analytics-over-native-objects)

For a registered workflow, `eye.mediate` returns a Concept receipt.
The NLP example follows
Corpus evidence through Feature evaluation and into Language and Logic. Its
saved stages show which Features the Plan admitted or refused and what Logic
derived from the admitted judgments.
[Oculus example](../../../fixtures/collections/dataset/dataset_oculus/README.md)
