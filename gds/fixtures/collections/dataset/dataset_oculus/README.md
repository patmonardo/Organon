# Oculus Document judgments

The three source files have no trailing newlines. The two dog Documents have
different file IDs and share one content-addressed Source.

For [Doctrine 037](../../../../Doctrine/EXEMPLARS/dataset/037-document-judgment.md),
`cargo run --locked -p gds --example dataset_dsl_oculus -- --record` writes
[document-subsort.json](document-subsort.json). The two independent fits
share the Corpus and taxonomy. They use different premises. The default
and TaskFrame commands below keep the original Dog premise.

```sh
output="$(mktemp -d)/animals"
cargo run -p gds --example dataset_dsl_oculus -- "$output"
cargo run -p gds --example dataset_dsl_frame_inspect -- "$output"
```

Oculus dispatches a typed Corpus payload to a small Rust example plugin. Plan
admits `is_dog` and refuses `is_bird` under the authored Form. The example lifts
the dog mark into a Language Structure and checks its compatibility with
mammal. Separately, Logic derives `is_mammal` from the admitted row judgment.
The cat row stays undetermined by that rule because it has no true dog premise.
The example checks the result against `expected-mammal.tsv`.

The plugin saves the first stage, resumes it from the folder, and writes a
second stage that marks which rows have a dog judgment. It verifies both
stages, including replay of the subsort inference. The folder has nine
Component directories:

```text
bf/  node/   link/     path/
mf/  model/  feature/  plan/
lf/  corpus/ language/ logic/
```

The stage images live in `history/image/` alongside the history records.
The inspector shows the Node appearance, Link's deferred
Feature computation, and Path's lowered plan. Path includes the Plan's filter,
which keeps rows with a definite dog judgment, including `false`. The command
uses a fresh output directory, so the source fixture and earlier saved stages
can be inspected independently.

## Run the same lesson through TaskFrame

```sh
cargo run -p gds --example dataset_dsl_oculus -- --taskframe
```

The host projects the Corpus's Document → Source links into a graph and binds
the original typed Corpus request to the workflow `document-subsort`. The
Form selects `shell.analytics.execute` with `{"workflow":"document-subsort"}`.
The Form Server compiles the GraphFrame plan into a TaskFrame. TaskDaemon
observes the Shell call, and Oculus mediates the Concept through the same
plugin as the direct lesson.

The job receipt includes the Concept correlation ID, revision, judgment,
trace, facts and artifact IDs in `pipelineOutputs`. The returned Dataset
holds the actual `document-judgments` table. Inspect the judgment separately
from job success. In this example Oculus admits the request and the Plan
still refuses the individual Feature `is_bird`.
