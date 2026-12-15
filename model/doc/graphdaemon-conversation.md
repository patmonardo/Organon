# The Organon Dashboard · AppFrame first, AppDaemon later

**Design proposal for the Agent and Kernel.** The target is conceptual validity.
A person and an Agent should be able to ask the same question, inspect the
same evidence and tell exactly what the Kernel has established.

## Review decision

Give the Agent **one application conversation**. Start by extracting
**AppFrame**, the controller of one application run, inside the existing
Form Server. **AppDaemon (AppD)** is the proposed service that could later
keep that conversation alive across runs. There is no AppD today.

In the proposed root triad `GraphFrame : TaskFrame :: AppFrame`,
AppFrame coordinates the graph a Form works on and the task that runs
against it. A reusable AppFrame could eventually be stored as a Form in
FormDB. Each invocation would still have its own VM lifecycle and run ID.

The first change would be internal to the Kernel. Keep the Form Server
entry points and the working Jobs monitor during the extraction. Once AppD
can serve the same observations, the Agent and the Dashboard can address
AppD exclusively. GraphDaemon and TaskDaemon would remain identifiable
sources of answers without becoming separate clients the Agent must manage.

## Where the controller already exists in parts

The concrete handoff is `ReadyForEvaluation`. The [Form VM](../../gds/src/form/vm.rs)
has linked the program, projected the Given Forms, articulated the Features
and prepared the operations. The [evaluator](../../gds/src/form/evaluation.rs)
returns the executable, contract and lifecycle. At this point a Form is
ready. No job has been admitted.

| Current responsibility | Proposed placement |
| --- | --- |
| [FormServer::run and run_in_session](../../gds/src/form/service.rs) accept input, select the session and coordinate execution. | Keep the public methods, session, catalog access, run registry and evidence provider on the server. Delegate the sequence of work for one run to AppFrame. |
| [FormVmLifecycle](../../gds/src/form/vm.rs) validates transitions and records evidence. | Keep the transition rules and the one existing run ID. AppFrame supplies observations and requests transitions on that lifecycle. |
| [prepare_linked_form and plan_form](../../gds/src/form/runtime.rs) turn linked operations into a graph plan, TaskFrame and evidence expectation. | AppFrame coordinates the existing preparation functions. GraphFrame still determines the graph work. TaskFrame still specifies the objective, workflow and required return. |
| [FormServer::run_graph](../../gds/src/form/graph.rs) submits a TaskFrame and publishes a named graph on job success. | Share this execution path between AppFrame and direct GraphFrame callers. Preserve the current publication rule and its timing during extraction. |
| [Operator judgment](../../gds/src/form/judgment.rs), evidence collection and return judgment complete the run. | AppFrame brings the receipt and evidence back to the existing judgment functions, completes the lifecycle and returns the record to the server. |

The controller's responsibility is **ordering and correlation**. The VM
defines which transitions are legal. TaskDaemon supervises each job.
The Form's contract determines whether the evidence suffices. AppFrame
must keep those decisions together without duplicating any of them.

### First review before moving code

Trace one Form with a graph operation through the existing server. Then
compare the same run after extraction. Preserve the order of operation
receipts, the connection between Form run and job, the published graph,
the return judgment and the final report. Compare identities within each
run, since a fresh run receives a fresh ID.

Check three cases that expose the boundary.

- An evaluation that ends at readiness produces no job.
- A successful Shell job can still leave the Form's evidence requirement
  unsatisfied. Keep both outcomes visible.
- A cancellation or error after active registration must leave an
  inspectable disposition. Review the early error returns in
  `FormServer::run` before assuming that every path closes its active run.

### When AppDaemon earns its place

One AppFrame can finish while the Agent still has questions about its
return. That is the reason to introduce a longer-lived service. Today the
[TSJSON session](../../gds/src/bin/tsjson_cli.rs) retains a TaskDaemon and
[Form evaluation](../../gds/src/applications/services/tsjson_napi.rs) creates
a fresh Form Server for each call. The shared job table alone cannot answer
a later question about a prior Form's return judgment.

First test whether a session that retains the Form Server can answer that
follow-up. AppD could be the service role of that server. Its name alone
does not require another process, a second registry or a second controller.
The architectural test is whether the Agent can ask “Why did this job fail?”
and then “Which graph did it use?” through one application interface.

