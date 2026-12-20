# ADR: The Platform Triad Form : GraphFrame : TaskFrame

- Date: 2026-12-01 (revised same day)
- Status: provisional; author-stated architecture, mostly not yet implemented. Items marked **speculative** are explicit guesses. Items marked **today** describe the code as read on this date.
- Layer: Agent over Kernel (Kernel/Agent bridge)
- Target: rationale coherence first; empirical adequacy through examples
- Invariants: empirical adequacy, reflexive consistency, dialectical mediation

For the current implementation, see [FormServer control flow](FORM-SERVER-CONTROL-FLOW.md).
The diagrams trace how FormServer prepares the Form, AppFrame coordinates
graph work and FormServer judges the return. The dated slices below record the design's evolution.

## Statement

The Platform is a Form Server. Its root division is a triad:

| Moment | Role | Home |
|---|---|---|
| Form | The Root Frame of GraphFrame and TaskFrame: PureForm principle, ApplicationForms, ProgramSpec, linking, FormVM, run management; later GDSL source | `form/` |
| GraphFrame | Master graph service and GDSL compiler. Maestro of BaseFrame and LogicFrame. The Graph as a Form in execution | `collections/graphframe/` (home undecided) |
| TaskFrame | The agential workflow: objective, stages, resources, return contract, job, receipt | `task/` |

Form's logic lives at the root, in `form/`. FormServer prepares the Form.
Within AppFrame, GraphFrame determines the Execution Intent that becomes
TaskFrame's program. The **Shell operates within a TaskFrame** and runs
the Component plan carried by that intent.

LogicFrame is the Form in execution, and GraphFrame is more than LogicFrame. As the GDSL
compiler it spans the three semantic regions of the 2026-11-24 ADR (GQL, ML, OL) and so
the Dataset Frames beneath them. The compiled program is itself a graph.

The FormVM operation order already follows the triad:
`DetermineGraph → ConstituteTask → ExecuteTask`.

## Eval: logic in the root, execution in Eval

The pattern is the one Eval/Algorithm already has. The *logic* lives in a spec at the
root (`algo/*/spec.rs`); Eval is a thin executor that drives specs
(`ProcedureExecutor` over `AlgorithmSpec`). Eval/Form should follow it: the Form logic
(ProgramSpec, linking, FormVM, run registry, control, return judgment) lives in `form/`,
and `projection/eval/form` only drives a Form spec through it, as a peer of
Eval/Algorithm and Eval/Pipeline.

**Today:** `projection/eval/form/judgement.rs` (791 lines) holds `ProgramFormApi`, the run
registry wiring, `control_run`, `evaluate_apply_print` and session starts. That logic
moves to `form/`.

**Speculative:** where the return judgment lives. My lean is `form/`, since it is the
Form's reflective closure. It could instead stay in the Eval/Form executor.

## Applications

The top-level `applications/` is the Form Server's outward JSON dispatcher. The platform
supports calling in through several application *types*, and Form is one dispatch type.
`applications/services/*_dispatch.rs` and the TS-JSON/N-API transports are that front
end.

`procedures/pipelines/pipeline_applications.rs` is separate. It is inherited from Java
GDS, it makes sense there, and it stays.

**Today:** `applications/algorithms/machinery` (and `services/logging`) are imported by
`procedures` (24 + 4 imports), while `applications/algorithms/*` wrappers import
`procedures` facades (37). So there is a real but narrow dependency cycle between
`procedures` and the dispatcher tree. `machinery` looks like a library that sits below
Procedures but lives under `applications/`. I have not confirmed that it carries no
dispatcher concerns.

## Shell

- The Shell is a language of Components inside a TaskFrame, not a peer of GraphFrame.
- **Author's verdict (2026-12-01): the Shell is wrong and confused. Its attempt to turn
  Procedures into Components is not well thought out.** Intent stays: a Component should
  be platform-aware. The current mechanism is rejected.

**Diagnosis of today's Components** (`shell/components/builtins.rs`, read in full):

1. It is a second, hand-kept registry: 46 algorithm, 8 pipeline and 25 store-API
   descriptors. The specs already declare name, config type, projection hint and modes
   through `define_algorithm_spec!` (47 invocations). The two disagree: the `pagerank`
   spec declares `[Stream, Stats, MutateNodeProperty]`, while `builtins.rs` gives every
   `component!` algorithm Stream, Stats, Estimate, Mutate and Write.
2. A descriptor is only a name: id, alias, category, modes. It carries no config schema,
   view requirements, memory estimate, cancellation or progress hooks, or evidence kind.
   Nothing in it is aware of platform execution, so "lifting" only renames.
