# FormServer control flow

**The Controller is the Concept.** We address it in Language. Even a URL
with arguments says what we want done. The Controller interprets the
Request, carries it out and submits the evidence to Form Judgment.

In this reading, a Frame is a **Focal Unity**. Think of a Dot from which
a sequence of Dots emerges as its Components, usually three in Organon.
The root Dot remains the point to which the work belongs and returns.
That is the sense of **Root Stack Frame** here.

## FormServer manages Forms. AppFrame controls execution.

[FormServer](../src/form/service.rs) receives a **FormRequest**. It
coordinates preparation and records the result of Form Judgment. For each
invocation it issues one [PreparedForm](../src/form/preparation.rs).
This holds the evaluation and the means of execution together until the
caller chooses to run or drop it.

The [AppFrame](../src/form/frame.rs) within that preparation is the
**Root Stack Frame of application execution**. Its authority extends over
GraphFrame and TaskFrame. **Execution Intent is the mediating moment.**
What GraphFrame determines becomes the very program of TaskFrame.

```mermaid
flowchart TD
    R["Application Server"] -->|username| H["AppDaemon"]
    H -->|select database| C["Form Catalog"]
    C -->|bind GraphStore| F
    R -->|FormRequest| S
    subgraph S["FormServer"]
        direction TB
        F["Form Preparation<br/>Link and bind inputs"]
        subgraph A["AppFrame · Root of execution"]
            direction LR
            G["GraphFrame"] -->|determines| I(["Execution Intent"])
            I -->|program of| T["TaskFrame"]
        end
        F -->|GraphProgram with bound store| A
        F -->|Form evaluation| J["Return judgment"]
        A -->|Workflow| D["TaskDaemon"]
        D -->|Job receipt| J
    end
    S --> P["FormPrint"]
```

The two paths meet in judgment. The evaluation supplies the grounds for
judgment. The job supplies evidence of what happened. AppFrame has no
reference to the Form, the evaluator, the VM lifecycle or the server.

The [Form tests](../src/form/tests.rs) make this distinction observable.
In `identical_graph_work_can_answer_to_different_form_contracts`, two
Forms request the same PageRank task on the same graph. Only one declares
`form.return`. Both jobs succeed. The Form with the explicit return
requires additional evidence and fails its judgment. Changing the Form
changed the judgment without changing the graph work.

## What the request carries

The [program module](../src/form/program.rs) currently calls `ProgramSpec`
the GivenForm. It represents the principle through Shape, Context and Morph.
It also carries specifications, ApplicationForms and a selection.
A `GivenFormEnvelope` is a projection through a selected ApplicationForm.
These are the current Rust representations. The philosophical distinction
between PureForm and GivenForm remains open.

The [FormRequest](../src/form/service.rs) combines that program with the
caller, execution mode, default input and per-operator arguments. The
catalog comes separately. This allows two requests for the same program
to bind different graphs and have distinct run identities.

