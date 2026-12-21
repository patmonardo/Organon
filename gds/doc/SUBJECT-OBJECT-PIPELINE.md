# One Pipeline, two sides

**Design proposal · 21 December 2026**

At the Kernel and Agent boundary, the aim is conceptual validity in
composition and a return that a human investigator can examine. The current execution
path is documented in [FormServer control flow](FORM-SERVER-CONTROL-FLOW.md).

## What did the AppFrame accomplish for this Form?

A Form asks for work and states what would count as its fulfillment.
A **Procedure** is an operation a Component offers. A **Pipeline** is the
composition of bound calls for one intention, including the Objects they
depend on and the evidence they owe on return. These are proposed meanings
for the common platform. Existing GML recipes retain their own meaning.

The **Objective / Synthetic** side produces or changes Objects. GDS and
GML supply the GraphStore, property and trained Model machinery.
The **Subjective / Analytic** side makes Objects available for inquiry.
Oculus supplies Frame operations through which the investigator can select,
measure and judge. A Pipeline can exercise either power alone or both.

Consider a proposed investigation. After classification, which predictions
warrant further review? An investigator selects predictions, examines
evidence for each, then authorizes a revised training population. The
second training run should be able to identify exactly which selection
and whose decision changed its input.

```mermaid
flowchart LR
    O["Objective · produce predictions"] -->|identified predictions| A["Analytic · examine evidence"]
    A -->|proposed selection and grounds| H["Investigator · accept, revise or decline"]
    H -->|accepted selection| S["Synthetic · construct a training population"]
    S -->|identified population| O
```

The investigator can decline the revision. If accepted, the return from
one Form could become an input to a later Form. This would keep each
job's dependency graph acyclic. Running two calls in the same job alone
establishes no transfer of evidence between them.

## What exists today

| Question | Current authority |
| --- | --- |
| What did the author ask for? | [FormLinker](../src/form/link.rs) translates patterns into VM operations. [Form preparation](../src/form/preparation.rs) binds graph procedures and settings. |
| What can run? | [ShellComponent](../src/shell/component.rs) resolves algorithms and pipeline operations. [PipelineGraph](../src/shell/graph.rs) orders calls against named dependencies and graph mutations. |
| What is the commitment? | [AppFrame](../src/form/frame.rs) holds the GraphExecutionIntent directly or in a [TaskFrame](../src/collections/graphframe/task.rs) with an objective, stages and return contract. |
| What happened? | [Graph stages](../src/collections/graphframe/stages.rs) report the Component plan. [ShellEvaluator](../src/shell/evaluator.rs) reports outcomes. TaskDaemon preserves the [ledger](../src/task/ledger.rs). |
| What did it establish? | [FormServer](../src/form/service.rs) brings the receipt and evidence to [Form Judgment](../src/form/judgment.rs). The investigator decides what the evidence warrants. |

Shell distinguishes **kind** from **intension**. Its GML train and predict
operations are Synthetic. Analytics operations are Analytic. An ordinary
Algorithm has no declared intension. A call's mode, such as stream or
mutate, is a separate fact. The graph compute stage currently labels any
plan with a Pipeline Component as MachineLearning. That stage label cannot
describe the individual calls.

There is already one execution mechanism. A mutation can replace the
GraphStore seen by later calls. A graph-backed GQL workflow can read the
current topology. A Dataset artifact can supply another analysis, and a
named trained model can supply prediction. The [Oculus examples](OCULUS-CONTROL-FLOW.md)
show several of these connections. The proposed handoff from an analytical
selection to a GML training population still needs an explicit definition
of identity, schema, scope and authorization.

## Let the return follow the work

```mermaid
sequenceDiagram
    participant F as FormServer
    participant A as AppFrame
    participant T as TaskDaemon
    participant S as Shell
    participant J as Form Judgment
    F->>A: Determine graph work during preparation
    A-->>F: TaskFrame carrying execution intent
    F->>T: Submit that task on Run
    T->>S: Graph compute stage executes the bound plan
    S-->>T: Call observations and any successful ShellRun
    T-->>F: Job receipt including ledger
    F->>F: Relate each outcome to the originating declaration
    F->>J: Submit evidence and Form requirements
    J-->>F: Return decision and grounds
```

For a task-backed Form, Shell can give FormServer an account of the work
through the existing receipt. AppFrame stays executory. TaskFrame needs
no Component catalog. Shell needs no copy of the Form's judgment rules.