3. Three different things share one table and the Java-GDS mode vocabulary: algorithms
   (Eval/Algorithm), pipelines (Eval/Pipeline) and graph-store catalog operations. In the
   store table `drop_graph` is "Mutate", `list_graphs` is "Stream" and `graph_memory_usage`
   is "Estimate".
4. Calls carry untyped `BTreeMap<String, Value>` inputs. `shell/procedure/algorithms.rs`
   (3048 lines) re-binds them per algorithm to typed facades, and `ShellProcedureResult`
   has a variant per algorithm. `AlgorithmSpec` is not object-safe (generic
   `execute<G: GraphStore>`, associated `Output`), which probably explains why the Shell
   reimplements dispatch per algorithm: there is no erased layer to call.
5. `ShellComponentPlan` is a flat list of calls with an `origin: ShellAddress` and step
   roles Node/Feature/Training/Other. It has no dataflow between calls; outputs flow
   implicitly through graph-store property names.

**Implemented direction (slice 2, see the record below):** a Component is what a
TaskFrame stage may schedule: a spec plus a platform contract. Its identity and modes are generated from the
spec, not listed by hand (for example `define_algorithm_spec!` also emits an object-safe
registry entry). The contract adds what a Procedure cannot know: view requirements,
memory estimate and admission, cancellation and progress through the TaskFrame execution
context, and the receipt it produces. Store-API entries probably belong to TaskFrame's
existing seed and persist stages, not to compute Components.
- **Target:** the Shell does not call Procedure Facades. It executes through a direct
  execution spec in Eval/Algorithm, which calls `algo/*/spec.rs`.
- **Today:** it does call facades. `shell/procedure/algorithms.rs` mentions `Facade` 122
  times, and `shell/procedure/pipelines.rs` and `control.rs` use the Local*Facade types.
  The one spec path is `invoke_projection_eval`, which is PageRank only, with
  `ExecutionContext::mock` and a hard-coded `"test_graph"`. `ProcedureExecutor` is used
  outside Eval only by the `algo/*` integration tests and the pipeline node-property
  executor. There are 51 `spec.rs` files across 48 algo directories, so the spec side is
  largely there.
- Execution records a per-call receipt (completed, failed, skipped), carried in the
  terminal job receipt.
- Dataset-era Model/Feature/Plan knowledge in `shell/core.rs` and the 3^3 `moments.rs`
  cube is superseded by the Dataset Frames and should shrink to thin projections.

## Shell and TaskDaemon (provisional division)

History: the Shell predates TaskFrame (both are in the 2026-11-11 initial commit), and
TaskFrame, TaskDaemon and the GraphFrame daemon are later speculations. The author
started moving Component-Procedure thinking into TaskFrame without a rule for dividing
Shell from TaskDaemon, which the author calls the Knowledge pole of Shell execution.

Observed today:

- `task/daemon.rs` `TaskDaemon` is a stateless unit struct. `run` takes a job and any
  `TaskEvaluator<Program>`, drives it, and returns a receipt with a state, an output and
  a trace. It never mentions the Shell, so the Shell is already only one evaluator.
- The trace is a list of strings. The daemon keeps no job registry. Suspend, resume,
  cancel by id and resource admission do not exist.
- The Shell's per-call outcomes (completed, failed, skipped) have no typed way into the
  receipt. That is the pending regression test from the operational plan.
- Three runtime-dependency bundles do overlapping work: `RequestScopedDependencies`
  (Procedures), `ShellProcedureControlDependencies`, and the `GraphTask*Injector` family
  in `graphframe/daemon.rs`.
- `ShellDataFrameKnowledge`, `ShellModelFeaturePlanKnowledge` and similar in
  `shell/core.rs` use "Knowledge" in a different sense (what the Shell knows about
  Dataset moments).

Candidate rule: **the Shell does, the daemon knows.** The Shell executes one stage's
Component calls through Eval and holds no state across calls. It reports typed
observations (call begun, ended, failed, skipped, evidence produced) into the
`TaskExecutionContext`. The daemon owns job identity, the state machine, cancellation,
resource admission, the registry and the observation ledger, and never calls Eval itself.
TaskFrame stays the commitment: objective, workflow, return contract. The first trial is
the pending regression test, where training succeeds, prediction fails and the next call
is skipped, and the job receipt and Form run report must agree on all three outcomes.
Whether "Knowledge pole" means this observational side is a question for the author.

## Dependency observations (2026-12-01, `crate::` import counts)

- GraphFrame imports dataset (56), task (42), shell (33): it already sits above them.
- Shell imports task (50) and `procedures` (131, mostly facades per above).
- Upward leaks: shell → graphframe (5), shell → form (5), task → applications (3),
  task → graphframe (1), task → shell (1).
- `projection/eval/form` imports `applications::form::runtime` (the dispatcher's
  provisional runtime adapter): Eval reaching into the front end.