Take the [Application Server example](APPLICATION-SERVER.md#run-the-local-rest-service).
The caller has put a graph named `contacts` in the catalog and now asks
for PageRank. The URL selects the operation. The body supplies its arguments
and the Form program.

`POST /v0.3/form_eval/evaluate`

```json
{
  "user": { "username": "astra" },
  "databaseId": "demo",
  "graphName": "contacts",
  "program": { "morph": { "patterns": ["algo.pagerank", "form.return"] } }
}
```

The [REST adapter](../src/applications/services/rest.rs) turns the URL
into `facade` and `op`. [Dispatch](../src/applications/services/applications_dispatch.rs)
selects the [Form handler](../src/applications/services/form_dispatch.rs).
It [parses the program](../src/applications/form/program_gateway.rs) into
`ProgramSpec`, builds a `FormRequest` with the caller and inputs, and
obtains a FormServer from the Agent's [AppDaemon](../src/applications/services/daemon.rs).
The same [Form Catalog](FORM-CATALOG.md) supplies inspection, preparation
and execution. The Application Server shares its TaskDaemon across requests.

## Reading the preparation code

Start with [`FormServer::prepare_form`](../src/form/preparation.rs). Both
ordinary and native Oculus requests follow these steps.

1. **Interpret and link.** [FormEvaluator](../src/form/evaluation.rs)
   invokes [FormVM](../src/form/vm.rs). [FormLinker](../src/form/link.rs)
   resolves the selection and Logic, lowers patterns to operations, adds
   implied operations and orders them by phase. The VM records the lifecycle
   up to `ReadyForEvaluation`. The evaluation includes the contract, the
   linked executable and a trace of how it was determined.
2. **Bind inputs.** `compile_graph` translates the graph name, procedures,
   operator inputs, output name and task concurrency into a typed
   `GraphProgram` when the linked operations call for a graph. A malformed
   operator mode fails before graph lookup. Preparation resolves
   `contacts` once and puts the GraphStore in the GraphProgram.
3. **Constitute execution.** `AppFrame::from_program` receives the optional
   bound instructions. GraphFrame compiles the snapshot and Shell plan into a
   [GraphExecutionIntent](../src/collections/graphframe/lazy.rs).
   For `ConstituteTask`, AppFrame moves this intent into a
   [TaskFrame](../src/collections/graphframe/task.rs) with seed and compute stages.
4. **Account for the work.** [FormRuntime](../src/form/runtime.rs) relates
   the AppFrame to the linked declarations and records the deferred
   submission. FormServer returns the PreparedForm. No job has started.

The linker orders Form operations. The [Shell pipeline](../src/shell/graph.rs)
orders calls by dependency while preserving mutation order. This path has
no separate general Form optimization pass. The Application Server also
derives features and a [service manifest](../src/applications/form/service_registry.rs)
for the response. The manifest and preparation resolve operations through the same Form Catalog. The manifest describes capabilities. Each receipt records observed calls.

### What can be inspected before execution?

| Linked work | `app_frame().graph_intent()` | `app_frame().task_frame()` | On `prepared.run()` |
| --- | --- | --- | --- |
| No graph | None | None | Form judgment |
| Graph determination only | Bound intent | None | Form judgment |
| PageRank workflow | Task's program | Workflow | Submit once, then judge |

### Inspect the mediating moment in Rust

Run the [Contact example](../examples/form_app_frame.rs) from the workspace
root with `cargo run -p gds --example form_app_frame`. It first executes a
graph-free Form. Then it adds PageRank and checks this relationship before
submitting a job.

```rust
let prepared = server.prepare(request, catalog)?;
let frame = prepared.app_frame();
let intent = frame.graph_intent().ok_or("expected graph work")?;
let task = frame.task_frame().ok_or("expected a TaskFrame")?;
assert!(std::ptr::eq(intent, task.program()));
let print = prepared.run()?;
```

The two references point to the same intent. The [snapshot test](../src/form/tests.rs)
removes the catalog name between inspection and execution. The workflow
still runs against the captured store.

`PreparedForm` borrows its issuing server. Its private fields keep this
invocation's evaluation, runtime, catalog and owner together. The server
keeps the run registry for managed runs. It needs no table of pending
requests. Dropping a PreparedForm releases its work without registering a
run or submitting a job. HTTP preview does precisely that. A subsequent
evaluate request binds a fresh invocation against the then-current catalog.

## From request to return on the evaluate path

```mermaid
sequenceDiagram
    participant H as Form handler
    participant S as FormServer
    participant C as FormCatalog
    participant A as AppFrame
    participant P as PreparedForm
    participant D as TaskDaemon
    H->>S: prepare_in(request, catalog)
    S->>S: Link Form and bind inputs
    S->>C: Resolve graph name
    C-->>S: SharedGraphStore
    S->>A: from_program(bound graph)
    A->>A: Determine intent and constitute task
    A-->>S: AppFrame
    S->>P: Keep evaluation and runtime together
    S-->>H: PreparedForm
    H->>P: run()
    P->>S: run_prepared
    S->>A: Take inspected task via FormRuntime
    A-->>S: TaskFrame
    S->>S: Validate job and activate run
    S->>D: Run graph job
    D-->>S: TaskJobReceipt
    S->>C: Publish named graph on success
    S->>S: Relate evidence to declarations
    S->>S: Judge and record the Form run
    S-->>P: FormPrint
    P-->>H: FormPrint
```

[FormServer](../src/form/graph.rs) submits the job and publishes a named
graph on success. TaskDaemon runs the [graph stages](../src/collections/graphframe/stages.rs).
The server records the receipt against the original declarations, even
when the Shell ran the calls in a different order. When several declarations
share a task, each keeps its own operation receipt and the run records one job.

[`FormServer::finish`](../src/form/service.rs) calls
[Form Judgment](../src/form/judgment.rs) to assess operators and derive
the return contract when the Form declares `form.return`. Today the
[contract and disposition rules](../src/form/server.rs) and `finish`
also participate in determining the result. The handler exposes the
result under `data.proof.programForm`. Read `task_job_receipt.state` and
`run_report.returnJudgment` together.

The [Subject–Object Pipeline proposal](SUBJECT-OBJECT-PIPELINE.md) examines
how a single Form can account for Analytic and Synthetic calls, including
the work completed before a later call failed.

The [Form Catalog](FORM-CATALOG.md) traces the names in Config
to Component bindings, describes the AppFrame execution boundary and
proposes consolidating result determination in Form Judgment.

## One program, two judgments

Repeat the request above, adding only `"outputGraphName": "ranked-contacts"`
to the body. With the [default evidence provider](../src/form/evidence.rs)
the two evaluations have the same linked Form ID and distinct run IDs.

| Requested return | Task receipt | Catalog publication | Form disposition |
| --- | --- | --- | --- |
| In memory | `succeeded` | None requested | `succeeded` |
| Named graph | `succeeded` | `ranked-contacts` | `return_contract_failed` |

The named return requires both a `graph_catalog_entry` and a
`dataset_artifact`. The server supplies the first through its catalog
write. The default provider supplies no artifact reference. The
[return judgment](../Doctrine/REFERENCES/form/return-judgment.md) preserves
both facts. PageRank succeeded and the Form still lacks required evidence.

This is the point of the Root Stack Frame analogy. The request that gave
the work its direction also determines what counts as its completion.

**Layer and target.** Kernel control flow at the Agent boundary, reviewed
for conceptual validity. The job ledger lets us check empirical adequacy
against the calls that ran. Tracing each call to its declaration supports reflexive
consistency. Judging the receipt against the request provides dialectical
mediation when execution succeeds but the return falls short.