## A future conversation through AppD

Start with the [TaskFrame lesson](../../gds/examples/support/taskframe.rs).
It constructs a graph with three Nodes and two Links.

```text
seed ──seed-review──▶ review ──review-return──▶ return
```

Imagine the Dashboard has this projection open. These are proposed exchanges,
with illustrative identifiers. The Agent addresses AppD throughout.
The source in parentheses identifies the authority behind each response.

| Speaker | Turn |
| --- | --- |
| Agent | What am I looking at? |
| AppD (GraphDaemon) | The graph is `taskframe-chain`, snapshot `lesson`, version 0. It has three Nodes and two Links. |
| Agent | Can I reach `return` from `seed`? |
| AppD (GraphDaemon) | I can check by traversing outgoing Links from `seed` on this snapshot. The proposed return is a path in the original Node identities. |
| Agent | Run that plan. |
| AppD (Form Server) | I accepted the plan as run `R1`. TaskDaemon admitted job `J1`. |
| AppD (TaskDaemon) | GraphFrame has completed its seed stage. The Shell is running breadth-first search. |
| AppD (TaskDaemon) | Job `J1` succeeded. One Shell call completed. |
| AppD (GraphDaemon) | Yes. The returned path is `seed → review → return`. It takes two hops. |
| Agent | How do you know? |
| AppD (GraphDaemon) | Here is the path in the traversal result, the mapping back to the Dataset, the graph snapshot and the receipt for `J1`. |
| Agent | Does that still hold on the current graph? |
| AppD (GraphDaemon) | The catalog now points to version 1. The earlier answer still describes version 0. I can check the new version separately. |

The last question is the important one. **“What happened?” belongs to
TaskDaemon. “What does that establish about this graph?” belongs to
GraphDaemon.** The Admin Panel should let the reader travel in either
direction between a claim and its execution.

## What exists today