- `graphframe/daemon.rs` (2033 lines) writes the GraphFrame → TaskFrame hand-off inside
  GraphFrame.

## Open questions

1. Where the return judgment lives (above).
2. How Shell Components "lift Procedure Facades" while not calling them: presumably the
   Component keeps the facade's surface (modes stream/stats/mutate/write/estimate, config,
   result shape) and executes through the spec. Unconfirmed.
3. Whether `applications/algorithms/machinery` moves below Procedures.
4. Whether GraphFrame moves out of `collections/` to a top-level module above Dataset.
5. Whether the run ledger belongs to GraphFrame or to Form (the Root Frame). With Form as
   Root Frame, the plan's FormVM run management stays in `form/`; undecided.
6. The mapping of these moments to philosophical levels is not asserted here.

## Acceptance checks

- `projection/eval/form` contains no Form logic of its own, only execution through `form/`.
  **Met in slice 3.**
- Shell algorithm Components execute through Eval/Algorithm specs, with no `*Facade` calls.
  **Met in slice 2.**
- Shell and Task import nothing from GraphFrame or Form.
  **Met for the execution path in slice 4** (exceptions listed there).
- `procedures` imports nothing from `applications`.
- One GraphFrame compilation path and one TaskFrame constitution path; Form translates
  and records, and does not duplicate either.
- A run can be inspected independently of its request. The report separates declared,
  available, linked, executed, empirically successful and contract-satisfied.

## Example ladder (rewrite, `proc_*` style: question title, narrative, assertions, `.txt` transcript)

Implemented in slice 5 except where noted there; the list below is the original plan.

- `form_*`: define, link, start, inspect; a link-time contradiction; cancel with an
  invalid transition rejected.
- `graphframe_*` (none today): compile a fragment, inspect the program graph, `explain()`
  the lowering, dispatch; objective signature; the selected-view adapter boundary.
- `taskframe_*`: keep the four question-style examples; add cancellation lineage and
  stage receipts.
- `shell_*`: Component catalog; completed/failed/skipped call receipts; one Component run
  through its spec. Retire the Dataset-era Model/Feature/Plan examples that `dataset_mf_*`
  supersedes.
- `eval_*`: Eval/Algorithm and Eval/Pipeline driving specs; Eval/Form driving a Form
  spec. Retire the catalog stubs and update `eval.sh`.
- Capstone `form_pipeline_node2vec`: the `proc_pipeline_node2vec` lesson entered through a
  Form, with a report naming which receipt witnessed the accuracy claim.

## Implementation record

### Slice 1 (2026-12-01): the Shell does, the daemon knows

- `task/ledger.rs` is new. `TaskObservation` is a typed fact: job begun, failed or
  ended; stage begun or ended; call begun or ended with a `TaskCallOutcome` (completed,
  failed, skipped, canceled); evidence; note. `TaskLedger` keeps them in order with
  sequence, time since job start and the open stage. `calls()` gives one
  `TaskCallRecord` per call, with its duration when it ran at all.
- `TaskExecutionContext` records observations (`observe`, `note`) instead of formatting
  trace strings. `push_trace`, `push_trace_at` and `push_stage_trace_at` are gone.
- `TaskDaemon::run` records job begun, failed and ended, and returns the ledger in the
  receipt in every terminal state. `TaskJobReceipt` has `ledger()` and `calls()`;
  `trace()` renders the ledger at the job's monitoring level, so monitoring `Off` hides
  the trace but keeps the call records.
- `ShellProcedureEvaluator` runs a plan as one stage: bind every call, then invoke in
  order, checking cancellation before each call. A call that fails to bind leaves every
  other call skipped; a call that fails while running leaves the rest skipped. The
  fingerprint, shape and duration trace strings and the `Detailed`-only code path are
  removed. `ShellProcedureRuntime` (alias) is removed.
- `FormTaskJobReceipt` carries `calls` instead of `invocation_count`.
  `apply_task_job_receipt` now reports each operator by its own call's outcome. Before,
  every operator was reported executed, and failed whenever the job failed, so a
  completed training call was reported as failed when prediction failed.
- Tests: `projection::eval::form::tests::form_report_agrees_with_the_job_receipt_call_by_call`
  (train completed, stream failed, list skipped; the Form's executed, failed and
  skipped lists agree with the receipt), plus two Shell tests for a run-time failure and
  a bind-time failure.

Found, not yet fixed: the TaskFrame workflow for a GraphFrame intent declares seed,
compute and (for Mutate/Write) persist stages, but only the compute stage is ever
executed. The ledger now makes this visible: a receipt shows one stage.

### Slice 2 (2026-12-01): Components are the specs

