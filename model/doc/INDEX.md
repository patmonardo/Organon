# @organon/model

Model defines [SDSL](../src/sdsl/specification.ts) for the TypeScript Agent
and projects it into [Logic's GDSL](../../logic/src/schema/program.ts). Its record SDSL specializes Models and Features,
then adds Plans for controller operations. The [Organon Dashboard](../workbench/README.md) is the
React and Next.js application for the Organon platform.

See the [package map](../README.md) for ownership of schemas, React components
and generated applications.

See [the two SDSL views](form-sdk-mvc.md#one-declaration-two-views) for the split between the display and the Agent.

## Business Forms

The [example guide](../examples/README.md) maps each generated app to
its design and component sources and explains how to review changes.

The [standalone MVC example](../examples/business-forms/README.md) keeps
the GDSL program, Oculus Dataset and runnable TypeScript application in one
directory. It uses the record SDK and its own PostgreSQL database.

The [Business Dashboard](../examples/business-dashboard/README.md) reuses
that Contact program in a [GDSL composition](../examples/business-dashboard/dashboard.gdsl)
with Customers, Invoices, monthly Revenue and the business overview.
[Business models](http://127.0.0.1:3011/dashboard/design) connects each
Model, Feature and Plan to its declaration and Agent trace.

[Organon Doctrine](../examples/organon-doctrine/README.md) uses the same
React Form components in a separate Next app. Its [GDSL design](../examples/organon-doctrine/doctrine.gdsl)
binds an editable declaration to Kernel review and optional Fit.

## Start with a Contact in the original Dashboard

The [Contact declaration](../workbench/app/data/schema/contact.ts)
specifies a name, email and optional address. The same declaration answers
four questions before a single row exists.

| Question | Implementation |
| --- | --- |
| Which Features belong to the Model, and which values are valid? | [Record specification and Zod validator](../src/sdsl/record.ts) |
| What does the human see and edit? | [Contact form and table](../workbench/app/view/contact.tsx) |
| Which operations can the controller perform? | [Record Plans](../src/sdsl/record-plan.ts) and [Contact controller](../workbench/app/controller/contact.ts) |
| What does an Agent learn about the design? | [Feature and Plan facts in an Agent context](../src/sdsl/record-context.ts) |

The [schema route](../workbench/app/(controller)/contacts/schema/route.ts)
returns the specification, shape and context together. It reads no contact
records. The [record tests](../test/record.test.ts) check that the projections
agree on Feature identity, constraints and Plan dependencies.

## The Contact pipeline

In Workbench, **Prisma DataFrame** describes the role of the Model.
[ContactModel.list](../workbench/app/model/contact.ts) returns typed rows
and a page count from one Prisma transaction. The current implementation
uses ordinary records. It requires no separate DataFrame class.

```mermaid
flowchart LR
    S["SDSL · Model, Features, Plans"] --> C["ContactController"]
    C -->|resolve list or search| M["ContactModel · Prisma"]
    M -->|rows and page count| T["Table component"]
    S -->|columns and actions| T
    M -->|one row| F["RecordForm component"]
    S -->|editor fields| F
    T -->|React elements| V["View"]
    F -->|React elements| V
    V -->|user action| C
```

The [Controller](../workbench/app/controller/contact.ts) selects a declared
operation. The [View](../workbench/app/view/contact.tsx) composes React
components, supplying their Shapes separately from row values. The same
[field projection](../src/schema/form.ts) serves the Prisma-backed
[Contact editor](../workbench/app/view/contact-fields.ts) and the
[TypeScript scaffold](../src/generator/scaffold/record.ts). The Suppliers
sample uses a local JSON store.

The [Agent](../src/sdsl/record-context.ts) can inspect Features and Plans
before a query runs. The [FactStore](../src/data/fact-store.ts) uses
[Appearance, Fact and Assertion](../src/schema/fact.ts). The separate
[analytical execution path](execution-stack.md) generates SQL from a
DataView and can bind results to a Form through a SemanticHydrator.

## Model, Feature and Plan

This is the Agent's analogue of MetaFrame. The Model identifies the record.
Features describe what can appear in a View. A Plan declares how the
controller can use those Features. The Plan is data, so the
[design page](../workbench/app/view/record-design.tsx) can display it before
any controller runs.

The [middleware bus](../src/sdsl/agent-bus.ts) carries declarations through
a request-local [Agent runtime](../src/sdsl/agent-runtime.ts). For example,
`sdsl.PlanSpec:contact.search` reads `sdsl.FeatureSpec:contact.email`.
The Agent can inspect this relation without receiving anyone's email address.
Publishing a Plan does not execute it. The Dashboard binds operations to
Next.js and Prisma. Rust Dataset Plans and TaskFrame component plans have
their own execution contracts.

## Follow a declaration through Agent MVC

The [record Agent](../src/sdsl/record-context.ts) is a client of the Model
SDSL. Start with the same validated specification that supplies the human
form. These imports use the Dashboard's TypeScript aliases. No React
components, database connection or AI provider are required.

```ts
import { recordAgent } from '@organon/model/sdsl/record-context';
import { contact } from '@data/schema/contact';

const controller = recordAgent(contact.specification);
const plans = controller.query({ type: 'sdsl.PlanSpec' });
const email = controller.trace('sdsl.FeatureSpec:contact.email');
const context = controller.toContext();
```

Each call to `recordAgent` publishes the declarations on a fresh bus.
[AgentModel](../src/sdsl/agent-model.ts) holds their values and provenance.
[AgentController](../src/sdsl/agent-controller.ts) queries those facts.
[AgentView](../src/sdsl/agent-view.ts) renders the context, with a record
specialization that keeps Plans out of the form field count and carries
the read and write relationships. The trace pairs a query result with
its original event and its fact in that context.

In the [Dashboard trace](../workbench/app/view/contact-trace.tsx), select
Address. The shared React adapter renders a textarea. The Agent sees an
optional `address` Feature. Follow Search to inspect which Features the
directory searches.

## The Organon Dashboard

[Jobs](../workbench/README.md#live-taskdaemon-jobs) projects a running
TaskDaemon into a human view and an Agent context. The [AppFrame design review](graphdaemon-conversation.md)
traces the existing Form Server and VM, then proposes how a future AppDaemon
could connect graph questions to execution evidence.

## Package map

| Area | Responsibility |
| --- | --- |
| [SDSL](../src/sdsl/index.ts) | Record definitions, Form MVC, Agent MVC, contexts and events |
| [Schema](../src/schema/index.ts) | Shared Zod schemas for representations and controls |
| [React SDSL](../src/sdsl/react.ts) | Display adapters, React views and controller |
| [Graphics](../src/graphics/README.md) | Shared React components and their renderers |
| [Data](../src/data/index.ts) | Service interfaces and mock implementations |
| [Execution](execution-stack.md) | SQL generation and mapping service results to Forms |

## Further reading

- [Run the example and package tests](getting-started.md)
- [Follow a dashboard read and write](dashboard-v2-mvc.md)
- [Form MVC](form-sdk-mvc.md) and [Agent MVC design](agent-as-root-synthesis.md)
- [Semantic hydration](semantic-hydrator.md)
