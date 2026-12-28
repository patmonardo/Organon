# Doctrine Workbench

## Build a live MetaFrame

Open the [Model builder](http://127.0.0.1:3000/doctrine?view=model) with
the [local Workbench](../../model/workbench/README.md#shell-analytics-and-the-live-metaframe).
The [starting Model](DATASET/model.json) supplies only the proposal.
Choose **Analyze Model**. Why must `citations` precede `references` in the
Plan when the reader appears first in the editor?

Choose **Run Model**. Change what `citations` provides to `Quantity`.
Analyze and run again. Inspect the ground for refusing `references`,
then the ground for refusing `total`. Why does `notes` survive?

Restore `CitationCount`, change the unit of `citations` to `seconds`
and remove `seconds` from **Licensed units**. Analyze the change. Compare
the judgment of the mark under each schema with the dependency judgment
from the previous run. Reset the example to clear the comparison.

## Query a fitted Model

Open the [GQL designer](http://127.0.0.1:3000/doctrine?view=designer).
Use **Preview query** to check the pattern and load the labels, links and
fields. **Fit & query** fits the current draft and queries that stage.
A successful job can tell you precisely why a Feature was refused.

1. **Dependencies** follows `DEPENDS_ON` from reader to provider. Compare
   the three rows with the Plan's arrows from provider to reader. Remove
   the status fields to see just the underlying relation.
2. **Two hops** follows `total → references → citations`. Run it, choose
   **Pin for comparison**, then select `citations` in the table. Change
   **Provides** to `Quantity`. Return to the Designer and preview and run
   the same query. The three names persist. The Plan admits `citations`,
   refuses `references` on the type of its input and refuses `total` for
   the loss of its provider.
3. **Typed links** keeps the same revision. Inspect the requirement,
   promise and typing of each dependency alongside the decisions at
   both ends. The link from `total` to `references` is well typed.
   Why is `total` still refused? Select `ill-typed` to isolate the
   upstream mismatch. Clear the filter, then clear **Provides** on
   `citations`. What does the new `untyped` result actually warrant?
4. Restore `Quantity`. **Plan decisions** asks about marks judged
   necessary. Change the filter to `b.status <> 'admitted'`. Compare the two grounds. Select
   a status in the result to make it the next filter.
5. **Model & Plan** starts at the stage. Remove the last hop and follow
   `CONSIDERS` from the Plan. Add `c.modality` and `c.status`. Which
   distinction would disappear if we kept only the returned columns?

The [Shell reference](REFERENCES/shell/analytics-gql.md#query-the-stage-graph)
gives the supported syntax and source binding. **Model IR** keeps the Form,
preview and live evidence available for inspection.

## Does the counting rule change every citation count?

Run the [RustScript experiment](../examples.old/dataset_mf_plan_experiment.rs)
from the repository root.

```sh
CARGO_PROFILE_DEV_DEBUG=0 cargo run -p gds --example dataset_mf_plan_experiment
```

Document `a` cites `b` twice and `c` once. Document `b` cites `c` once. Predict which
counts will change if we count each cited work only once. The GQL match
selects citing documents, so `c` contributes as a target. We have no
measurement for `c` as a citing document.

The [experimental design](../src/collections/dataset/plan/experiment.rs)
declares the question before either trial runs.

```rust
let design = ExperimentalDesign::paired(
    "document", "rule", ["mentions", "works"], ("citations", DataType::UInt32),
)
.hold("mentions", DataType::UInt32)
.hold("works", DataType::UInt32)
.requiring("Count");
let study = model.design(design, &env)?;
```

1. Compare the refusal of `Quantity` with the two admissions in
   `study.review()`. Both proposals use the same expression. Why does
   `CitationCount` satisfy `Count`? What can Polars tell us from `UInt32` alone?
2. Inspect `study.run()`. Both trials begin with the same BaseFrame.
   Pairing by document gives a change from 3 to 2 for `a` and agreement at
   1 for `b`. What does that agreement tell us about `b`?
3. Read the final GQL result. The fitted stage records that `citations`
   depends on `rule`. The dependency warrants asking about a difference.
   Only the observations tell us which documents exhibit one.

The [Kernel implementation](../src/collections/dataset/meta_frame/experiment.rs)
runs in Rust. The Dashboard's additive Model editor has its own bounded
input language. The [Dataset guide](../src/collections/dataset/README.md#experimental-design)
describes what the comparison checks and what survives a trial.

## Logic of Experience

**Can lowercasing change recognition for every token and still have zero
average effect?** Open [Experimental design](http://127.0.0.1:3000/doctrine/experiments)
in the [local Workbench](../../model/workbench/README.md#shell-analytics-and-the-live-metaframe).
The [starting study](DATASET/recognition.json) identifies three token
occurrences. Predict the outcome before you run it.

### Review and revise a live study

1. Keep **Lowercase** and **Strip period** on **Vary**. Choose **Review
   design**. The highlighted column identifies the rule under test.
   Inspect the Feature admissions and **Experiment IR → AppFrame**.
   The Kernel has checked the four trials on an empty typed source.
   Which column in the matrix still has no observations?
2. Choose **Run experiment**. Compare **0 → 1** with **2 → 3**. Select
   **Changes only**. Which token loses recognition twice? Which two gain
   recognition only when the period is removed?
3. Choose **Try three factors**. This loads a fresh study with spaces
   around the fruit spelling and tests trimming. Review and run again.
   Of twelve pairs, only **3 → 7** changes recognition. Why do the other
   two rules have to be on for trimming to help this token?
4. Replace the fruit spelling with `Apple.` without spaces. The edit clears
   the evidence. Review and run again. What does **Supported** establish
   about these three occurrences? Could adding another token refute it?

The [Shell study](../src/shell/sml/recognition.rs) takes 1–24 occurrences
and three rules. Each can stay on, stay off or vary. The Model tests
exact agreement with the expected spelling. The Kernel returns every
trial's candidates and responses. An explicit `analytics.sml → analytics.gql`
composition can query the last trial, where all varying rules are on.
This choice fixes which stage the query sees regardless of its score.

### Run the RustScript study

The [factorial example](../examples.old/dataset_mf_plan_factorial.rs) uses the
same starting question with a GQL roster. Run it from the repository root.

```sh
CARGO_PROFILE_DEV_DEBUG=0 cargo run -p gds --example dataset_mf_plan_factorial
```

The [Bhāṣya on Kośa II.46](../../reality/src/logos/kosa-logic/02-indriya/VAK_2.46_bhasya.md#L261)
asks what we must know about a continuum to discern change. Our design
takes a question from that discussion. **What must we identify again
to say that something changed?** Here we identify the same token occurrence
across alternative computations. Trial numbers specify alternatives.
They carry no claim about temporal succession.

### Design the comparison

Before the first GQL match, specify what counts as a unit, what can vary,
what must persist and which observation could refute the claim.

```rust
let design = ExperimentalDesign::factorial("token", ("correct", DataType::Boolean))
    .factor("lowercase", [false, true])
    .factor("strip_period", [false, true])
    .hold("spelling", DataType::String)
    .hold("expected", DataType::String)
    .test_invariance("lowercase");
let matrix = design.matrix(&form)?;
```

One GQL projection supplies the roster of eligible token IDs. A second
supplies spelling and expected recognition. Attach the roster with
`design.population(&roster)?`. If the second query loses an eligible token,
the Plan refuses the population before Fit. The investigator decides
which tokens belong on the roster.

Read the matrix and predict the answers for three occurrences. The fruit
`Apple.` should become `apple`, `Word.` should become `word`, and the
company `Apple` should remain `Apple`. Inspect the admissions in
`study.review()` before calling `study.run()?`.

| Trial | Lowercase | Strip period | Fruit | Word | Company | Correct |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | Off | Off | No | No | Yes | 1/3 |
| 1 | On | Off | No | No | No | 0/3 |
| 2 | Off | On | No | No | Yes | 1/3 |
| 3 | On | On | Yes | Yes | No | 2/3 |

### Judge the claim

Compare trials 0 and 1. Lowercasing costs one recognition. Compare 2
and 3. It gains two and costs one. The two changes in accuracy, −1/3
and +1/3, average to zero. The interaction is half their difference, +1/3.

The claim in `test_invariance` concerns **each occurrence at each fixed
setting**. The company alone refutes it. Read the six comparisons in
`evidence.judgments()[0]` to see what happened to the other two tokens.
Which facts would disappear if we retained only the four accuracy scores?

Finally, the example runs GQL over trial 3. Follow `correct` to
`candidate` and then to its providers. The graph explains how the
rules enter the computation. The paired observations show when they
matter. The [Dataset guide](../src/collections/dataset/README.md#factorial-designs)
explains which judgments the Kernel can make with incomplete evidence.

## One document, three Frames

Open [Why is the cat undetermined?](http://127.0.0.1:3000/doctrine/documents)
and keep the middle document selected. Change the premise from Dog to Cat.
The source hash stays fixed. The Feature value and the conclusion change.
[Exemplar 037](EXEMPLARS/dataset/037-document-judgment.md) explains why.

Select a Frame to inspect the same result from a different direction.
Each also opens three questions from the [Analytics reading list](DATASET/analytics.json).
These are independent exercises. The three Frames are views into the work,
and the nine Components can participate in different combinations.

| Frame | What to inspect | Further exercises |
| --- | --- | --- |
| BaseFrame | The row, its source and the filter that kept it | [Node](../examples.old/dataset_bf_node_gql.rs), [Link](../examples.old/dataset_bf_link_gql.rs), [Path](../examples.old/dataset_bf_path_gql_catalog.rs) |
| MetaFrame | The Boolean Feature and the ground for refusing a different proposal | [Model](../examples.old/dataset_mf_model_gql_form_revision.rs), [Feature](../examples.old/dataset_mf_feature_dag.rs), [Plan](../examples.old/dataset_mf_plan_gql.rs) |
| LogicFrame | The premise, rule and conclusion for the selected document | [Corpus](../examples.old/dataset_lf_corpus_curation.rs), [Language](../examples.old/dataset_lf_language_gql_witnesses.rs), [Logic](../examples.old/dataset_lf_logic_feature_fol.rs) |

The [Agent evidence](http://127.0.0.1:3000/doctrine/documents/context?document=02-cat.txt&premise=dog)
and Dashboard use the same [recording](../fixtures.old/collections/dataset/dataset_oculus/document-subsort.json).
The Rust example computes both fits. The Shell binds the Dog workflow.
The Dashboard lets you inspect the recorded evidence without running a job.

## Follow a missing column

Open **MetaFrame → Feature** in the document study or go directly to
[How far does a refusal travel?](http://127.0.0.1:3000/doctrine/features).
Choose **Restore all** and follow input 2 to the report. Now select
**double**, then **plus**. Each change removes the report. Which values
can you still compute in each case?

[Exemplar 038](EXEMPLARS/dataset/038-feature-dependencies.md) follows the two
branches. The [Agent evidence](http://127.0.0.1:3000/doctrine/features/context?conflict=double&input=2)
identifies the same input, provider links, available values and recorded
refusals. Use `conflict=none` to inspect the original result.

With the [live Workbench](../../model/workbench/README.md#shell-analytics-and-the-live-metaframe),
select **Preview Model** and **Run Model**. The Shell gives MetaFrame the
input values and the four proposed Features. It derives the dependencies
again. **Query the Feature graph** asks BaseFrame about the recorded
dependencies. Each `PROVIDES` link runs from provider to consumer.
Two links end at `report`. Refuse `double` and trace the missing
column through `quad` to `report`. The other branch still produces `plus`.

## Three LogicFrame studies

Start with [Corpus](http://127.0.0.1:3000/doctrine/logicframe/corpus).
The sentence stays put while the guideline changes. In
[Language](http://127.0.0.1:3000/doctrine/logicframe/language), follow a
null value to its source. In [Logic](http://127.0.0.1:3000/doctrine/logicframe/logic),
switch quantifiers and find the document that decides each claim.

Each study opens its own Corpus. The tabs connect the questions. They
do not pass a result from one run to the next. The page and **Agent
evidence** use the same selection and [recordings](../fixtures.old/collections/dataset/logicframe).
For example, compare [the existential claim](http://127.0.0.1:3000/doctrine/logicframe/logic?select=exists)
with [the Agent’s evidence](http://127.0.0.1:3000/doctrine/logicframe/logic/context?select=exists).

## What can the Agent conclude?

Start with [The job succeeded. Did the Form?](REFERENCES/form/return-judgment.md).
Trace one Program through two recorded PageRank runs in the
[Workbench](http://127.0.0.1:3000/workbench). Inspect the evidence for each
judgment in Forms.

## Shell manual

Open [Workspace → Shell](http://127.0.0.1:3000/doctrine/shell) or use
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
| `run cluster` | [FastRP → K-Means](../examples.old/shell_successor_graph.rs) reads its calls from Doctrine. The working graph gains an embedding. The original stays unchanged. |
| `run classify` | [Train → predict](../examples.old/taskframe_shell_analytic_pipeline.rs) shows why TaskFrame trains first even when the Form asks for prediction first. |
| `run gql` | [Query referral links](REFERENCES/shell/analytics-gql.md) through the Form Application. Compare the [Analytics GQL](http://127.0.0.1:3000/analytics/gql) with the Form receipt. |
| `run documents` | [Analyze documents](../examples.old/dataset_dsl_oculus.rs) uses a bound Corpus. Each run prints the path of a newly saved Learning stage in the temporary directory. |
| [Open in Automation](http://127.0.0.1:3000/automation?pipeline=referrals) | Inspect PageRank → WCC on five synthetic contacts. Live use requires an explicit preview and run. Offline you see the recording. |

The [Agent context](http://127.0.0.1:3000/doctrine/shell/context) and Shell page
share the [worked calls](DATASET/shell.json), [short descriptions](DATASET/shell-index.json)
and [recorded registry](../fixtures.old/collections/shell/shell_components.json).
The registry tells you which modes the Rust Shell declares.

### One algorithm, two ways to run it

Start with [Why does WCC wait for PageRank?](REFERENCES/shell/referral-plans.md)
or [compare the two plans in Shell](http://127.0.0.1:3000/doctrine/shell?component=wcc#referral-plans).
The recorded previews work offline.

Open [Algorithms](http://127.0.0.1:3000/algorithms) and run PageRank in
`stream` mode to see individual scores. Direct Compute calls the Algorithms
application and returns the result immediately.

In [Automation](http://127.0.0.1:3000/automation), preview the referral Form.
PageRank writes `rank` on the working graph. WCC runs afterward because the
graph changed. It reads the links and ignores the scores. Remove WCC and
preview again. Even with one Shell call, the Form application still prepares
a plan. Only **Run pipeline** submits the job.

### Component names and Form operators

The [Agent schema](../../model/src/sdsl/shell-component.ts) gives a Component
one name across the Shell registry, Form `opInputs`, the compiled AppFrame plan
and the Jobs ledger. Qualify the operator in `program.morph.patterns`.

| Family | Form namespace | Form operator | Component name and input key |
| --- | --- | --- | --- |
| Algorithm | `algo` | `algo.bfs` | `bfs` |
| GML | `shell.node_classification` | `shell.node_classification.train` | `node_classification.train` |
| Analytics | `shell.analytics` | `shell.analytics.gql` | `analytics.gql` |

Use the registry's lowercase spelling, including established abbreviations
such as `scc`, `wcc`, `bfs` and `dfs`. Keep mode and direction separate from
the name. For example, `analytics.gql` runs in `stream` mode with the direction
`analytic`. The Shell registry determines which operations exist.

Search the Dashboard by either name or operator. The
[comparisons](DATASET/shell-pairs.json) connect alternatives by the question
that distinguishes them. For example, on a single directed link A → B,
[SCC](http://127.0.0.1:3000/doctrine/shell?component=algo.scc) finds two
groups because B cannot reach A. WCC finds one. Choosing a related Component
opens its manual entry without adding a step to the execution plan.

For [Analytics](http://127.0.0.1:3000/doctrine/shell?component=shell.analytics.gql),
use `shell.analytics.gql` with a graph and a query. For document analysis,
`shell.analytics.execute` selects a workflow supplied by the host.

### Which GQL?

[Analytics](http://127.0.0.1:3000/analytics) groups the worked
`shell.analytics` calls. Its [GQL browser](http://127.0.0.1:3000/analytics/gql)
runs a read-only match through BaseFrame and returns observations. The
Form operator identifies the pipeline. A graph input or a `MATCH` pattern
alone cannot establish whether the work is analytic or synthetic.

Keep synthetic GML queries with the GML pipeline that uses them. The
current registry publishes training and prediction Components for GML.
The Dashboard provides no GML GQL endpoint. The BaseFrame lesson on
the Analytics page shows the notation and Polars plans from recorded
Rust examples separately from the live query browser.

### Checking the registry

When the registry changes, review the descriptions, regenerate its recording
with `cargo run --locked -p gds --example shell_components -- --record`, then
run `cargo test --locked -p gds --example shell_components`. The test compares
the recording with the Kernel and checks guide modes and algorithm settings.
Run the examples to check their graph, model and plugin bindings.

## Study DataFrame types

```sh
bash gds/Doctrine/workbench.sh run types
# Set the first order to one plain roll and three seeded rolls.
bash gds/Doctrine/workbench.sh run types 1 3
```

[Exemplar 042](EXEMPLARS/dataframe/042-type-judgment.md) compares the
same orders under two price assignments. Read `orders` for the difference
between the totals and `fields` for the difference between Polars and
the catalog. The command prints fresh results and leaves the checked-in
[recording](../fixtures.old/collections/dataframe/dataframe_type_judgment.json)
alone. Refresh it from the repository root with
`cargo run --locked -p gds --example dataframe_type_judgment -- --record`.

In [Exemplar 043](EXEMPLARS/dataframe/043-clock.md), move the clock
origin without changing the intervals. Compare the positive event
counts, the means and the reasons for the two null readings.

```sh
bash gds/Doctrine/workbench.sh run clock small
bash gds/Doctrine/workbench.sh run clock
```

Refresh the [clock recording](../fixtures.old/collections/dataframe/dataframe_clock.json)
with `cargo run --locked -p gds --example dataframe_clock -- --record`.

In [Exemplar 044](EXEMPLARS/dataframe/044-predicates.md), change the
rule for accepting an event. Compare `filter_not` with `remove`, then
locate the extra event IDs in `unknown`.

```sh
bash gds/Doctrine/workbench.sh run predicates both
bash gds/Doctrine/workbench.sh run predicates either
```

Refresh the [two-detector recording](../fixtures.old/collections/dataframe/dataframe_predicates.json)
with `cargo run --locked -p gds --example dataframe_predicates -- --record`.

[Exemplar 045](EXEMPLARS/dataframe/045-scope.md) asks whether one
detector covers an entire run. Compare `every_event` and `same_detector`
in the split run. Change the scope and inspect the idle run.

```sh
bash gds/Doctrine/workbench.sh run scope eligible
bash gds/Doctrine/workbench.sh run scope all
```

Refresh the [scope recording](../fixtures.old/collections/dataframe/dataframe_scope.json)
with `cargo run --locked -p gds --example dataframe_scope -- --record`.

[Exemplar 046](EXEMPLARS/dataframe/046-windows.md) brings a run mean
back to each event. Compare event 102 in `window_rows` before and after
moving the filter. Check `visible_events` for the final IDs.

```sh
bash gds/Doctrine/workbench.sh run windows after
bash gds/Doctrine/workbench.sh run windows before
```

Refresh the [window recording](../fixtures.old/collections/dataframe/dataframe_windows.json)
with `cargo run --locked -p gds --example dataframe_windows -- --record`.

## The BaseFrame collection

Open the [recorded library](http://127.0.0.1:3000/doctrine?view=library) in the [Organon Dashboard](../../model/workbench/README.md).
Start with **Test a verb** in [Exemplar 036](EXEMPLARS/dataset/036-sentence-scope.md).
Choose **fly** and switch between the two sentences. The same verb remains
possible for the shared subject. Only one sentence has a direct link to it.
**Agent evidence** shows the three recorded Links behind your selection.

Switch to **Count observations** in [Exemplar 034](EXEMPLARS/dataset/034-baseframe-gql.md).
Count Links, then Tokens. The two Links from “runs” have different identities
but begin at the same occurrence. Follow a row across two batch sizes in
[017](EXEMPLARS/dataset/017-streaming-dataset-procedure.md), inspect the first
empty batch in [018](EXEMPLARS/dataset/018-streaming-lazy-deferred.md), or
switch from the catalog to the query result in 035. Each view reads a
recording and works without a running Kernel.

**Browse collection** opens the index. **Lessons** pairs a Principle with Rust source and
recorded evidence. **Needs a lesson** shows the remaining examples.
The reading list preserves selection order in this browser. Exporting it
gives you a small JSON selection to share or review.

The [Doctrine Dataset](DATASET/baseframe.json) supplies the order, topic and
question for each `dataset_bf_*` example. [Exemplar 035](EXEMPLARS/dataset/035-doctrine-dataset.md)
uses BaseFrame to query this very catalog. The [Agent view](http://127.0.0.1:3000/doctrine/context)
provides the catalog, the featured graph and the recorded review positions. Its `current` flag
compares only the pending examples, their positions and the catalog size.

### Curate a lesson

1. Choose one question. Keep its Cargo example name stable.
2. Write a short exemplar in [EXEMPLARS/dataset](EXEMPLARS/dataset) with a
   `## Principle` paragraph. Link to the example and the observation that
   would let a reader challenge its conclusion.
3. Use the [fixture writer](../examples.old/support/doctrine_fixture.rs) and
   run the example with `-- --record`. Inspect the resulting JSON in
   [the BaseFrame collection](../fixtures.old/collections/dataset/baseframe).
4. Add the exemplar filename to its catalog row and index the reading in
   [Doctrine](INDEX.md). Regenerate the review and run the Dashboard tests
   from the Organon root.

```sh
cargo run --locked -p gds --example dataset_bf_framing_curation -- --record
pnpm --filter dashboard-v4 test
```

The Dashboard reads checked-in files at build time. Restart development
or rebuild after changing the collection. No browser action executes Cargo.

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