- **Eval/Algorithm catalog** (`projection/eval/algorithm/catalog.rs`). `CatalogedAlgorithm`
  gives a spec type's `NAME`, `MODES` and constructor; `define_algorithm_spec!`
  implements it, so names and modes come only from the spec. `AlgorithmEntry` erases a
  spec: `check(config)` parses and validates without a graph, and `run(graph, config,
  mode)` executes through `ProcedureExecutor`. Read modes share the graph; mutate modes
  run on a copy returned as the successor. 43 algorithms are cataloged. GraphSAGE is not:
  its output does not serialize, and it predicts from a trained model.
- **Executor** gained `compute_on_shared_graph`; `compute_on_graph` is public.
  **Fixed:** the mutate step received the *parsed* config, which drops `mutateProperty`
  and `nodeLabels` because they are not fields of the algorithm's config type, so every
  spec mutate failed with "Missing mutateProperty". The mutate step now reads the
  caller's configuration.
- **Shell** (`shell/component.rs`, `plan.rs`, `evaluator.rs`) replaces
  `shell/components/` and `shell/procedure/` (about 7,500 lines, including the 3,048-line
  per-algorithm facade binding and the per-algorithm `ShellProcedureResult`).
  - `ShellComponent` is an algorithm (a catalog entry) or a pipeline operation
    (`node_classification.train`/`.predict`, `node_regression.train`/`.predict`,
    `link_prediction.train`/`.predict`). Modes are `ExecutionMode`, Eval's vocabulary.
    Pipeline authoring (create, add steps, configure) and graph-catalog operations are
    not Components.
  - `ShellPlan` is ordered `ShellCall`s (component, mode, JSON config). Building it checks
    the Component exists and declares the mode.
  - `ShellEvaluator` checks every call, then runs them in order. **Each call runs on the
    graph the call before it left**: a mutate's successor replaces the current graph
    for later calls; the input graph never changes. Algorithms run through the catalog;
    pipelines run through `PipelineApplications` (the inherited Java-GDS layer), not the
    procedure facades. Outputs are JSON (`ShellCallOutput::decode::<T>()` reads them as
    the spec's own output type). Under a Task, every call outcome goes to the ledger.
- **GraphFrame**: its store is the concrete `Arc<DefaultGraphStore>`, so the Shell runs on
  the graph the TaskFrame carries instead of holding a second handle.
  `GraphProcedureExpr` uses `ExecutionMode`. `daemon.rs` went from 2,033 lines to 55:
  `GraphTaskDaemon::run(task_frame, owner, shell, termination)`. Deleted: four route
  evaluators, runtime profiles and bundles, facade providers and injectors,
  `GraphTaskDaemonRoute`, `GraphTaskDaemonSubmission`, and `agent_plan.rs` (store-API
  actions as Shell Components). The store-API surface left the outflow, surface and
  plan-logic enums.
- **Form application layer**: `FormBusNexus::execute` runs any algorithm Component
  (was PageRank only). The service manifest advertises `FormServiceComponent` (name,
  kind, modes). The outward dispatcher (`applications_dispatch.rs`) has its own name
  table instead of borrowing the Shell's. Form pipeline patterns are
  `procedure.<component>` (e.g. `procedure.node_classification.train`); `op_inputs` are
  keyed by component name with a flat configuration.
- **Removed examples**: `shell_compute_protocol` (built on `ShellProcedureControl`) and
  `taskframe_catalog_slice` (pipeline catalog calls through the Shell). Their workbench
  tracks are removed; `examples/INDEX.md` and `Doctrine/` still mention
  `shell_compute_protocol` until the example rewrite.
- **Evidence**: `taskframe_shell_analytic_pipeline` returns the same 24 predictions and
  probabilities, to the last digit, through the new path. The Dataset comparison test
  `parquet_link_store_properties_are_aligned_for_weighted_procedures` now decodes Shell
  outputs into the spec result types.

Known gaps after slice 2, all on the spec side: Stream and Stats return the same full
output; specs have no memory estimate and no Write that writes; `louvain`, `scc`, `wcc`
and `spanning_tree` declare `MutateNodeProperty` without implementing it; config naming
is mixed (snake_case for most, camelCase for FastRP and Node2Vec, aliases for BFS).

### Slice 3 (2026-12-01): Form at the root

- **Moved into `form/`** (with `git mv`): `projection/eval/form/concept.rs` →
  `form/evaluation.rs`; `judgement.rs` → `form/service.rs`; `mediation.rs` →
  `form/judgment.rs`; `applications/form/runtime.rs` → `form/runtime.rs`; the evidence
  provider trait → `form/evidence.rs` (the outward JSON `compose` stays in
  `applications/form/evidence.rs`). The old Eval/Form tests are `form/tests.rs`.
- **Renamed**: `ProgramFormApi` → `FormServer` (`evaluate_apply_print` → `run`),
  `ProgramFormRequest` → `FormRequest::new(program, username)`, `ProgramFormPrint` →
  `FormPrint`, `FormProgramError` → `FormServerError`, `ProgramFormApplyPrint` →
  `FormApplyPrint` (executions carry `binding`, always `graph_task_daemon`),
  `ProgramFormSession` → `FormSession`, `apply_task_job_receipt` → `judge_operators`,
  `OrganicUnityCheck::evaluate` → `OrganicUnityReport::evaluate`.
- **Removed**: the `ExecuteSpec`/`DirectCompute` apply backends with their spec and
  direct-dispatch paths, `fail_fast`, the agent/public session split (it chose a backend),
  and `applications/form/bus_nexus.rs`. The organic-unity rule about spec-driven
  provenance went with the backends; every other rule is unchanged.
- **One execution path**: the linker implies the triad. A Form naming runnable operators
  (algorithm operators, `procedure.<component>`) without declaring
  `graphframe.determine`/`taskframe.constitute` gets `DetermineGraph`, `ConstituteTask`
  and `ExecuteTask` operations; the link report records them with the rationale
  "Implied: the Form names graph operators...". Such a Form now needs `graphName` and the
  graph, and is refused at runtime preparation without them; before, its operators ran
  and failed one by one.
- **Eval/Form** (`projection/eval/form/mod.rs`) is a 40-line `FormExecutor` that calls
  `FormServer::run`, as Eval/Algorithm's executor calls a spec.
- TS-JSON `form_eval` runs `FormServer`; its tests now place the graph a Form names in
  the catalog. `form_pureform_shell_dispatch` checks the Task receipt's PageRank call
  instead of the bus receipt.

### Slice 4 (2026-12-01): GraphFrame drives its stages; the layers point down

- **TaskFrame constitution for graph work** moved from `task/frame.rs`
  (`TaskFrame::from_graph_intent`) to `collections/graphframe/task.rs`, with the stage
  names `SEED_STAGE`, `COMPUTE_STAGE`, `PERSIST_STAGE`. `task/` no longer imports
  GraphFrame.
- **The Shell no longer implements `TaskEvaluator<GraphExecutionIntent>`.** It exposes
  `ShellEvaluator::run_observed(plan, graph, context)`, which reports calls to whatever
  stage its caller has open. `ShellError::SelectedViewUnsupported` moved to GraphFrame.
  The Shell's execution half no longer imports GraphFrame.
- **`GraphStageEvaluator`** (in `graphframe/daemon.rs`) does every declared stage, each
  reported to the ledger as begun and ended:
  - seed refuses a selected view (the adapter is still missing), before any call;
  - compute runs the Shell plan;
  - persist writes the run's graph into the catalog under `GraphFramePlan::persist_as(name)`
    and records `Evidence { kind: "graph_catalog_entry", reference: name }`. Without a
    catalog or a name the stage fails (`GraphStageError::NoPersistCatalog`,
    `NoPersistName`) instead of claiming persistence.
  This closes slice 1's finding that only the compute stage ever ran.
- `GraphTaskDaemon::with_catalog(catalog)` supplies the persist catalog. The persisted
  return contract's outputs are now `["graphframe.catalog.graph"]` (were three
  `graphframe.dataset.*` outputs nothing produced).