Today [preview](../src/applications/services/form_dispatch.rs) and the
ledger use the same Component plan. The plan includes declaration index,
name, mode, intension and prerequisites. The [Form receipt](../src/form/runtime.rs)
sorts call observations by index and selects Pipeline outputs by looking up
the Component name again. [Operator judgment](../src/form/judgment.rs) pairs
runnable operations and receipt calls by position. These are the places to
strengthen the correspondence.

### Proposed rule for a bound call

**Resolve once during preparation. Preserve the binding through judgment.**
A later consumer should be able to answer all four questions from the
binding and observations already made.

| Question | Evidence to preserve |
| --- | --- |
| Which declaration? | Original spelling, source Feature when available, VM operation sequence and corresponding Shell call index |
| What was bound? | Canonical Component, kind, optional intension, mode, prerequisites and references to inputs |
| What happened? | Run and job identity, call index, outcome and available output or effect references |
| Was the request fulfilled? | Form judgment, including missing evidence and the grounds for any refusal |

Use the call index within the job, never the Component name alone. Preserve
execution order separately. A dependency can make the second declaration
execute first. A missing observation is unknown work until accounted for.
A completed call can report an analytical refusal. A completed job can
still leave the Form unsatisfied. A declared output is not evidence of
publication.

The first implementation should reuse FormLinkBinding, the prepared
Component plan and Task observations. Whether their correspondence needs
a new stored type remains open. Preserve the distinction between graph-only
intent, a Form with no graph work and an unresolved request for execution.

## A compile toolchain for one Pipeline

These are proposed responsibilities within preparation. They do not
require four new services.

| Step | Question to settle before Run |
| --- | --- |
| Declare | Which domain owns this Procedure? What types, modes, effects and evidence does it offer? |
| Resolve | Which registered Procedure does this spelling denote? Does a legacy alias resolve to the same definition? |
| Bind | Which graph view, Model or Dataset artifact supplies each input? Which inputs must come from earlier calls? |
| Compose | Can the calls run in an order that preserves prerequisites and the graph version each call must see? |

Keep GraphStore property types and Dataset Frame schemas in their owning
domains. Where a value crosses the boundary, require an explicit conversion.
For example, turning selected rows into a training population requires
a mapping to node identities in a particular graph snapshot. Matching
column names or row positions cannot establish that correspondence.

### One declaration of each capability

The [Form Catalog](FORM-CATALOG.md) describes how each Component's
`catalog.rs` participates in `form/catalog.rs` and how a name in Config
acquires its meaning during preparation.

The owning domain defines its operations. Shell makes them discoverable
and executable. Form interprets which operation a declaration requests.
The application manifest, Dashboard and manual should describe those
same resolutions. Graph, Dataset, recipe and trained Model catalogs still
own their respective resources. Run registries and job ledgers retain
history. None of those stores needs to enumerate callable procedures.

The [service manifest](../src/applications/form/service_registry.rs) and
Form preparation now use the same catalog resolver. The manifest lists
distinct Components in declaration order. The receipt records individual
calls and their outcomes in a particular job.

| Form patterns | Expected result |
| --- | --- |
| `algo.pagerank`, `algo.wcc` | The Shell manifest lists both operations. Inspect the receipt to establish which calls ran. |
| `algo.wcc`, `shell.node_classification.trian` | The unknown Shell operation is refused before a job starts. The diagnostic names the misspelled operator. |

## A first check without a runtime redesign

Run from the repository root.

```sh
cargo test --locked -p gds --lib one_form_accounts_for_analytic_synthetic_and_algorithm_calls
```

The [Form test](../src/form/tests.rs) compares the prepared plan with a
partially failed job and the Form's judgment. The absent model is deliberate.

| Declaration | Intension | Outcome |
| --- | --- | --- |
| `shell.analytics.gql` | Analytic | Completed |
| `shell.node_classification.predict` | Synthetic | Failed |
| `algo.wcc` | Unspecified | Skipped |

The first call's completion survives in the ledger even though the failed
job has no successful ShellRun to return. The Form identifies the failed
operator and the skipped one. This checks accountability across both sides.
It makes no claim that prediction consumed the GQL result.

The next small change would be to preserve the operation-to-call mapping
during preparation and compare it with preview, the service manifest and
the receipt. Verify aliases, reordered calls, missing observations and
the two cases above when extending resolution.
The wider DSL, storage and Dashboard designs can proceed independently.