| Existing code | What it establishes |
| --- | --- |
| [GraphCatalog](../../gds/src/types/catalog/service.rs) and [TSJSON catalog operations](../../gds/src/applications/services/graph_store_catalog_dispatch.rs) | A scoped catalog can list named graphs and counts. A name can be rebound to a different store. |
| [GraphSnapshotIdentity](../../gds/src/types/graph_store/graph_store_loader.rs) and [GraphStoreProjection](../../gds/src/collections/dataset/base_frame/graph_source.rs) | The loader accepts a snapshot identity. The projection supplies the reversible mapping between Dataset Node IDs and numeric IDs local to the projection. |
| [Form Server](../../gds/src/form/service.rs), [planning](../../gds/src/form/runtime.rs) and [graph execution](../../gds/src/form/graph.rs) | The Form Server evaluates a Form, prepares a GraphFrame plan, runs its TaskFrame and judges the return. It owns publication of a named output graph. |
| [TaskDaemon](../../gds/src/task/daemon.rs) and [Jobs](../examples/dashboard/README.md#live-taskdaemon-jobs) | The daemon owns admission, status, stop and the ledger. The read-only snapshot exposes recent execution observations. The caller receives the result through the receipt. |
| [GraphInferenceWorker](../../gds/src/collections/graphframe/inference.rs) | Optional inference can already run on a supplied TaskDaemon. Generated text carries no execution authority. |
| [Oculus pipeline](../../gds/src/shell/oculus.rs) and [Document lesson](../../gds/fixtures/collections/dataset/dataset_oculus/README.md) | A Rust host can bind typed Oculus workflows to a Form run. TaskDaemon observes the Shell calls. Oculus returns the Concept judgments. |

GraphDaemon could offer toolchain services for both GML and Oculus. AppFrame
would select the workflow and coordinate its run. The Agent could then inspect
the job outcome, the Concept judgment and the Form return through AppD.

The [GraphFrame stages](../../gds/src/collections/graphframe/stages.rs)
already report the compiled component graph and estimated input and output
graph memory to the job ledger. The Agent and Dashboard read the same
[Model schema](../src/sdsl/task-snapshot.ts). A dependency says what the
plan requires. A call outcome says what ran. A returned graph still needs
publication before a reader can find it in the catalog.

GraphDaemon is a proposed role. The current Jobs example constructs its
projection directly and does not register it in a shared graph catalog.
Opening a new CLI process to list graphs would inspect a different session.
The first integration must share the **actual projection and daemon** with
the host doing the work. To monitor storage across jobs, that host will
need to report which graph versions it retains and which operations add,
replace or release them. Summing per-job estimates would count shared
graphs repeatedly.

## How the conversation could run

The diagram shows the proposed hosted design. AppD is the only address
outside the Kernel for this exchange. It delegates each application run
to AppFrame. The graph service resolves the subject and interprets the
witness. The job controller reports execution. Existing internal Kernel
callers can still use the Form Server directly.

```mermaid
sequenceDiagram
    participant V as Agent or Dashboard
    participant M as Model
    participant A as AppD (Form Server)
    participant C as AppFrame
    participant G as GraphDaemon
    participant T as TaskDaemon
    participant S as GraphFrame and Shell
    V->>M: Ask about a graph
    M->>A: Typed question and graph reference
    A->>C: Evaluate in the caller's session
    C->>G: Resolve the authorized projection
    alt The snapshot supplies the evidence
        G-->>C: Answer and observation
    else A traversal is needed
        G-->>C: Required evidence and pinned projection
        C->>S: Prepare GraphFrame plan and TaskFrame
        S-->>C: Plan and expected return
        C-->>A: Proposal
        A-->>M: Proposal with plan reference
        M->>A: Submit the authorized proposal
        A->>C: Resume the approved work
        C->>T: Submit TaskFrame once
        T-->>C: Job identity
        C-->>A: Run and job references
        A-->>M: Admission with both references
        T->>S: Evaluate
        S-->>T: Stage and call observations
        T-->>A: Ledger observations
        A-->>M: Jobs view
        S-->>T: Output or failure
        T-->>C: Terminal receipt
        C->>C: Apply Form return judgment
        C->>G: Interpret the judged evidence on the pinned graph
        G-->>C: Claim or unresolved condition
    end
    C-->>A: Return with evidence
    A-->>M: Reply with scope and origin
    M-->>V: Agent context or human view
```

An early admission reply and a resumable proposal are later work. Today
`FormServer::run_graph` waits for the receipt. The first extraction can
preserve that behavior and attach the job reference on return.

## One typed conversation

A conversation consists of related questions and answers. Text, a form
selection and an Agent policy can all produce the same typed question.
The following is a proposed SDSL vocabulary. No new endpoint has been
implemented.

| Intent | Meaning | Execution |
| --- | --- | --- |
| `inspect` | Which graph, schema and counts are visible in this scope? | Read the catalog and selected snapshot. |
| `ask` | Does a specified relation hold, for example directed reachability? | Return supported evidence, a proposed plan or a specific unresolved condition. |
| `explain` | Which observations and inference justify this answer? | Follow saved references. Never silently rerun work. |
| `submit` | Carry out a specific permitted proposal. | The Form Server rechecks scope and snapshot, then submits once to TaskDaemon. |
| `recheck` | Does a prior answer hold on another snapshot? | Open a linked turn with a new graph reference. Preserve the earlier answer. |

For example, the Agent can express the second turn without generating a
Shell command.

```json
{
  "conversationId": "C1",
  "turnId": "T2",
  "inReplyTo": "T1",
  "intent": "ask",
  "graphRef": "G1",
  "question": {
    "kind": "reachable",
    "from": "seed",
    "to": "return",
    "direction": "outgoing"
  }
}
```

The Kernel resolves `G1` in the authorized session. If the projection or
Node mapping is missing, ask for the missing identity or return an unresolved
condition. If the evaluator cannot honor a selected view, refuse that view.
Running over the whole store could change the answer.

The first reply tells the Agent what it can do next.

| Reply kind | Required information | Next step |
| --- | --- | --- |
| `answer` | Claim, scope and evidence | Explain the claim or ask a follow-up. |
| `proposal` | Plan reference, input snapshot, effects and required return | Inspect it or submit it under policy. |
| `admitted` | Proposal, Form run and job references | Follow the ledger until the Form Server judges the return. |
| `unresolved` | Specific missing evidence or ambiguous reference | Supply the missing information or leave the question open. |
| `refused` | Reason the request cannot proceed in this scope | Revise the request. No job was admitted for this submission. |

For the example, a proposal `P1` retains the mapping of `seed` to the
numeric input that the Shell accepts. Submitting `P1` refers back to
turn `T2`. Its admission and subsequent answer both refer to that question.
A disconnect while waiting for admission leaves the outcome unknown.
Look up the submission key before attempting a retry.

A proposed answer after execution could look like this.

```json
{
  "conversationId": "C1",
  "inReplyTo": "T2",
  "graphRef": "G1",
  "kind": "answer",
  "claim": { "kind": "reachable", "value": true },
  "evidence": {
    "rule": "A directed path from the source to the target establishes reachability.",
    "nodes": ["seed", "review", "return"],
    "resultRef": "E1",
    "runRef": "R1",
    "jobRef": "J1"
  }
}
```

The path proves existence. It does not prove uniqueness or identify a
particular parallel Link. Claiming exact Link identity requires a retained
Link witness. A negative answer needs evidence that the traversal exhausted
the relevant search space. A timeout, cancellation, absent output or
truncated search leaves the question unresolved.

## Identity and authority

- **Graph reference.** Bind the authorized catalog scope, graph name,
  snapshot identity, view and projection mapping together. Use a session-local
  handle to the retained projection when the store has no durable version.
  Never invent a version from counts. Release pinned resources on expiry.
- **Proposal.** Bind the question, graph reference, arguments, intended effects
  and required return. An authorized Agent may submit under policy. A human
  review is another way to authorize the same proposal. Inspection and
  explanation carry no permission to mutate the graph.
- **Run and job.** Record the link at admission. A turn may end without
  a job, and a job can originate outside a conversation. A submission key
  makes a repeated request return the original admission. A deliberate rerun
  gets a new key. Never join by task name, timing or owner.
- **Evidence.** Bind a result to a particular execution and the exact graph
  reference. Job IDs can be reused after completion and the job table is
  bounded. A durable reference therefore needs an execution identity distinct
  from a reusable job ID or process ID. If evidence expires, say what is
  unavailable. A later job cannot supply the missing proof.
- **Judgment.** Keep job outcome, Form return judgment and graph answer
  separate. A successful job can lack a required result. Conversely, a
  directly observed graph count needs no execution receipt. A stop request
  is an observation until the daemon records a terminal outcome.

## The Organon Dashboard

Use the [existing Model projection](../src/sdsl/task-context.ts) as the
precedent. Today the Jobs page and the Agent context independently read
the latest state. To discuss exactly what a human paused on, both views
need the same observation, selected job and ledger position. The proposed
RealityPipe envelope would carry the correlation and origin of that typed
GDSL representation. The Agent context and React view could then project
one observation even as the Kernel continues working.
The proposed **Graphs** view holds the selected snapshot, the question and
its evidence together. **Jobs** shows how work proceeded. A job opens its
originating question only when an explicit link exists. A question can show
its witness even after a live job disappears from the table.

For an eventual hosted Admin Panel, retain the same typed exchange. The
current Unix socket connects processes on one host. A Next server on
Vercel would need an authenticated connection to the Kernel host. The
[local TSJSON adapter](../../gds/src/applications/services/tsjson_support.rs)
currently reads a username and admin flag from a trusted caller. A hosted
adapter must derive identity and permissions from the authenticated session
and have the Kernel check the requested scope. Keep the local dispatcher
private. A disconnected panel can label a previous observation as stale.
It cannot infer that a graph has disappeared.

## Later end-to-end test of the conversation

1. Share the lesson projection with the Form Server and a read-only
   GraphDaemon adapter. Inspect three Nodes and two Links. The job count
   must stay unchanged.
2. Ask the reachability question. Inspect the prepared traversal. Submit it
   twice with one submission key and observe one job. Resolve its result to
   the original Node IDs in both Agent and human views.
3. Repeat with a canceled traversal and with a successful receipt missing
   its witness. Neither case licenses a negative graph answer.
4. Replace the catalog entry under the same name. Explain the old answer
   from its original evidence and recheck against the replacement. Confirm
   that both answers remain distinguishable.

This tests empirical adequacy, reflexive consistency and dialectical
mediation across the Agent and Kernel. The witness must be inspectable,
both views must agree, and a changed graph must let the Agent revise its
answer without erasing the reason for the first one.