- **Form**: `default_input.outputGraphName` becomes the persist target, the Form's
  catalog receives the graph, and `FormTaskJobReceipt::persisted_graph` records it.
  TS-JSON `form_eval` passes `outputGraphName` and reports `persistedOutputGraph` from the
  receipt (it was always `false`).
- **Layering now**: Task, the Shell's execution half and GraphFrame import nothing above
  themselves. Remaining upward imports: the Shell's authoring half (`GdsShell`,
  `ShellProgram`, `ShellScript`, `shell/pipeline.rs`) uses `form::ProgramFeatures`;
  `task/memory/memest` uses `applications::graph_store_catalog::loaders`; `procedures`
  uses `applications/algorithms/machinery` (24), `services/logging` (4) and one loader.

### Slice 5 (2026-12-01): the examples, and what writing them exposed

New question-style examples, run per group by `examples/platform.sh <group>`, which
writes `<group>.txt` beside them (the `proc.sh`/`dataset.sh` convention):
`form_linking`, `form_run_report`, `form_refusals`, `form_pipeline_fastrp` (the capstone),
`graphframe_stages`, `graphframe_selected_view` (was `eval_shell_taskframe_projection`),
`taskframe_ledger`, `shell_components`, `shell_successor_graph`, `eval_algorithm_catalog`.
`examples/INDEX.md` has a Platform section listing them.

