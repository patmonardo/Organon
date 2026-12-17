# Task / Agent / Workflow — Engineering Overview

A compact overview of the Task–Agent–Workflow subsystem: typed schemas, runtime roles, and implementation guidance for building, testing, and integrating workflow engines.

## Purpose
Provide a type-safe, extensible framework for defining and executing computational Tasks, assigning them to Agents, and orchestrating them inside Workflows. Designed for production use (validation, observability, scalability) and for reuse across the Organon monorepo.

Organon Task is the **Kriya Jnana (Science of Action)** layer: knowledge that is made objective through execution (traces, artifacts, results) and then re-internalized into the next determination.

## Task, Agent and Workflow

| Movement in Organon | Practical question | Task package |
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
- `src/schema/definition.ts` — conceptual foundation (reference)  
- `src/schema/index.ts` — consolidated exports

## Runtime
- `src/agent/` contains the framework-agnostic agent runtime surface (RootAgent loop + absorption).

Organon Task’s agent runtime is designed to be **embeddable**: treat it like a component you can host inside another system.

Note: Organon Task intentionally does **not** implement external agent-stack integrations (MCP/GenKit/etc). If you need a NestJS (or similar) infrastructure, the agent embeds into an external host-adapter package (e.g. a NestJS module) rather than Task depending on that framework.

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
- Build: `pnpm --filter @organon/task build`  
- Test: `pnpm --filter @organon/task test`  
- Generate docs (if configured): `pnpm --filter @organon/task run doc:api`

## Notes
- Prefer package-scoped imports (e.g. `@organon/task`) across the monorepo.  
- Keep schemas minimal and well-documented to support API-first development.  
- Use the `src/schema` index for barrel exports to simplify imports.

## Conceptual context
A Task makes a working Model effective. The Agent can bring the grounds of that activity into View. Workflow can carry a warranted correction back into the Method of a subsequent Task.
