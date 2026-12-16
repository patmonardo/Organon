# Doctrine Workbench

## Shell manual

Open [Doctrine → Shell manual](http://127.0.0.1:3000/doctrine/shell) or use
the following commands from the Organon root. Start with `cluster` to see
one Component supply the next one's input.

```bash
bash gds/Doctrine/workbench.sh man
bash gds/Doctrine/workbench.sh man fastrp
bash gds/Doctrine/workbench.sh run cluster
```

The **synopsis** shows a Component name, mode and settings. Use the **example**
to run the whole pipeline with its graph and dependencies. These commands
build only the selected Cargo example. With `DOCTRINE_WORKBENCH_BUILD=0`
they reuse the debug binary in `CARGO_TARGET_DIR` or `target`.

| Invocation | What to inspect |
| --- | --- |
| `run cluster` | [FastRP → K-Means](../examples/shell_successor_graph.rs) reads its calls from Doctrine. The working graph gains an embedding. The original stays unchanged. |
| `run classify` | [Train → predict](../examples/taskframe_shell_analytic_pipeline.rs) shows why TaskFrame trains first even when the Form asks for prediction first. |
| `run oculus` | [Document judgments](../examples/dataset_dsl_oculus.rs) uses a bound Corpus. Each run prints the path of a newly saved Learning stage in the temporary directory. |
| [Open in Algorithms](http://127.0.0.1:3000/algorithms?pipeline=referrals) | Inspect PageRank → WCC on five synthetic contacts. Live use requires an explicit preview and run. Offline you see the recording. |

The [Agent context](http://127.0.0.1:3000/doctrine/shell/context) and manual
share the [worked calls](DATASET/shell.json), [short descriptions](DATASET/shell-index.json)
and [recorded registry](../fixtures/collections/shell/shell_components.json).
The registry tells you which modes the Rust Shell declares. An Oculus call
also requires a plugin supporting that operation in the current session.

When the registry changes, review the descriptions, regenerate its recording
with `cargo run --locked -p gds --example shell_components -- --record`, then
run `cargo test --locked -p gds --example shell_components`. The test compares
the recording with the Kernel and checks guide modes and algorithm settings.
Run the examples to check their graph, model and plugin bindings.

## The BaseFrame collection

Open [Doctrine](http://127.0.0.1:3000/doctrine) in the [Organon Dashboard](../../model/dashboard/README.md).
Begin with a question. **Lessons** pairs a Principle with Rust source and
recorded evidence. **Needs a lesson** shows the remaining examples.
The reading list preserves selection order in this browser. Exporting it
gives you a small JSON selection to share or review.

The [Doctrine Dataset](DATASET/baseframe.json) supplies the order, topic and
question for each `dataset_bf_*` example. [Exemplar 035](EXEMPLARS/dataset/035-doctrine-dataset.md)
uses BaseFrame to query this very catalog. The [Agent view](http://127.0.0.1:3000/doctrine/context)
provides the catalog and the recorded review positions. Its `current` flag
compares only the pending examples, their positions and the catalog size.

### Curate a lesson

1. Choose one question. Keep its Cargo example name stable.
2. Write a short exemplar in [EXEMPLARS/dataset](EXEMPLARS/dataset) with a
   `## Principle` paragraph. Link to the example and the observation that
   would let a reader challenge its conclusion.
3. Use the [fixture writer](../examples/support/doctrine_fixture.rs) and
   run the example with `-- --record`. Inspect the resulting JSON in
   [the BaseFrame collection](../fixtures/collections/dataset/baseframe).
4. Add the exemplar filename to its catalog row and index the reading in
   [Doctrine](INDEX.md). Regenerate the review and run the Dashboard tests
   from the Organon root.

```sh
cargo run --locked -p gds --example dataset_bf_framing_curation -- --record
pnpm --filter dashboard-v4 test
```

The Dashboard reads checked-in files at build time. Restart development
or rebuild after changing the collection. No browser action executes Cargo.
The [archive](ARCHIVE/baseframe/README.md) preserves the earlier recordings.

## Terminal workbenches

List the Rust Dataset tracks, or run one BaseFrame study directly.

```sh
cargo run --locked -p gds --features workbench --bin workbench -- dataset list
cargo run --locked -p gds --example dataset_bf_streaming_lazy
```

## Shell curriculum

The canonical mediation path is:

```text
DataFrame -> TaskFrame through shell_ -> proc_ -> eval_
```

The shell track is the center of that mediation because it binds declarative
plan language to procedure runtime and then publishes an eval-readable return.

Primary artifact root for this path:

- `gds/fixtures/collections/shell/shell_compute_protocol`

## Runnable Modes

Run from repo root:

```bash
bash gds/Doctrine/workbench.sh quick
bash gds/Doctrine/workbench.sh mediation
bash gds/Doctrine/workbench.sh shell
bash gds/Doctrine/workbench.sh full
bash gds/Doctrine/workbench.sh map
bash gds/Doctrine/workbench.sh list
bash gds/Doctrine/workbench.sh example shell_compute_protocol
bash gds/Doctrine/workbench.sh cheap
bash gds/Doctrine/workbench.sh cheap-mediation
bash gds/Doctrine/workbench.sh cheap-shell
bash gds/Doctrine/workbench.sh cheap-example shell_compute_protocol
```

Mode intent:

- `quick`: short onboarding arc (DataFrame -> Dataset middle -> Shell control)
- `mediation`: explicit `shell_ -> proc_ -> eval_` teaching path
- `shell`: shell-focused curriculum slice before deeper procedure/eval descent
- `full`: systematic spine across Doctrine layers with taskframe endpoint
- `map`: write the Doctrine session map without running examples
- `list`: show low-cost modes and recommended single targets
- `example <name>`: run one exact example only
- `cheap`: built-in low-cost version of `quick`
- `cheap-mediation`: built-in low-cost version of `mediation`
- `cheap-shell`: built-in low-cost version of `shell`
- `cheap-example <name>`: built-in low-cost single-example run

Each run also emits a session map artifact:

- `gds/fixtures/collections/doctrine/doctrine_workbench_session/00-session-map.txt`

## Budget Controls

To reduce repeated compile cost:

- default behavior prebuilds examples once per run and then executes binaries directly
- set `DOCTRINE_WORKBENCH_BUILD=0` to skip prebuild and run existing binaries only
- set `DOCTRINE_WORKBENCH_REFRESH=0` to skip artifact listing output

Examples:

```bash
DOCTRINE_WORKBENCH_BUILD=0 bash gds/Doctrine/workbench.sh quick
DOCTRINE_WORKBENCH_BUILD=0 DOCTRINE_WORKBENCH_REFRESH=0 bash gds/Doctrine/workbench.sh mediation
bash gds/Doctrine/workbench.sh map
DOCTRINE_WORKBENCH_BUILD=0 DOCTRINE_WORKBENCH_REFRESH=0 bash gds/Doctrine/workbench.sh example shell_compute_protocol
bash gds/Doctrine/workbench.sh cheap-mediation
bash gds/Doctrine/workbench.sh cheap-example shell_compute_protocol
```

For the broader operating method under monthly budget pressure:

- [BUDGET-METHOD.md](BUDGET-METHOD.md)

## Reading Contract

The numbered recordings in the Shell track follow this convention.

1. `00-*` files: immediate scene and frame seeding
2. `01-*` files: shell plan and program feature commitments
3. `02-*` files: procedure result and return register
4. `03-*` files: pureform principle closure

This preserves the architectural framing:

- Kernel target: empirical adequacy (real runtime outputs)
- Agent target: conceptual validity (coherent shell/procedure coordination)
- Logic target: rationale coherence (readable doctrinal closure)

Invariant checks:

- empirical adequacy
- reflexive consistency
- dialectical mediation

## For Researchers New to the Platform

Suggested first sequence:

1. Read `INDEX.md` and `PRINCIPLE-FOUNDATION.md`
2. Run `bash gds/Doctrine/workbench.sh quick`
3. Inspect `gds/fixtures/collections/shell/shell_compute_protocol/README.txt`
4. Run `bash gds/Doctrine/workbench.sh mediation`
5. Read `EXEMPLARS/shell/029-shell-compute-protocol.md`

This workflow is intentionally notebook-like, but backed by real executable
examples and persisted fixtures.

## Server-Side Direction

The Dashboard reads the Shell manual, BaseFrame collection and recorded
evidence. The broader server proposal covers track execution, run state
and artifact APIs in [WORKBENCH-SERVER.md](WORKBENCH-SERVER.md).
