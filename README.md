# Organon

Organon is a Rust-based platform for **graph data science and graph machine
learning (GML)**. It brings graph projection, feature computation, model
training, and workflow execution into the same workspace. You can start with
node and relationship tables, train on a projection of those tables, and trace
predictions back to the original Dataset node IDs.

## Run a graph ML pipeline

Run the example from the repository root.

```sh
cargo run -p gds --example taskframe_shell_analytic_pipeline
```

The example projects a small labeled Dataset into a graph. The Form asks
for prediction first. GraphFrame finds the model dependency, so TaskDaemon
runs training before prediction. The classifier learns
node classes from FastRP embeddings using logistic regression. The example
prints held-out accuracy and maps the predictions back to Dataset node IDs.
[Example source](gds/examples/taskframe_shell_analytic_pipeline.rs)

The [Oculus Document lesson](gds/fixtures/collections/dataset/dataset_oculus/README.md)
uses the same TaskFrame machinery for NLP. Its Shell calls exchange Dataset
artifacts and return Concept judgments.

```sh
cargo run -p gds --example dataset_dsl_oculus -- --taskframe
```

## Explore the platform

- **Kernel.** The `gds` crate runs graph algorithms and ML procedures. Start
  with [Dataset](gds/src/collections/dataset/README.md) for graph queries,
  Polars computation, and saved stages. For another GML workflow, see the
  [link prediction example](gds/examples/proc_pipeline_link_prediction.rs).
- **Agent.** Forms specify work and TaskFrames carry it into execution. The
  [Agent package](agent/README.md) describes the TypeScript Task, Agent, and
  Workflow vocabulary.
- **Logic.** Dataset’s LogicFrame connects Corpus evidence, Language, and
  inference. The [Oculus example](gds/fixtures/collections/dataset/dataset_oculus/README.md)
  shows a Plan admitting one Feature and refusing another, then saves the
  evidence for a derived judgment.

## Research commitments

Can we see what a model learned from a graph, why the workflow admitted the
evidence it used, and what changes when the evidence changes? Held-out
evaluation makes empirical adequacy testable. Recorded decisions make the
workflow open to inspection. Saved stages let us trace how a result changes
under revision.

The [alignment charter](docs/ALIGNMENT-CHARTER-STATISTICAL-REFLECTION.md)
sets out the relation between empirical fit, conceptual validity, and
rationale. The [Intuition Architecture](reality/doc/INTUITION-ARCHITECTURE.md)
records Organon’s early philosophical framing.
[The Absolute Idea](gds/doc/ABSOLUTE-IDEA.md) develops the Ocular Idea
and traces it into the Dataset Kernel.

## License

See [LICENSE](LICENSE).
