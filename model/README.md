# @organon/model

The [Catalog reboot plan](doc/catalog-reboot.md) records how to separate
Directory, Catalog, Runtime and Monitor from Studio.
Open the standalone [Type System](examples/type-system/README.md) to inspect
the Directory’s types, Models, Features and Plans.

Start in the [Workbench](workbench/README.md). Its Relation Study and Suppliers
use the same [TypeScript Application Generator](src/generator/application/idea.ts).
The [Workbench Idea](workbench/idea.ts) defines the Application. Run
`corepack pnpm --filter dashboard-v4 run generate:components` to emit
the MVC Components into its Next.js app.

From the repository root, `corepack pnpm b` builds the TypeScript packages
and Workbench. Run `corepack pnpm check:examples` for the
[Directory and Studio checks](examples/README.md).

## Follow a Record Plan through the Agent

The [Workbench Suppliers declaration](workbench/idea.ts) uses the
[Business Form schema](src/sdsl/idea.ts). The Application Generator validates
each Component before emitting source. [bindRecord](src/generator/scaffold/record.ts)
accepts a Form and a local store for trying the same design in memory.

For example, restrict the `search` Plan to `featureIds: ['name']`.
[recordPlanAccess](src/sdsl/record-plan.ts) supplies those reads to the
[Agent context](src/sdsl/record-context.ts), the [table design](src/sdsl/record-design.ts)
and the Controller's list request. The [React page](src/graphics/record/page.tsx)
still shows every Feature. Only the name column participates in search.
Inspect the Workbench response at `/samples/suppliers/context` to compare
`component.controller.bindings`, `component.view.table` and `context.dependencies`.

[Record data](src/data/record-values.ts) validates generated seed rows and
normalizes drafts for both the local JSON Model and the Prisma Repository.
The local Model checks uniqueness against saved rows. PostgreSQL enforces
the generated unique constraint for Studio.

## Where to edit

| Change | Authored source |
| --- | --- |
| Generated MVC Components | [SDSL Idea](workbench/idea.ts), [TypeScript templates](src/generator/template/typescript.ts) and [regeneration guide](workbench/README.md#one-application-and-its-generated-components) |
| Workbench home | [Model declaration](workbench/app/model/workbench.ts), [component bindings](workbench/app/view/workbench.ts) and [Workbench Builder](src/generator/scaffold/workbench.ts) |
| Generator graphics | [Zod declarations](src/schema/graphic.ts), [View template](src/generator/template/graphic.ts) and [Workbench relation study](workbench/app/model/relation-study.ts) |
| Oculus Directory | [Type System](examples/type-system/README.md) |
| Studio name resolution | [Directory](src/execution/application-directory.ts) |
| Shared React components and theme | [Model Graphics](src/graphics/README.md) and [Zod Shapes](src/schema) |
| Doctrine studies | [Doctrine](../gds/Doctrine/INDEX.md#oculus) |

## Which TypeScript sources participate?

| Source | Current use |
| --- | --- |
| [src/schema](src/schema/index.ts) | Handwritten Zod contracts for the SDK and React Shapes. [ApplicationSchema](src/schema/application.ts) is compiled, but is absent from the schema barrel. |
| [src/sdsl](src/sdsl/index.ts) | Record, Form and Agent MVC. The Workbench and Studio use selected modules directly from source. |
| [src/graphics](src/graphics/README.md) | Reference library for shared React components and adapters. The [package entry point](src/index.ts) exports the adapters. The original Dashboard re-exports shared components. Each generator installs its selection under `app/graphics`. |
| [src/data](src/data/index.ts) and [src/execution](src/execution/index.ts) | SDK services, FactStore, SQL generation and hydration, exercised in [package tests](test). The business apps have separate Prisma clients. |
| [prisma](prisma) | Package-level schema and database scripts. The original Dashboard has [its own schema](workbench/app/data/prisma/schema.prisma). Both [Dashboard](workbench/scripts/dashboard.sh) and [Business Dashboard](examples/business-dashboard/scripts/postgres.sh) read the shared seed SQL in `prisma/backups`. |

### From a declaration to React

The [Model schema](src/schema/index.ts) is a flat SDK. Each module owns
the Zod definitions for a concept and any projection a component needs.
The [FactStore contracts](src/schema/fact.ts) and the display projections
can both be used without loading React.

Logic owns [GDSL and the six Pillars](../logic/src/schema/formdb.ts).
Model owns the [SDSL specification](src/sdsl/specification.ts).
[ModelFormDB](src/sdsl/formdb.ts) extends Logic's FormDB to store SDSL
declarations alongside their GivenForms and project them into GDSL.
The [record SDSL](src/sdsl/record-model.ts) specializes that specification.
[recordShape](src/sdsl/record.ts) uses the [Logic Form extensions](src/sdsl/types.ts)
to expose fields to Form MVC. The editor uses [recordField](src/schema/form.ts)
to project each field into a control. The editor also reuses the SDK's
[general Form](src/schema/shape.ts) options, layout and state contracts.

The TypeScript scaffold and Workbench share these projections directly.
See the [Contact pipeline](doc/INDEX.md#the-contact-pipeline) for the
Prisma data path and the [component map](src/graphics/README.md#shapes-and-rendering)
for the React consumers.

See the [SDK guide](doc/INDEX.md) for the Agent APIs and the
[example guide](examples/README.md) for standalone experiments.
