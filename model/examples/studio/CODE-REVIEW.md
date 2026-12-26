# Studio code review · 23 December 2026

This review follows Studio into the Agent, Logic and Rust Kernel. It asks which design produced a call, what the Kernel actually did, and how much of the result the Agent can justify. The Runtime Browser mapped 14 installed Plugins and 44 registered methods at the time of review. See [Pinakes](README.md#pinakes--organon-directory) for the current inventory. Finding 2 was resolved on 26 December.

## Findings in priority order

### 1. High · An injected REST port loses the selected graph

A trusted caller can construct `studioApi({ kernel: connectApplicationServer() })`. For Algorithms and Analytics, [operationPort](app/server/operation-port.ts#L16) skips its isolated CLI batch when a port is supplied. It attaches the selection as [request.params.snapshot](app/server/operation-port.ts#L33). The [REST adapter](../../src/execution/application-rest.ts#L25) reads only `input`.

**Reproduction.** I captured the outgoing fetch with a local stub and submitted the registered degree centrality example. The only POST targeted `/v0.3/algorithms/degree_centrality` and named `studio-inline`. The body lacked the graph and there was no preceding installation. This establishes what the adapter sends. I did not run a shared server. It could fail to find the graph or operate on an existing graph with the same name. [Result length checks](app/model/algorithms.ts#L32) cannot distinguish two same-sized graphs.

**Scope and remedy.** The ordinary Studio Operations UI uses an isolated CLI catalog. Keep that isolation. Require an explicit inline-graph capability from injected ports or reject the call before dispatch. Test with two different graphs of identical size. Avoid writing the fixed name into a shared catalog.

### 2. Resolved · Direct Form API calls could pass a paused Monitor

Studio wrapped Collections with the supplied Monitor but bound the raw Kernel port for the five [explicit Form methods](app/server/plugin-api.ts#L56), including saving a catalog. The normal [Catalog page](app/model/catalog.ts#L28) separately obtains the active session.

**Reproduction.** Pause a new StudioMonitor. Supply it and a counting mock port to `studioApi`, then call `catalog.catalog` with the registry example. The mock received `gds.form_eval.catalog` while the Monitor remained paused with zero exchanges.

**Resolution.** Direct Form and Direct Collect now [bind the same monitored port](app/server/plugin-api.ts#L39) when supplied. The [regression test](../../test/monitor.test.ts#L69) checks the activity ID, zero invocations before Step, one invocation after Step, and local replay without a second invocation.

### 3. Medium · A DataFrame can compile and then fail on string length

[Logic’s string schema](../../../logic/src/schema/dataframe.ts#L4) uses Zod’s 256-character maximum. The installed Zod 4.6.7 counts Unicode code points. [Rust input validation](../../../gds/src/applications/collections/direct/dataframe.rs#L82) counts UTF-16 code units. A supplementary character occupies two units.

**Live reproduction.** Use a single string of 128 repeated 🌐 characters in a `str` column, then try 129. Both programs compiled. The existing local Rust CLI collected the first and refused the second with `INVALID_DATAFRAME` and “String exceeds 256 characters”.

**Remedy.** Specify the unit in the wire contract and use it on both sides. Test ASCII and supplementary characters directly at the boundary. Check [BaseFrame IDs](../../../gds/src/applications/collections/direct/baseframe.rs#L81), [GraphFrame types](../../../gds/src/applications/collections/direct/graphframe.rs#L55) and [LogicFrame documents](../../../gds/src/applications/collections/direct/logicframe.rs#L30) for the same assumption. Those additional sites were identified by source inspection.

### 4. Medium · Internally consistent results can omit rows

[Direct Collect](../../src/execution/direct-collect.ts#L25) parses the wire response and runs an Agent verifier. The guarantees differ by Frame.

| Frame | What a successful verification establishes | Remaining question |
| --- | --- | --- |
| [DataFrame](../../src/execution/dataframe.ts#L5) | Projection names, types and a count upper bound, plus the [row profile](../../../logic/src/schema/dataframe.ts#L87) | Did an unfiltered projection preserve all rows? |
| [BaseFrame](../../src/execution/baseframe.ts#L17) | Returned bindings follow the walk and reproduce projected values. [Row and binding counts agree](../../../logic/src/schema/baseframe.ts#L70). | Were any valid walks omitted? |
| [MetaFrame](../../src/execution/metaframe.ts#L5) | Every proposed Feature has a disposition. The plan excludes refusals. Unfiltered cardinality is exact. | Which rows satisfied a selection? |
| [LogicFrame](../../src/execution/logicframe.ts#L5) | Domain completeness, length witnesses and the supported quantified claims | The verifier covers the current bounded formula vocabulary. |
| [GraphFrame](../../src/execution/graphframe.ts#L5) | Node count and the full selected directed edge multiset, including parallel edges | Order is deliberately independent of verification. |

**Reproduction with substituted replies.** A three-row identity DataFrame over 11, 12 and 13 accepted a response containing only 11 and a corresponding single-value profile. The live BaseFrame example produced three walks. A mock returned the same schema with zeroed profiles, no rows and no bindings, and the Agent accepted it. These probes demonstrate gaps in the checks. I saw no dropped rows in the live examples.

**Remedy.** Enforce exact DataFrame cardinality when there is no filter. Add a small known-answer BaseFrame fixture that tests completeness separately from per-binding validity. State the scope of the check beside the result.

## Trace the code with Runtime Browser

Open **Runtime → Code map**. Select a concern or Plugin, narrow the view by package, then open a source line. A generated marker identifies files the generator owns. The notes are curated. Line numbers resolve against the working tree.

| Start at | Follow the source | Check in Monitor |
| --- | --- | --- |
| Generation | [Application Idea](../studio.ts) → [templates](../../src/generator/template/typescript.ts) → [generated bindings](app/api.generated.ts) → [handwritten handlers](app/server/plugin-api.ts) | File generation and local compilation run outside Kernel dispatch. |
| Collections dispatch | [Logic declarations](../../../logic/src/schema/collections.ts) → [generator](../../generate-agent.ts) → [Agent methods](../../src/sdsl/agent.generated.ts) and [Rust router](../../../gds/src/applications/collections/direct/mod.rs) | Collect the five sample programs and compare each model ID with its dispatch arm. |
| Evidence sources | [BaseFrame recordings](app/data/baseframe/index.ts) → [MetaFrame study](app/data/metaframe/design.ts) | Compare the local study with a live MetaFrame collection. |
| Algorithms | [Selection](operation-graph.ts) → [operation port](app/server/operation-port.ts) → [Rust service](../../../gds/src/applications/algorithms/service.rs) | The CLI’s graph installation is internal to a batch. Monitor records the enclosing operation. |
| Analytics | [GQL Form](../../src/sdsl/analytics-gql.ts) → [preview and evaluation](app/model/analytics.ts) → [GQL](../../../gds/src/collections/graphframe/plugins/gql.rs) and [SML](../../../gds/src/shell/sml.rs) | Compare the linked Form ID, job status and individual Feature decisions. |
| Automation | [Task and plan](automation.ts) → [execution](app/model/automation.ts) → [DataFrame compiler](../../src/sdsl/dataframe/script.ts) | Degree plus Form preview/evaluate, or degree plus GraphFrame collect. The final compile is local. |
| Suppliers | [Record Model](app/model/suppliers.ts) → [Prisma schema](prisma/schema.prisma) → [dashboard transaction](app/data/suppliers/dashboard.ts) | PostgreSQL reads follow a separate path from Kernel calls. |

### Live evidence and limits

With the existing debug CLI and the Application Server token unset, I exercised the five Frame examples, PageRank, degree centrality, weakly connected components, Analytics and both Automation branches. Three results illustrate why a successful return needs interpretation.

- PageRank returned scores but reported that it had not converged in 20 iterations.
- GQL returned six relationship kinds. SML admitted the character measurement and refused the byte measurement on the stated ground of contradictory essence. The job succeeded and preserved that refusal.
- For nodes 7, 2 and 77, parallel links from 7 to 2 gave incoming counts of 0, 100 and 0 via GQL. At 101 links the plan selected GraphFrame and returned 0, 101 and 0. Both observations agreed with degree centrality. The [threshold](../../src/sdsl/analytics-gql.ts) applies to selected links. With a token configured the GraphFrame branch can use the [Application Server](app/server/frame-port.ts) while degree uses the CLI.

The PostgreSQL paths and wider Agent, Reality and Workbench entries received source inspection only. The review did not rebuild Rust, test a live REST server or audit every Kernel procedure.

### A possible Inform protocol

The browser currently uses a model ID to find relevant source. Only Monitor can establish which port handled a particular request. A useful next question is “Which evidence justifies this result?” A future Inform response could identify the concern, declaration, source location, observed run and the check performed. It should distinguish a recorded example, a mock, a replay and a live observation. The existing [FactTrace event](../../src/sdsl/fact-trace.ts) and [Agent bus](../../src/sdsl/agent-bus.ts) are candidates to examine. This is a design proposal.
