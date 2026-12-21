# The Form Catalog and the application it binds

**Live providers and saved JSON snapshots · Kernel at the Agent boundary · 21 December 2026**

The target is conceptual validity. When someone asks which Model a Form
used, the answer should be the same in preparation, execution and judgment.
The [current control flow](FORM-SERVER-CONTROL-FLOW.md) establishes much of
this for a graph. The proposal extends that property to the Components and
Objects of a [Subject–Object Pipeline](SUBJECT-OBJECT-PIPELINE.md).

## What runs today

The [Dashboard](../../model/dashboard/README.md#form-catalog) presents one
searchable list from [FormCatalog::snapshot](../src/form/catalog.rs).
The [Application Server](APPLICATION-SERVER.md) accepts `form_eval.catalog`
over TSJSON and `POST /v0.3/form_eval/catalog` over REST with the usual
user and database. It returns version 1, `datasetSource` and a single `entries` array. No
program or graph name is required. No AppFrame or job is created.

| Entry type | What the reader can inspect |
| --- | --- |
| Operation | Canonical Shell name, Form operator, modes and optional intension. An algorithm also provides Config defaults if its parser accepts empty settings. |
| Component | The Frame, declared Object Frame schemas, open columns, optional tables and any index for dynamic tables. These describe definitions independently of saved instances. |
| Graph | Graph names and sizes from the request's graph catalog. |
| Dataset | Name, format, declared column count and file status from an open or saved Collections catalog. Rows and paths stay with Collections. |
| Recipe | Training pipeline names and types in the user's shared GML catalog. |
| Model | Trained Model names and families in the user's shared GML store. |

The Dashboard distinguishes entries by type and name. A Component named
`model` and a graph named `model` can coexist. The Shell manual contributes
explanations. When disconnected, the Dashboard explicitly labels its
recording and shows only the recorded Shell operations.

## Lifetime of the Agent's catalog

An [ApplicationServer](../src/applications/services/applications_dispatch.rs)
creates an [AppDaemon](../src/applications/services/daemon.rs) on first use
of a username. The Agent keeps its providers as requests come and go.
Selecting a database gives the caller a cheap **FormCatalog** handle.
Inspection builds a **FormCatalogSnapshot** from those providers on demand.
Each invocation still gets a fresh FormServer, PreparedForm and AppFrame.

```mermaid
flowchart TD
    H["ApplicationServer"] -->|username| A["AppDaemon"]
    H --> T["TaskDaemon · server session"]
    A --> G["GraphDaemon"]
    A --> M["GML recipes and trained Models"]
    A --> D["Collections · open or saved Dataset manifests"]
    G -->|database and request role| C["FormCatalog"]
    M --> C
    D -->|database| C
    S["Shell operations and Frame schemas"] --> C
    C -->|catalog| W["Dashboard · read only"]
    C -->|saveCatalog · owner view| R["form-catalog.json"]
    R -->|savedCatalog| W
    C -->|bind inputs| P["FormServer · prepare_in"]
    P --> F["AppFrame · bound GraphStore and execution intent"]
    F -->|TaskFrame via FormServer| T
    C -->|GML stores| E["Shell"]
    T --> E
    E -->|successful named graph return via FormServer| C
```

| Provider | Scope and behavior |
| --- | --- |
| Shell and Frame Components | The [Form Catalog](../src/form/catalog.rs) resolves operator spellings against the Shell registry. Dataset drivers supply the nine [Frame declarations](../src/collections/dataset/core/catalog.rs). |
| GraphDaemon | Each Agent selects GraphStores by database. Administrative graph access is evaluated for each request. The same graph handle serves graph maintenance, direct algorithms and Form preparation. |
| [GML](../src/procedures/pipelines/catalog.rs) | The Agent shares recipes and trained Models across its databases. The procedure facade, Shell and inspection use the same two stores. Model and recipe names still resolve at execution time. |
| Collections | The existing user and database manifest is shared within a process. Form inspection can read the saved manifest before Collections opens it. It neither loads rows nor creates directories. |
| TaskDaemon | The host shares one job table across the local session. The Jobs monitor can see every Agent's jobs. |

A Rust host can use the same providers as the Dashboard and the Shell.

```rust
let agent = host.agent("astra");
let catalog = agent.catalog(&DatabaseId::new("demo"));
let definitions = catalog.snapshot();
let server = agent.form_server();
let prepared = server.prepare_in(request, catalog)?;
let print = prepared.run()?;
```

The [Form tests](../src/form/tests.rs) replace a graph name after preparation.
The inspected task keeps the original GraphStore and a fresh preparation
sees its replacement. A separate test creates a recipe through
`catalog.pipelines()`, trains a Model in one Form and predicts in another.
The other Agent has neither the recipe nor the Model.

This is a trusted local protocol. A caller supplies its username and
administrative flag. Authentication of individual Agents, durable Form
revisions and private job tables remain open. Native `FormServer::prepare`
and one-shot TSJSON calls retain their original process stores for compatibility.
Use a shared ApplicationServer for session work.

## JSON snapshots and live resources

The Catalog answers two questions. What did this Agent see when it saved
the record? What can the Kernel supply now? A graph can disappear on
restart while a Dataset in the same record still has a readable table.
Keeping both views lets a human inspect that difference before running a Form.

| Operation | Effect |
| --- | --- |
| `form_eval.catalog` | Inspect current providers. No writes and no job. |
| `form_eval.saveCatalog` | Capture the ordinary owner's current view, even for an administrative request. Replace this user and database's last JSON snapshot. |
| `form_eval.savedCatalog` | Read the saved record. A successful response with `record: null` means no snapshot exists. An unreadable record produces a separate error. |

Use the [Application Server's Bash helper](APPLICATION-SERVER.md#run-the-local-rest-service)
with the username and database configured for the Workbench. The example
uses the Dashboard defaults. The save command replaces the last snapshot.

```bash
scope='{"user":{"username":"contact-demo"},"databaseId":"contact-demo"}'
organon_request form_eval/saveCatalog "$scope"
organon_request form_eval/savedCatalog "$scope"
organon_request form_eval/catalog "$scope"
```

Open **Last snapshot** on the [Dashboard](../../model/dashboard/README.md#form-catalog).
Both save and read return `data.record` with `username`, `databaseId`, the UTC
`savedAt` time and the versioned `catalog`. The [record writer](../src/form/catalog/record.rs)
writes a temporary file beside its destination, syncs it and renames it
to `$GDS_COLLECTIONS_ROOT/<username>/<databaseId>/form-catalog.json`.
Set `GDS_COLLECTIONS_ROOT` to a durable directory before starting the
Kernel to keep records beyond the lifetime of the default temporary
directory `$TMPDIR/gds-collections-root`. Use the same root after restart.

The saved record describes all six entry types. It contains no Dataset
rows, graph payloads, executable recipes, trained weights or jobs.
The providers are sampled in sequence. Each save replaces one observation,
without keeping a revision history. A read checks the scope and schema
version and never registers entries for execution. The live Catalog
continues to consult its providers even if a record is damaged.

### Dataset discovery after restart

Collections owns a separate `catalog.json` beside the Form record. The
[Dataset provider](../src/collections/dataset/core/catalog.rs) reports
`datasetSource` in each live snapshot.

| Source | Meaning |
| --- | --- |
| `open` | Collections has a live catalog handle for this scope. It takes precedence. |
| `saved` | Inspection read the existing Collections manifest without opening a writable handle. Refresh reads it again. |
| `absent` | No saved manifest was found. |
| `unavailable` | Inspection could not read or validate the manifest. Other providers remain visible. Repair the file and refresh. |
| `unconfigured` | No discovery root is available for this scope. |

For automatic discovery and snapshot storage use ASCII letters, digits,
underscores and hyphens in both scope names. Older Collections paths can
map distinct names to one directory. For a name requiring that conversion,
the live Catalog waits for Collections to open the handle. Saving a snapshot
fails if inspection reports `unavailable` or `unconfigured`, preserving
the last record.

Each Dataset's `fileStatus` distinguishes a regular file (`present`), an
absent file (`missing`) and a path the inspector cannot confirm (`unchecked`).
These are observations at inspection time. Explicit `collections.datasetLoad`
reads the rows and establishes that the table can be opened. The [restart
tests](../src/applications/services/applications_dispatch.rs) cover both
paths, including a missing file, a damaged manifest and a successful retry.

The remaining sections describe further design work. Saved GivenForms,
individual Dataset stages and run history have no Form Catalog entries yet.

## Config → Catalog → Component

Config expresses a choice. The Catalog gives names in that choice a
determinate meaning. The Component supplies the operation and declares
what its arguments mean. This works in both directions. A Form author
can discover valid choices from the Component's catalog contribution.
Preparation can turn a chosen configuration into a bound application.

The [algorithm Config convention](../src/config/README.md) already gives
each algorithm responsibility for parsing, defaulting and validating its
settings. Keep that responsibility local. A valid name in Config can still
denote a missing Object, or one of the wrong type. That is where catalog
resolution adds something a Config check alone cannot establish.

Consider the same configuration field, `modelName = "groups"`, in two
[Shell calls](../src/shell/plan.rs).

| Component | Meaning of the name | What preparation should bind |
| --- | --- | --- |
| `node_classification.train` | Model to produce | A scoped output with this call as its producer |
| `node_classification.predict` | Model to consume | That producer's output or a compatible existing Model revision |

The Component declares whether the name is an input or an output.
The Catalog can then resolve an external reference. The composition of
calls determines whether a local producer supplies the value instead.
Ordinary arguments such as a numeric threshold stay in Config. No Model
is published merely because its name occurs in Config.

Today [PipelineGraph](../src/shell/graph.rs) already recognizes this
dependency for explicit Model names. One useful test concerns an omitted
`modelName`. [Node classification training](../src/procedures/pipelines/pipeline_applications.rs)
falls back to the recipe name, while the dependency graph looks for
`modelName`. Apply the Component's defaults once before deriving the
catalog references and the graph of calls.

## One catalog system, contributions from each Component

FormServer governs the names a GivenForm can use. Each Component knows
what those names can denote and how to recover the corresponding Objects.
**Cataloging is a responsibility of every participating Component.**
A Component contributes to one Form environment even when other clients
use the Component independently of FormServer.

| Module | Responsibility | Example |
| --- | --- | --- |
| Component `component.rs` | Define operations and domain behavior | A Feature proposes steps. |
| Component `frames.rs` | Define and check saved Object Frames | Feature records admission, dependencies, marks and grounds. |
| Component `catalog.rs` **proposed** | Describe what can be named, locate it and check which uses it supports | A saved Feature can supply evidence of refusal. Only a recoverable expression can supply computation. |
| Frame `api.rs` | Define the public operations over its Components | [BaseFrame](../src/collections/dataset/base_frame/api.rs) presents Node, Link and Path together through GQL. |
| `form/catalog.rs` | Resolve operators and graphs and supply the Shell stores. Add durable revisions later. | Resolve a named Plan within the caller's environment to a particular saved stage. |

All [nine Dataset Components](FRAME-SCHEMA-MAP.md) already pair
`component.rs` with `frames.rs`. Add `catalog.rs` alongside them as each
gets a consumer. BaseFrame, MetaFrame and LogicFrame retain their respective
groups of three. A single Shell operation such as `analytics.gql` can employ
all three BaseFrame Components. Registering Node as a source of Objects
does not automatically make Node a callable Shell procedure.

Each local adapter should be usable without constructing a FormServer.
The Form layer assembles these contributions. [ConceptDriver](../src/collections/dataset/core/frame.rs)
continues to check saved representations, [FrameFolder](../src/collections/dataset/core/folder.rs)
continues to manage stages, and Shell continues to apply procedures. A
catalog lookup should never run a workflow as a side effect.

## What a name means

The proposed common operations are **publish**, **describe**, **resolve**
and **bind**. Publish records a revision after the owner has saved and
checked its target. Describe reports its origin and supported uses. Resolve
selects a specific revision in scope. Bind asks the owner for the typed
input or operation required by this application. Report a missing,
ambiguous, incompatible or unavailable target at that step.

A durable entry needs a scope, kind, public name, revision, owning provider
and a reference the provider can reopen. Record dependencies on specific
revisions and the source stage or producing run when applicable. The Form
Catalog keeps this index across requests and process restarts. The owner
keeps its native payload. A public name can advance to a new revision.
Prepared work and prior judgments retain the revision they used.

| What a Form can name | Which authority supplies it today | What a durable entry can promise |
| --- | --- | --- |
| ApplicationForm or reusable Form | [ProgramSpec and ApplicationFormRegistry](../src/form/program.rs) select definitions within a Program | Reopen a versioned definition and identify the linked result separately. |
| Procedure | [ShellComponent](../src/shell/component.rs) exposes algorithms, GML and Analytics | Identify the canonical operation and compatible API revision. Check the installed implementation when binding. |
| Pipeline | [Shell](../src/shell/graph.rs) composes calls. [GML](../src/projection/eval/pipeline/pipeline_catalog.rs) catalogs training recipes in memory with an IR snapshot. | Distinguish a reusable composition from a training recipe. Verify reconstruction before promising either can run again. |
| Graph or Dataset | [GraphCatalog](../src/types/catalog/mod.rs) supplies a live store. [DatasetCatalog](../src/collections/dataset/core/catalog.rs) can reopen a disk manifest. | Identify the snapshot or saved source. A live graph handle alone expires with its process. |
| MetaFrame Model, Feature or Plan | [FrameFolder](../src/collections/dataset/core/folder.rs) saves the three together in a stage. | Inspect each individually. Restore executable work only when the stage contains the necessary definitions and expressions. |
| Trained GML Model | [PipelineModelStore](../src/procedures/pipelines/pipeline_applications.rs) holds trained objects in memory. [ModelPersister](../src/procedures/pipelines/model_persister.rs) reports disk persistence as unwired. | Identify the owner, family, training inputs and producing run. Prediction after restart requires a working model save and load path. |

In particular, an SML Model can govern which Features a Plan admits.
A trained classifier can supply predictions. Both deserve names, with
distinct types and operations. Likewise, a Form's `ProgramFeature` and a
MetaFrame Feature have different roles. A durable catalog should preserve
these distinctions even when the author gives two entries the same name.

[HTTP dispatch](../src/applications/services/form_dispatch.rs) constructs a
FormServer per request. The AppDaemon supplies the shared providers.
A durable index would extend their lifetime beyond the process. Keep the
[run registry](../src/form/server.rs) responsible for lifecycle and control.
Persist historical references to the definition, link, bindings, job and
judgment as described in the [management plan](FORM-SERVER-OPERATIONAL-MANAGEMENT-PLAN.md#canonical-managed-objects).
A historical report can outlive the ability to rerun the job.

## One final specification per application

**Preparation fixes the work. Execution supplies observations. Form
Judgment determines what the observations establish.** FormServer hosts
these activities and records the result.

```mermaid
flowchart TD
    C["Form Catalog · scoped revisions"] --> P["Form Preparation"]
    R["FormRequest"] --> P
    P -->|execution specification| G
    P -->|declarations, bindings and return requirements| J
    subgraph A["AppFrame · one application"]
        G["GraphFrame determines execution intent"] --> T["TaskFrame carries that intent"]
        T --> B["Begin · submit once"]
        B --> S["TaskDaemon · Shell applies bound calls"]
        S --> E["End · return job outcome and observations"]
    end
    E --> J["Form Judgment"]
    J --> F["FormServer records the result and grounds"]
```

The diagram shows the proposed task-backed path. The final specification
is the agreement reached at the end of preparation. Its executive part is
visible in AppFrame. Its correspondence to declarations and the Form's
requirements remains with PreparedForm. Two Forms can require different
evidence for identical work. A graph-only application retains its intent.
A Form without graph work needs neither graph nor task.

**Begin and End describe the dynamic extent of the task.** Preparation
already constitutes the TaskFrame so the caller can inspect it. Dropping
that preparation starts nothing. Run submits the inspected task once.
After Begin, success, failure and cancellation must all return an account
of the attempt. End closes the work even if Form Judgment subsequently
finds the evidence insufficient.

### What the code already guarantees and what remains open

- [Preparation](../src/form/preparation.rs) resolves the graph.
  [AppFrame](../src/form/frame.rs) compiles the intent from the bound store. TaskFrame owns that same intent. Today
  [FormRuntime](../src/form/runtime.rs) takes the task out for submission.
  [FormServer](../src/form/graph.rs) creates the Shell for the job and
  [the compute stage](../src/collections/graphframe/stages.rs) invokes it.
  The Begin and End boundary is currently spread across these modules.
- [PipelineGraph](../src/shell/graph.rs) can prepare an inline SML Model
  and order a training call before prediction. External GML Models and
  recipes still depend on [runtime lookups](../src/shell/evaluator.rs).
  For an existing Model, bind a revision during preparation. For one
  created in this job, bind the producer's call index and output type.
  The value only becomes available if that producer succeeds. An explicit
  `modelUser` denotes an external lookup even if a local name matches.
- [Form Judgment](../src/form/judgment.rs) currently judges operators and
  derives the return contract. [Contract and disposition rules](../src/form/server.rs)
  and [FormServer::finish](../src/form/service.rs) also participate in the
  verdict. Consolidate the decision in `form/judgment.rs`. FormServer
  collects evidence, invokes judgment and records its decision. Derive
  the verdict and terminal disposition together so a failed task cannot
  be mistaken for success when there are no failed call records.
- Preserve each operation's link to its call index through return. The
  [linked Form ID](../src/form/link.rs) does not identify the chosen graph,
  Model revision or call inputs. Keep those bindings with the run. A
  later catalog edit must never reinterpret historical evidence.

## Proposed next experiment with saved MetaFrame Plans

Start with one **read-only lookup** through `form/catalog.rs` and
`dataset/plan/catalog.rs`. Use a saved MetaFrame stage as the source,
with `model/catalog.rs` and `feature/catalog.rs` describing its dependencies.
Use Form preparation's preview as the first consumer. Test the lookup
against two saved Plans, one restorable and one with a raw expression.

1. Use a fixture with a named Plan from a committed stage. In a fresh
   process, reopen the index under the same scope and resolve its Model
   and Features from that exact stage. Check a different scope cannot
   resolve private entries.
2. Show the Plan's dependencies and the grounds for any refused Feature.
   A raw-expression Plan remains inspectable. Refuse a request to restore
   it with the recorded reason. Verify the supported Plan can run on new
   data through the existing restoration path.

### Follow-up checks once publication and execution are wired in

1. Advance the public name after preparation. The prepared application
   keeps its original revision or reports that it is unavailable. A fresh
   preparation can select the new one. Preview and Drop submit no jobs.
2. Compare the declaration, bound call and ledger observation in a run.
   Keep the job outcome and Form verdict independently inspectable. A
   human reviewer can then decide whether the evidence warrants reuse.

This checks empirical adequacy by reopening real data, reflexive consistency
by tracing bindings, and dialectical mediation by retaining the grounds for
a refusal alongside the work that succeeded. The backing store for the
shared index and the format for trained GML Models remain open decisions.