Retired: the six `eval_*` workbench stubs, `eval_node_classification_train_predict`
(covered by `proc_pipeline_*`), `eval.sh`, `eval_train_predict.sh`, their fixtures, and
the `projection/eval/workbench` catalog that only indexed them. Kept as they are:
`form_framing_chunking` (collection framing, not the platform) and the old `shell_*`
examples of the Shell's authoring half.

Changes the examples forced:

- **Per-operator modes.** A Form operator's `op_inputs` may carry `"mode"` (an
  `ExecutionMode` name, e.g. `"mutate"`); the rest is the Component's configuration.
  The capstone needs FastRP in mutate mode followed by train and predict.
- **Persistence only when asked.** A mutate inside a plan is dataflow to the next call;
  only `persist_as(name)` (for a Form, `outputGraphName`) adds the persist stage and a
  persisted return. Before, any mutating call demanded persistence, so the capstone's
  FastRP step failed at a persist stage it never wanted.
- **Unread configuration keys are refused.** `AlgorithmEntry::check` refuses a key the
  spec does not read (KNN silently ignored `top_k`; its field is `k`, alias `topK`). A key
  is read if it matches a parsed field up to case and underscores, or if removing it or
  setting it to `null` or a probe string changes the parse; `mutateProperty`,
  `nodeLabels` and `writeProperty` are mode parameters and always allowed.
- `FormRunRegistryError` implements `Error`.

Capstone result: FastRP (mutate) → node-classification train → predict in one Form run;
32 of 32 predictions match the Dataset's clusters; the report names call 1 of the job as
the witness for held-out accuracy 1.000; the given graph gets no `embedding` property.
Node2Vec cannot play FastRP's part: its spec declares no mutate mode.

Disk: each example build leaves 1.5–3 GB under `target/debug/build/gds`; running every
group used about 75 GB, and the disk filled once during this slice (cleared with
`cargo clean -p gds`, which keeps dependency builds).

### Slice 6 (2026-12-01): the Form Server and its GraphFrame are one

User's direction: "the Form Server should decide the Plan and its GraphFrame is itself.
In the return GraphFrame -> TaskFrame -> GraphFrame, the Form Server sits in the Middle
and sees the Return from TaskFrame as its own activity." Also read as MVC, loosely:
Form Server = Controller, GraphFrame = Model, TaskFrame = View. (The user's Hegelian
reading of this, Being -> Essence -> the return as Concept, is theirs and is not encoded
here.)

- **TaskFrame stops at seed -> compute.** The persist stage is gone: a graph job returns
  the resulting graph and never writes the catalog. A plan that names an output graph
  still has a `persisted` return contract; it is honoured by whoever takes the return.
- **`FormServer::run_graph`** (`form/graph.rs`) is the one way graph work leaves and
  returns: it hands a TaskFrame to the TaskDaemon (with `GraphStageEvaluator` and the
  Shell), takes the receipt back, and writes the graph to the catalog when the job
  succeeded and the plan named an output. `GraphTaskDaemon` is removed;
  `collections/graphframe/daemon.rs` is now `stages.rs` (the stage evaluator only).
- **`FormServer::run` uses `run_graph`.** The preparation hands its TaskFrame over
  (`submit`) and records the return (`record_return`); the Form Server sits between.
  Bare GraphFrame plans (`graphframe_stages`, the TaskFrame examples) take the same path.
- **The Form's plan compiles like any GraphFrame plan.** `form/runtime.rs` turns the
  runnable operators into a `GraphFramePlan` and calls `compile_task_frame`; the
  fabricated feature grammar, the automation profile and the processing contract are no
  longer used by the Form, and the provider/task-runtime traits are gone. The GDSL layers
  themselves are untouched. Evidence kind `graph_processing_contract` is now `graph_plan`
  (`graph_plans` in the run report); the ExecuteTask runtime label is `task-daemon`.
- **The catalog write is the Form Server's evidence.** A persisting run adds
  `graph_catalog_entry <name>` (authority FormServer) to its evidence instead of the job's
  ledger, and a persisted return contract requires it alongside `dataset_artifact`.

### Slice 7 (2026-12-01): the TaskDaemon is the job controller

The user: the TaskDaemon "was first modeled on a Job controller like SystemD"; it is
central and should keep advancing. Before this slice it was a stateless
`struct TaskDaemon;` that ran one job to a receipt and forgot it.

- **Job table.** A `TaskDaemon` is a shared handle (clones share one table). Every job
  it runs is registered under its id: accepted -> running -> succeeded, failed or
  canceled. Ended jobs stay for inspection; beyond the retention limit (default 1024,
  `with_retention`) the oldest ended jobs are dropped. An id can be reused once its
  job ends. While the job is accepted or running, a duplicate `spawn` returns
  `AlreadyExists` and a duplicate `run` returns a separate failed admission receipt.
  The original job keeps its ledger and remains reachable by `stop`.
