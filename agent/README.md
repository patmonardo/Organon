# @organon/agent

Organon Agent provides the TypeScript runtime and schemas for Task, Agent
and Workflow. This is Organon’s **Kriya Jnana (Science of Action)** layer.
An Agent can review the evidence from a completed Task. A Workflow can
carry a warranted change in Method into the next Task.

```ts
import { RootAgent, TaskSchema, AgentSchema, WorkflowSchema } from '@organon/agent';
```

## Task, Agent and Workflow

| Movement in Organon | Practical question | Agent package |
| --- | --- | --- |
| Being → Model → Task | What working Model makes this Activity possible? | Goal and Method |
| Essence → View → Agent | What did our own Method contribute to what we now take as evidence? | Capacity and Awareness |
| Concept → Controller → Workflow | What should change in the next Task, and who can decide? | Process and Coordination |

The [Kośa inquiry](../reality/src/logos/kosa-logic/workbooks/01-dhatu/IDEA.md)
asks how Dharma itself comes into View in the activity of discrimination.
The immediate engineering target in the **Agent** layer is rationale
coherence. A reader must be able to examine the grounds for changing a
Method, including the consequences of continuing it.

## Reviewing a completed action

[RootAgent.step](src/agent/RootAgent.ts) accepts an optional asynchronous
`review` callback. It receives a completed turn with a matching action and
result. An editor can identify the working Model, state a judgment, cite
evidence, explain who could be affected and how, and propose a different
Method. See the [review fields](src/schema/agent-view.ts) and
[example using the Loka Workbook](../reality/src/logos/kosa-logic/workbooks/loka-3.27/review.ts).

The result of the review is a reflective [Knowledge Unit](src/schema/knowledge.ts)
with status `hypothesis`. The step returns it as `view`. After successful
absorption, the next executor can consult `state.lastView`. That field
keeps the latest reviewed judgment in memory across unreviewed turns.
Trace facts remain separate. The host is responsible for retaining earlier
judgments, identifying the reviewer and deciding whether to adopt a proposal.

Review follows execution. Rejecting a review leaves the previous state in
place and cannot undo an action. Use existing action policy and human
approval before consequential operations. A review grants no permission.

## Can the proof succeed when the division fails?

Run the [Reflection example](examples/hol-reflection.ts) from the repository root.

```sh
CARGO_PROFILE_DEV_DEBUG=0 pnpm --filter @organon/agent exec tsx examples/hol-reflection.ts
```

The Agent reviews one method. Can we take a successful inference by cases
as warrant for the division used in it? The [HOL example](../gds/examples/hol_subjectivity.rs)
replays a proof and specializes it twice. The [Model example](../gds/examples/dataset_mf_marks.rs)
tests the supplied tags in “Rose picked a rose.” It computes membership in
`Noun` directly from the taxonomy. Defining the genus by the proposed
union would hide any noun the division missed.

| Proposed members | HOL inference | Agent's judgment under the supplied tags |
| --- | --- | --- |
| ProperNoun and CommonNoun | Valid under three hypotheses | Each noun falls under exactly one member in this sentence. |
| ProperNoun and ProperNoun | Valid under two hypotheses | Both hold at `Rose@1`. Neither covers `rose@4`. |

Our reading of Hegel's [disjunctive judgment](../reality/src/logos/hegel-logic/concept/subject/judgment/necessity.txt#L279-L318)
suggests a reciprocal test for a division into two members. Hold the genus
and respect fixed. Remove either member. What remains must be covered by
the other alone. Here removing the proper nouns leaves `rose@4`. We can
locate that requirement even if the second mark is missing.

[reflectDivision](src/reflection/division.ts) keeps these remainders
separate from observed witnesses. It reports `refuted`, `open` or
`fits-sample`. A finite fit leaves the Ground of Division open. The host
supplies the respect and vouches for the derivations. Only the example
adapter knows how to run Rust or read HOL output.

[reviewDivision](src/reflection/review-division.ts) records the proposed
method, the evidence and the objection in a reflective View. The next
turn can consult `state.lastView`. The conditional proof still stands.

## Proposed decisions on Knowledge Base curation

The [Kośa Workbook sequence](../reality/src/logos/kosa-logic/workbooks/README.md)
is drafted through Dhātu, Indriya and Loka 3.01–3.44. The
[TAW architecture decisions](doc/adr/README.md) propose how to maintain
the Kārikā and Bhāṣya as Base, the Workbook as Essence, and the
Distillation as Principle. Start with the two observers of the new moon
in Indriya 2.53. The proposals remain open for review.

## Schema files
- `src/schema/task.ts` — Task Zod schema (execution, state, config)  
- `src/schema/agent.ts` — Agent Zod schema (Capacity and Awareness)
- `src/schema/workflow.ts` — Workflow Zod schema (steps, orchestration)  
- [Conceptual foundation](doc/definition.txt)
- `src/schema/index.ts` — consolidated exports

## Runtime

The [Agent runtime](src/agent/) is embeddable. It handles the RootAgent
loop and absorption. The host supplies integrations such as MCP or GenKit.

## Design Principles
- Schema-first: small, precise, validated artifacts.  
- Type-safe: derive types from Zod schemas for runtime + compile-time guarantees.  
- Extensible: plugin/adaptor friendly (executors, persistence, schedulers).  
- Observable: metrics, logs, and traces for operational visibility.  
- Scalable & resilient: distributed execution and task recovery patterns.

## Implementation Outline
1. Repository layer: persistence adapters (databases, queues).  
2. Executor layer: concrete runtime implementations for Agents.  
3. Agent runtime: RootAgent loop/absorption surfaces.

## Development

Run these commands from the workspace root.

```sh
corepack pnpm run agent:build
corepack pnpm run agent:test
corepack pnpm run agent:dev
```

## Notes
- Import the public API from `@organon/agent` across the monorepo.
- Keep schemas minimal and well-documented to support API-first development.  
- Use the `src/schema` index for barrel exports to simplify imports.
