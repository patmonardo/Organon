# Oculus as a general Analytics framework

Implementation guide and working requirements. Layer **Kernel**, at the boundary with
Agent and Logic. The target is **conceptual validity**. A caller should be
able to establish which data answered a question, what the answer warrants,
and why it was used in a subsequent judgment.

The Rust walkthroughs below link to the archived examples. For runnable
checks in this checkout, see the [Frame integration tests](../tests/oculus_frames.rs).

## Start with the tables

The [shipment study](https://github.com/patmonardo/Organon/blob/13978b362c433f50d6fb0ee17be8a9790b94ea55/gds/examples/dataset_oculus_shipments.rs) follows two
ordinary DataFrames through a network query and a planning decision. One
table records deliveries. The other gives each depot's receiving limit.
Direction matters because the applicable limit belongs to the destination.

```mermaid
flowchart TD
    Tables["DataFrames · depots and deliveries"] -->|identities and endpoints| Graph["KnowledgeGraph"]
    Graph -->|GQL| Base["BaseFrame · one row per delivery"]
    Base -->|inspect| Physical["Node · DataFrame<br/>Link · LazyFrame<br/>Path · Plan"]
    Base -->|Plan::from_base| Meta["MetaFrame · Model, Feature, Plan"]
    Meta -->|before Fit| Order["Feature dependency order"]
    Meta -->|Fit| Stage["Materialized stage"]
    Stage -->|base| Output["BaseFrame · deliveries over the limit"]
    Stage -->|mediation| Relations["Model → Feature → Plan relations"]
    Relations -->|GQL| Evidence["BaseFrame · Features that reached the Plan"]
```

There are two senses of Plan here. BaseFrame's Path retains a computational
plan that Polars can replay. MetaFrame's Plan expresses what to do with
the Features that pass admission. In the study, the former retains the
joins that identify the receiver, and the latter selects excess deliveries.

[Plan and MetaFrame](PLAN.md) traces a stage from the Frame into the Plan
and back, including admission, Fit and Predict, and the saved declaration.

The dependency order is available as soon as the MetaFrame is prepared.
The [mediation report](../src/collections/dataset/plan/mediator.rs) records
which proposals reached the Plan in a particular run. Querying that report
gives the next investigation a network of decisions to work with.

## The question determines which Frames participate

The original Oculus application lets us see a complete cognitive cycle.
BaseFrame supplies an appearance, MetaFrame determines it through a Model,
Features and a Plan, and LogicFrame relates the result to Corpus, Language
and Logic. Saving the stage lets us inspect all nine Components together.

For general Analytics, separate three decisions. **What operation answers
the question? What does it depend on? What should happen to its result?**
The Frame levels tell us where to find the operations. Each application
chooses how to compose them and where to stop.

| Question | Use of the top-level Frames | Sufficient result |
| --- | --- | --- |
| Which notes does this reading list reference? | BaseFrame runs a GQL Statement. | Matching notes and the Path that selected them |
| How long are the texts already on hand? | MetaFrame evaluates a Plan bound to a Dataset. | Counts and the Feature admission decisions |
| How long are just the referenced texts? | Give the selected BaseFrame to the MetaFrame Plan. | Counts whose Path includes the original match |
| What can we establish from this Corpus? | LogicFrame opens the Corpus with a prepared MetaFrame. The application chooses which judgments to derive. | A judgment with its grounds, or an account of why it failed |
| What was the fingerprint of this LogicFrame’s appearance? | Use the realized LogicFrame as a graph source for BaseFrame. | The BaseFrame’s End fingerprint, with the original stage unchanged |

That last question reverses the direction of the first application.
The [Frame tests](../tests/oculus_frames.rs) follow
`LogicFrame → Dyad → BaseFrame` in memory. The
[Logic example](https://github.com/patmonardo/Organon/blob/13978b362c433f50d6fb0ee17be8a9790b94ea55/gds/examples/dataset_lf_logic_gql.rs) also follows proof
attempts back to their premises, live and after reopening. Reading a proof
and checking it again are separate operations.

The design question is **what must accompany a result when another Frame
uses it?** A measurement can begin with a table. Replaying the selection
requires its Path. Rechecking a proof requires the premises and their
Corpus interpretation. These requirements give us a way to evaluate a
proposed composition before choosing any general controller.

## When a successful computation still leaves a question open

Which transitions does the Bhāṣya give as examples in Loka 3.27?
The [Kośa study](../../reality/src/logos/kosa-logic/workbooks/loka-3.27/CONCEPT.md)
has two ways to find a pair. Joining members through the permitted relations
between their kinds yields **81 candidates**. Reading the selected
`MemberTransition` witnesses yields **9 examples**. Craving → Formations
passes the first test and fails the second.

Both computations can succeed. The editor has grounds to change the method
while retaining the question. The [local TypeScript replay](../../reality/src/logos/kosa-logic/workbooks/loka-3.27/review.ts)
demonstrates this review. Its graph comes from the Workbook project. Connecting
it to Oculus is proposed work.

## Control in the current Kernel

The [Subject–Object Pipeline proposal](SUBJECT-OBJECT-PIPELINE.md) asks how
Oculus judgments could inform subsequent GDS and GML work. The routes
below describe the calls and handoffs available today.

### Who defines and runs GQL?

The [BaseFrame API](../src/collections/dataset/base_frame/api.rs) defines
`analytics.gql` and composes Node, Link and Path. The
[Shell](../src/shell/component.rs) registers the operation and controls its
execution in a job. The request determines how the graph is bound.

```mermaid
flowchart TD
    Shell["Shell · analytics.gql"] -->|analysis ID| Native["Host-bound Statement"]
    Shell -->|query text| Workflow["GraphFrame workflow"]
    Workflow -->|bind GraphStore or fitted stage| Oculus["Oculus · Concept mediation"]
    Oculus --> Plugin["Dataset plugin"]
    Native --> GQL
    Plugin --> Match
    subgraph API["BaseFrame · api.rs"]
        GQL["gql"] --> Result["BaseFrame · Node, Link, Path"]
        Match["match_pattern"] --> Collect["collect_link"]
        Collect --> Result
    end
    Result --> Artifact["Named Frame in the run's Dataset"]
```

The individual Components implement their behavior in `component.rs`.
The Frame defines how a caller uses them together. A Component driver can
supply graph sources from stored state. In-memory GQL also works directly
on caller-supplied sources without opening a folder.

### Direct evaluation at one level

Call `BaseFrame::gql` directly for a bound Statement.
`Statement::run_base` and [`OculusHandle::gql`](../src/collections/dataset/oculus.rs)
delegate to it. `OculusHandle::sml` runs a prepared `MetaFrame` through
`MetaFrame::materialize`. SML here means the internal Model, Feature and
Plan representation. The input to the Plan can be an ordinary Dataset.
Neither call selects a successor stage or opens a Folder.

When a caller **does** want dependence, it can supply the query result
to `Plan::from_base`. The [integration tests](../tests/oculus_frames.rs)
replay the resulting Path all the way back through the original join.
For a judgment grounded in a Corpus, `LogicFrame::open` takes the prepared
MetaFrame and [checks the source before Preview or Fit](../src/collections/dataset/core/stage.rs#L235-L253).
The caller can go directly to that operation without a preliminary SML run.

Two similar names describe different operations.
`OculusHandle::mediate` dispatches a Concept request.
[`MetaFrameMaterialization::mediation`](../src/collections/dataset/core/stage.rs#L542)
reports the relations established by an already completed admission.

### Shell Analytics over native Objects

An application can give GraphFrame a bound [OculusPipeline](../src/shell/oculus.rs)
and submit the resulting TaskFrame through TaskD. Each Shell Component
selects an operation by name, for example `{"analysis":"measured"}`. The
Rust host binds the [FrameAnalysis](../src/shell/analytics.rs) under that
name. The same name identifies the result in the run’s Dataset.

| Shell Component | Host supplies | Native result |
| --- | --- | --- |
| `analytics.gql` | `Gql` with a Statement and optional arguments | BaseFrame |
| `analytics.sml` | `Sml` with a MetaFrame, PlanEnv and Preview or Fit | MetaFrameMaterialization |
| `analytics.hol` | `Hol` with a named materialization, Corpus and Language | LogicFrame with module judgments |
| `analytics.inspect` | `Inspect` with a named LogicFrame, query AST and optional arguments | BaseFrame over the stage graph |

The Shell names the automation step `analytics.hol`. Its result is a
LogicFrame, whose Components are Corpus, Language and Logic. The current
host operation checks the materialization against its Corpus and judges
Language modules. The receipt records module admission and refusal.
Executing HOL proof scripts remains future work.

For instance, a host with a prepared `statement` and `meta` can give
`meta` a Plan whose source is `Plan::from_var("selected")`.

```rust
let pipeline = OculusPipeline::new(dataset, [])?
    .with_analysis("selected", FrameAnalysis::Gql { statement, args: None })?
    .with_analysis("measured", FrameAnalysis::Sml {
        frame: Arc::new(meta), env: PlanEnv::new(), mode: EvalMode::Fit,
    })?;
```

The Form names `shell.analytics.gql` and `shell.analytics.sml`. Its
`opInputs` map passes `{"analysis":"selected"}` to `analytics.gql` and
`{"analysis":"measured"}` to `analytics.sml`. The host uses
`FormServer::run_with_oculus` or binds the pipeline to a GraphFrame plan
with `with_oculus`. The existing GraphFrame job still takes a graph
snapshot. A bound Statement uses its own sources. The JSON interface alone
cannot supply native Rust objects.

An explicit PlanEnv binding takes precedence. Otherwise the variable
`selected` requires a BaseFrame with that name. A host can supply one with
`DatasetOrb::insert_frame`, or another call can produce it in this job.
The [Shell graph](../src/shell/graph.rs) checks the required Frame levels
and schedules producers before consumers. A Plan bound directly to a
Dataset can run alone. A caller with an existing LogicFrame can likewise
run just the inspection.

The [TaskD test](../tests/oculus_frames.rs) declares all four operations
in reverse order. Logic checks the full input fingerprint against the
Corpus, takes up the materialized stage once, and judges the Language.
Inspection then queries the recorded module refusal. That refusal is an
answer the job can successfully deliver. A source mismatch fails the job.

The native result is available through `dataset.artifact(id)` and its
`frame()` accessor. The table is available through `table()`. Saving the
table alone preserves only that projection. Each run starts with the
host’s bindings and owns its outputs. Plugin workflows continue to use
`{"workflow":"…"}` and Concept receipts.

### A Shell request over a selected GraphStore

1. Form preview compiles the [Shell pipeline](../src/shell/graph.rs).
   The built-in `analytics.gql` workflow checks the query before reading
   graph rows. Its topology view accepts one directed link, unlabelled
   nodes and a restricted projection.
2. During execution the [Shell evaluator](../src/shell/evaluator.rs) orders
   calls and shares a Dataset within the run. [OculusCall](../src/shell/oculus.rs)
   asks the workflow to bind the selected graph. The
   [GraphFrame plugin](../src/collections/graphframe/plugins/gql.rs) projects
   topology and supplies the query, graph and Concept in a typed request.
3. [OculusHandle](../src/collections/dataset/oculus.rs) checks the envelope
   and its rational and empirical determinations.
   [DatasetOrb](../src/collections/dataset/core/dataset.rs) dispatches to
   the registered plugin. **The plugin calls `BaseFrame::match_pattern`
   directly.** [BaseFrame](../src/collections/dataset/base_frame/api.rs)
   builds the Link, derives the Path and collects the Node.
4. The plugin returns the BaseFrame as `baseframe.gql.matches`. Its Node
   table remains available to table readers. The Shell receipt exposes at
   most 100 values, the row count and a truncation flag. A downstream Plan
   can bind the complete result and its Path through that artifact name.
   Admission here concerns the query execution.

### Workbench Models

The [Agent](../../model/workbench/app/model/analytics-form.ts) previews a
read-only Form, checks the graph and scheduled dependencies, then evaluates
the Form through the Application Server. The [Kernel](../src/shell/sml.rs)
builds and fits the Model. The browser can submit two bounded specifications
through `analytics.sml`. The existing Rust host can still bind an analysis
by name. The Shell accepts one input style per call. The name
`analytics.sml` identifies this operation. A general SML for building and
revising Dashboard Models remains a design question.

**BaseFrame → MetaFrame.** This Form measures the text returned by a GQL
projection. The AppFrame preview records the dependency on call 0.

```json
{
  "program": {"morph": {"patterns": ["shell.analytics.gql", "shell.analytics.sml", "form.return"]}},
  "opInputs": {
    "analytics.gql": {"query": "MATCH (a)-[e]->(b) RETURN e.kind"},
    "analytics.sml": {"model": {"kind": "measure", "unit": "both"}}
  }
}
```

At execution the Plan binds the native `baseframe.gql.matches` with its
Path. The Model proposes characters first, then UTF-8 bytes. With
`both` licensed, the characters mark establishes the unit. The bytes
mark contradicts it. With `characters` alone, the schema excludes bytes
before that comparison. With `bytes` alone, the bytes column survives.
The distinction is visible even when both ways of counting yield 9 for
`REFERS_TO`.

**MetaFrame alone.** [Doctrine 038](../Doctrine/EXEMPLARS/dataset/038-feature-dependencies.md)
uses a GraphStore of the recorded provider links for its TaskFrame.
The separate [Feature Form](../../model/src/sdsl/analytics-sml.ts) uses
only `shell.analytics.sml` and `form.return`. Its Model takes a Dataset
directly. This is a small example of the Component input.

```json
{
  "model": {
    "kind": "features",
    "values": [1, 2, 3],
    "features": [
      {"name": "quad", "left": "double", "right": "double", "unit": "count"},
      {"name": "double", "left": "value", "right": "value", "unit": "seconds"}
    ]
  }
}
```

Each Feature adds two columns or a column and an integer. The seed unit
is `count`. The Shell accepts 1–100 signed 32-bit values and 1–16
proposals. Preview rejects unknown columns and cycles. A disagreement
with the seed is a valid proposal. In this example the fit refuses
`double` on its mark and `quad` on its missing provider.

Both paths return `metaframe.sml.stage`. The job holds the materialization
and returns its decisions, grounds, provider links, execution order and
up to 100 rows per numeric column. Doctrine 038 compares the live
evidence with its recording. Neither a successful job nor an admitted
Feature establishes a LogicFrame conclusion.

### What the Dashboard reflects

The local [Model builder](../../model/workbench/app/view/model-builder.tsx)
starts from [an editable input](../Doctrine/DATASET/model.json). It contains
no recorded verdicts. The standalone Task runs in the Workbench's
`metaframe-workbench` graph context. The server creates a single node
if the context is absent. Only the supplied `values` feed the Plan.

1. **Analyze Model** sends the proposal through `form_eval/preview`.
   [MetaFrame](../src/collections/dataset/meta_frame/additive.rs) builds a
   Form with licensed units and an optional chain of sorts, general first.
   `provides` marks an output. `requires` marks each input supplied by
   another Feature. A reader requiring Count accepts CitationCount when
   the declared chain is Quantity → Count → CitationCount. These sorts
   describe the column's meaning. Numeric row values do not have to equal
   the text of a sort.
2. [The review](../src/collections/dataset/meta_frame/analysis.rs) exposes
   authored marks, modality and grounds, transitive readers, Plan order
   and typed dependencies in `task.modelReview`. A necessary mark can
   still depend on an ill-typed edge. Preview starts no job.
3. **Run Model** prepares the Form again, checks the scheduled Shell call
   and submits it for Fit. Within the job, the Shell executes the prepared
   Model. The Job receipt accounts for admissions, refusals and actual
   columns. Each edit clears the previous evidence.
4. After a successful Fit the editor keeps the fitted schema in memory.
   For a new proposal it supplies `previousSchema` alongside `schema`.
   [FormBuilder](../src/collections/dataset/model/builder.rs) builds both
   Forms over the current declarations. [MetaFrame::propose_form](../src/collections/dataset/meta_frame/meta.rs)
   reports compatibility and which current marks became appropriate or
   inappropriate. This isolates the effect of the schema change even
   when the reader has edited a Feature. No shared Model is overwritten.

In [Doctrine 038](https://github.com/patmonardo/Organon/blob/13978b362c433f50d6fb0ee17be8a9790b94ea55/gds/examples/dataset_mf_feature_dag.rs), the Rust study
declares the Features once. For each change of mark, its recording carries
a proposal and the evidence from the native fit. The Dashboard selects a
case and sends only its proposal through the Form. The live fit derives its
own dependencies and decisions. TypeScript checks the message shape and
references, displays the returned grounds and compares the two observations.
A difference belongs on screen. The reader can then inspect both results.

The distinction matters for the transition from Node to Model. A Node
can show the values 1, 2 and 3. Those observations alone leave open whether
they count occurrences or measure seconds. The Model supplies that
determination. The Plan can then say why a proposed Feature conflicts
with it. In turn, the Model, Features and Plan of a realized stage can be
read as a graph through
[`stage_sources`](../src/collections/dataset/core/stage.rs#L718).
Doctrine 038 retains its recorded provider graph. The [GQL designer](../../model/workbench/app/view/stage-designer.tsx)
queries the current Model through the reverse composition.

### From an SML fit back to GQL

The same `analytics.gql` call can take `source: "metaframe.sml.stage"`.
The Shell checks for a MetaFrame producer, schedules it first and refuses
a cycle if the Model would itself need the query result. During execution
the [GraphFrame plugin](../src/collections/graphframe/plugins/gql.rs)
binds that materialization's graph sources to a BaseFrame pattern. The
two Objects survive side by side in the job Dataset. The Workbench graph
supplies Task context only. No stage data is reconstructed from a receipt.

[Preview](../src/collections/graphframe/plugins/gql/stage.rs) checks the
pattern and exposes the count Model's graph vocabulary in
`task.modelReview.graph`. The Designer offers that vocabulary when the
reader extends a path or selects a property. The reader may also edit the
GQL text. Both routes use the same Kernel parser and Plan.

The live `typed_stage_sources()` view uses the executable Model's
column dependencies. Each `DEPENDS_ON` link exposes `column`, `requires`,
`provides` and `typing`. The Plan supplies the type judgment. Its admission
decisions remain on the endpoint Features. The persisted `stage_sources()`
view retains the dependency DAG at the granularity of Feature pairs.

Each **Fit & query** evaluates a fresh Form. The Agent can pin returned
tuples and their input Model for comparison in the current editor. The
comparison preserves duplicates and nulls, ignores ordering and requires
the same query and two complete results. It cannot resume a prior job.
See the [worked example](../Doctrine/WORKBENCH.md#query-a-fitted-model).

Persisting a reviewed revision and adopting it for subsequent work
remain separate design questions.
The BF and MF operations can complete without calling LF or HOL.

### A question about a Component or stage

| Caller supplies | Who determines the graph? | What comes back? |
| --- | --- | --- |
| Live Component and view | [LogicFrame::query_component](../src/collections/dataset/logic_frame/logic.rs) selects a driver. | A result BaseFrame |
| Folder, level, stage, driver and view | [FrameFolder::query_concept](../src/collections/dataset/core/folder.rs) loads the Component frames for that stage. | A result BaseFrame |
| Live or saved LogicFrame stage | [Stage inspection](../src/collections/dataset/logic_frame/inspection.rs) combines specified Corpus, Language and Logic views with Frame identities. | GraphSources for a caller to query |

The first two routes converge at [ConceptFrames::query](../src/collections/dataset/core/frame.rs).
The driver checks reconstruction and supplies its named graph interpretation.
[Statement::run_base](../src/collections/dataset/base_frame/statement.rs)
passes the bound query to `BaseFrame::gql`, which retains Node, Link and Path.
These reads can run independently of Shell and Oculus. A caller needing
individual match witnesses can also use the [Runner with provenance](https://github.com/patmonardo/Organon/blob/13978b362c433f50d6fb0ee17be8a9790b94ea55/gds/examples/dataset_bf_path_gql_scope.rs).

The stage view already makes a concrete selection across Components. It uses
Corpus `layer_form`, Language `judgment_values` and Logic `proof_evidence`.
By contrast, [GraphFrame::from_dataset_stage](../src/collections/graphframe/dataset_stage.rs)
shows which Components own which Object Frames. A Browser asking who owns
the evidence table and one asking which passage supports a judgment need
different views. Reading a saved view and verifying its history are separate
operations.

### What comes back when we read a Feature?

In the [Feature walkthrough](https://github.com/patmonardo/Organon/blob/13978b362c433f50d6fb0ee17be8a9790b94ea55/gds/examples/dataset_mf_feature_frames.rs),
`chars` counts characters and `long` tests whether the count exceeds seven.
Follow `long` through three questions about the same computation.

| Question | Where to look | What we recover |
| --- | --- | --- |
| What did the calculation yield? | BaseFrame’s Node, while the column is present | `false` for “concept” and `true` for “judgment” |
| What did the Plan admit, and on what did it depend? | [FeatureFrames](../src/collections/dataset/feature/frames.rs) in MetaFrame | A decision record for `long` and the dependency `long → chars` |
| What expression can we run again? | [FrameFolder::restored](../src/collections/dataset/core/folder.rs#L1634) reads the lowered plan from BaseFrame’s Path | The expression `chars > 7`, recovered by the admitted Feature’s name |

The distinction matters most for a **refused** Feature. Its record retains
the ground of refusal. Restoration selects only admitted Features when
rebuilding executable work. The [saved stage example](https://github.com/patmonardo/Organon/blob/13978b362c433f50d6fb0ee17be8a9790b94ea55/gds/examples/dataset_mf_gql_saved.rs)
also shows why inspecting dependencies remains useful after the Plan has
projected `long` out of the final table.

The [driver contract](../src/collections/dataset/core/frame.rs#L334-L415)
leaves the meaning of reconstruction to the Component. For Node the driver
returns a Node. For Feature it returns a collection of records. The caller
supplies the level separately, and [Folder verification](../src/collections/dataset/core/folder.rs#L1268)
matches level and Component names to drivers again. A question for the
next design is which of these associations a Component should declare once.
The current file layout can change independently of that question.

### Where the Idea enters

The [Idea root](../src/collections/dataset/core/frame.rs#L8-L22) binds
the Beginning and End of successive Frame instances.
`LogicFrame::open` realizes a MetaFrame over a Corpus.
`LogicFrame::then` continues from the realized stage. The Frame protocol
defines the records and Component obligations. The Folder stores them,
checks continuity and supports verification and resumption.

Who calls `then`? In the [Oculus example](https://github.com/patmonardo/Organon/blob/13978b362c433f50d6fb0ee17be8a9790b94ea55/gds/examples/dataset_dsl_oculus.rs)
the **workflow plugin** writes the first stage, resumes it, supplies the
next Model and judgments, calls `then`, saves and verifies. The same
workflow can enter through the native handle or a bound Shell call.
The choice of successor is currently written into that example. The
Concept receipt records an evaluation. The Frame instance records the
Beginning and End of a stage. A workflow can produce two saved stages
within one evaluation, as this example does.

## Proposed requirements for Analytics

| Decision | Observable test |
| --- | --- |
| Identify the input each operation requires. | A measurement accepts a bound Dataset. A request for named examples identifies the study revision and evidence relation. An unavailable view gives a reason for refusal. |
| Preserve what the caller needs to examine the result. | A Browser can follow a named pair to its passage. A candidate can be traced to the kind relation that generated it. A truncated preview cannot silently become the input to further reasoning. |
| Distinguish successful evaluation from authority to assert a claim. | The join returns 81 candidates. Only the 9 selected pairs can be attributed to this selection. Missing attribution leaves the other pairs open. |
| Make continuation an explicit decision. | Inspecting a pair leaves the stage unchanged. A reviewed change of method records the prior result, the counterexample, the editor’s reason and the evidence used for the next judgment. |

An application may return the native Frame result, submit a registered
workflow for a Concept receipt, or preserve a realized stage for later
inspection. These choices can coexist. The Agent and reviewer decide
what the result licenses when the application calls for that judgment.

The open architectural question is where to resolve a Program's graph
reference across Components. [The root Ocular Graph proposal](FRAME-FOLDER-GQL-GUIDE.md#root-ocular-graph-query)
describes a possible shared definition. The current stage view gives us a
smaller place to test the requirements first.
