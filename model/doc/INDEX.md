# @organon/model

The Model package is the TypeScript client of [Logic](../../logic/src/schema/sdsl.ts).
It specializes Model and Feature declarations into representations for people
and agents. The [Organon Dashboard](../examples/dashboard/README.md) is the
working React and Next.js example.

## Start with a Contact

The [Contact declaration](../examples/dashboard/app/data/schema/contact.ts)
specifies a name, email and optional address. The same declaration answers
three questions before a single row exists.

| Question | Implementation |
| --- | --- |
| Which Features belong to the Model, and which values are valid? | [Record specification and Zod validator](../src/sdsl/record.ts) |
| What does the human see and edit? | [Contact form and table](../examples/dashboard/app/view/contact.tsx) |
| What does an Agent learn about the design? | [Feature declarations in an Agent context](../src/sdsl/record-context.ts) |

The [schema route](../examples/dashboard/app/(controller)/contacts/schema/route.ts)
returns the specification, shape and context together. It reads no contact
records. The [record tests](../test/record.test.ts) check that the projections
agree on Feature identity and constraints.

## The Organon Dashboard

[Jobs](../examples/dashboard/README.md#live-taskdaemon-jobs) projects a running
TaskDaemon into a human view and an Agent context. The [AppFrame design review](graphdaemon-conversation.md)
traces the existing Form Server and VM, then proposes how a future AppDaemon
could connect graph questions to execution evidence.

## Package map

| Area | Responsibility |
| --- | --- |
| [SDSL](../src/sdsl/index.ts) | Record definitions, Form MVC, Agent MVC, contexts and events |
| [Schema](../src/schema/index.ts) | Shared Zod schemas for representations and controls |
| [React](../src/ui/react/sdsl/index.ts) | React views, controllers and display adapters |
| [Data](../src/data/index.ts) | Service interfaces and mock implementations |
| [Execution](execution-stack.md) | SQL generation and mapping service results to Forms |

## Further reading

- [Run the example and package tests](getting-started.md)
- [Follow a dashboard read and write](dashboard-v2-mvc.md)
- [Form MVC](form-sdk-mvc.md) and [Agent MVC design](agent-as-root-synthesis.md)
- [Semantic hydration](semantic-hydrator.md)