- **Live status.** The execution context writes to a ledger the table shares
  (`Arc<Mutex<TaskLedger>>`; the context is now `Sync`). `status(id)` and `jobs()`
  return `TaskJobStatus`: state, owner, task name, open stage, the ledger so far,
  error, and whether a stop was requested. Ledger times now run from acceptance.
- **Stop by id.** `stop(id)` asks a queued or running job to stop at the evaluator's
  next check and records `stop requested` in the ledger. Stopping an unknown or ended
  job is refused (`TaskControlError`).
- **Background start.** `spawn(job, evaluator, termination)` runs a job on its own
  thread and returns a `TaskJobHandle` (`wait`, `is_finished`). The job is in the table,
  accepted, before `spawn` returns. `GraphStageEvaluator` now owns its `ShellEvaluator`
  so graph jobs can be spawned.
- **Supervision.** A panic during evaluation or error reporting fails the job
  (`job failed (panic)`). The daemon records the terminal observations and updates
  the job table under one lock, so a stop request cannot follow the final ledger entry.
- **Fixed: a stopped Shell job ended `failed (cancellation)`.** The Shell returns an
  error when it notices a stop; the daemon now reads an evaluator error after a stop
  request as cancellation. Only cancellation before the job began was tested before.
- **The Form Server owns a daemon** (`task_daemon()`, `with_task_daemon`): every graph
  job it runs is in that table. The inference worker's jobs register in the daemon it
  is given.
- Example `taskframe_daemon`: list a server's jobs, read a running job's status, stop
  it by id.

Not yet: dependencies between jobs (systemd's `Requires=`/`After=`), admission limits,
restart policies, and joining the Form run registry's cancel with `stop` (the Form
registers its run before the job has an id; today both act on the same termination
flag).

### Slice 8 (2026-12-15) · Oculus pipelines in the Shell

The Kernel now exposes the four Dataset plugin operations as pipeline
Components in stream mode. Each call names a workflow on an
[`OculusPipeline`](../src/shell/oculus.rs) bound by the Rust host for this run.

| Component | Required plugin capability |
| --- | --- |
| `oculus.validate` | `Validate` |
| `oculus.compile` | `Compile` |
| `oculus.execute` | `Execute` |
| `oculus.materialize` | `Materialize` |

`FormServer::run_with_oculus` accepts a Dataset with registered plugins and
typed Concept envelopes packaged as one pipeline. The Shell checks workflow
bindings and capabilities before running the plan. Each operation passes
through `OculusHandle::mediate`. Calls share one run-local Dataset, so a
later operation can require an artifact produced earlier. A graph mutation
does not rebuild the bound Dataset. The host supplies both inputs.

A refused Concept is a completed evaluation. Its receipt records the grounds.
It produces no admitted artifact and does not implicitly cancel subsequent
calls. A missing required input or a plugin error fails the call and skips
the remaining work. The Form still judges its own return contract.

The [Document lesson](../fixtures/collections/dataset/dataset_oculus/README.md)
exercises this path. TSJSON cannot construct native plugin bindings. The
proposed AppFrame could select them through GraphDaemon toolchain services
for GML and Oculus. That service boundary remains open.

### Slice 9 (2026-12-15) · One execution graph for both pipeline directions

In the Kernel, GraphFrame gives the TaskFrame a graph of Shell calls as part
of its `GraphExecutionIntent`. The graph selected from the GraphStore remains
the data those calls work on. The [PipelineGraph](../src/shell/graph.rs)
describes how one call's return can be another's required input.

| Pipeline | Intension in Organon | Named object connecting calls |
| --- | --- | --- |
| Oculus, NLP first | Analytic, the Subject in itself | A Dataset artifact declared in a Concept envelope |
| GML | Synthetic, determination of the Object | A model named by family and `modelName` within the job's owner scope |

The distinction belongs to the pipeline Component. An ordinary algorithm
can participate without acquiring either designation. The Agent contract
retains a common pipeline surface and reports both directions when present.
MVC remains an application concern. The proposed AppFrame coordinates
GraphFrame and TaskFrame in the root triad.

1. Bind Oculus on `GraphFramePlan::with_oculus`. The Form Server does this
   during graph determination. The resulting TaskFrame can run on a fresh
   Shell with the same typed workflows.
2. Inspect `task.program().pipeline_graph()`. Each node has the index of
   its declared call. Dataset's DAG represents an edge as
   `(consumer, prerequisite)`. An input with no local producer is resolved
   by the runtime. Explicit `modelUser` lookups are external.
3. GraphFrame rejects duplicate producers and cycles before job admission.
   Mutations and writes preserve the graph version seen by each call.
   Among ready calls the lowest original index runs first. Execution is
   sequential within the compute stage.
4. The daemon ledger records chronology. The Form receives outcomes and
   outputs in declaration order, including failures and skipped operators.
   Execution success, Oculus admission and the Form's own judgment remain
   distinct. The dependency graph orders requests. Only actual artifacts
   satisfy the Dataset's input checks.

The [GML lesson](../examples/taskframe_shell_analytic_pipeline.rs) declares
prediction first. Training supplies its model and runs first. The
[Oculus tests](../src/form/tests.rs) make the same demand of grammar review
and compilation, including a producer that fails to supply its return.
The graph covers Shell calls. A plugin's internal proof or learning steps
remain under its own control.

### Slice 10 (2026-12-15) · AppFrame coordinates one Form

The Kernel now has an [AppFrame](../src/form/frame.rs) for each
prepared Form. The FormServer can host many such executions. It retains
the registry, TaskDaemon and evidence provider across runs.

| Call | Result |
| --- | --- |
| `server.evaluate(program)` | FormVM links a GivenForm and resolves its optional [LogicBinding](GDSL-PROGRAM-FEATURES-SPEC.md#which-logic-governs-a-form). |
| `server.prepare(request, catalog)` | The server evaluates the request once and returns a PreparedForm with an inspectable AppFrame. |
| `prepared.run()` | Consumes that PreparedForm. The server judges the return, records the original run ID and returns a FormPrint. |

`server.run(request, catalog)` combines preparation and execution.
`prepare_with_oculus` binds the host workflows for this run. Use
`prepared.run_with_dataset()` to receive the native Dataset with the print.
The existing `run_with_oculus` combines those steps.

At `graphframe.determine`, AppFrame exposes the GraphFrame plan through
`graph_intent()` and `task_frame()` returns `None` for a graph-only Form.
At `taskframe.constitute`, GraphFrame turns that same intent into the program
of a TaskFrame. The graph snapshot stays bound even if its catalog name
changes while the caller inspects the plan. Dropping the PreparedForm before
execution releases the plan without submitting a job or registering a run.
For a Form without graph work, both accessors return `None`. The server
still judges and records the Form.

When a TaskFrame is submitted, FormServer constructs the job before registering
the active run and its cancellation flag. Both this path and direct
`FormServer::run_graph` calls use the same job execution and graph publication
code. The daemon's receipt comes back to FormServer as evidence for the Form.

Run `cargo run -p gds --example form_app_frame` to inspect Contact under MVC,
then add a PageRank request to the same Form. The selected Logic is visible
on both paths. MVC interpretation and a standing AppDaemon remain open.

### Slice 11 (2026-12-20) · Form preparation and application execution

FormServer owns Form preparation and return judgment. It translates the
request into a linked evaluation and typed instructions. AppFrame takes
control of execution from there. Its mediating moment is **Execution Intent**.
GraphFrame determines the intent and AppFrame moves it into TaskFrame as
the program of the workflow. A graph-only Form retains the intent directly.

The [control flow](FORM-SERVER-CONTROL-FLOW.md) distinguishes this hierarchy
from call order. Graph determination and task constitution remain inspectable
before `run()` submits a job. The same boundary applies to native Oculus runs.

### Slice 12 (2026-12-20) · Keep the Form outside AppFrame

[`FormServer::prepare`](../src/form/preparation.rs) now returns
`PreparedForm<'_>`. This single-use invocation borrows the server and holds
the evaluation, runtime, catalog and owner. The caller inspects the Form
through `prepared.evaluation()` and its execution through
`prepared.app_frame()`. AppFrame takes only typed graph instructions and a
catalog reference. It holds the graph name and the intent or workflow.

`prepared.run()` hands the invocation back to its server for execution and
judgment. Ordinary Rust drop releases it without a registry entry. Callers
with explicit `AppFrame<'_>` return annotations should use `PreparedForm<'_>`.
The Rust type change leaves the REST and TSJSON response shapes intact.

## Related

- [FORM-SERVER-OPERATIONAL-MANAGEMENT-PLAN](FORM-SERVER-OPERATIONAL-MANAGEMENT-PLAN.md)
- [TASKFRAME-GRAPHFRAME-FINAL-PLAN](TASKFRAME-GRAPHFRAME-FINAL-PLAN.md)
- [ADR-2026-11-24-GDSL-EXTERNAL-LANGUAGE-FANTASY](ADR-2026-11-24-GDSL-EXTERNAL-LANGUAGE-FANTASY.md)
- [ADR-2026-04-24-KERNEL-NON-REFLECTIVE-AGENTIAL-REFLECTIVE](ADR-2026-04-24-KERNEL-NON-REFLECTIVE-AGENTIAL-REFLECTIVE.md)
