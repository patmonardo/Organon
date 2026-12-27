# @organon/model

The [Organon Platform Manager design](OPM.md) proposes a common way to
inspect and check Studio and Workbench.

Start in the [Workbench](workbench/README.md). Its Relation Study and Suppliers
use the same [TypeScript Application Generator](src/generator/application/idea.ts).
The [Workbench Idea](workbench/idea.ts) defines the Application. Run
`corepack pnpm --filter dashboard-v4 run generate:components` to emit
the MVC Components into its Next.js app.

From the repository root, `corepack pnpm b` builds the TypeScript packages
and Workbench. Run `corepack pnpm check:examples` separately when changing
the Rust generators or shared components. See [build scopes](examples/README.md#build-the-workspace).

## Follow a Record Plan through the Agent

The [Workbench Suppliers declaration](workbench/idea.ts) and
[Studio Suppliers declaration](examples/studio/suppliers.ts) use the same
[Business Form schema](src/sdsl/idea.ts). The Application Generator validates
each Component before emitting source. [bindRecord](src/generator/scaffold/record.ts)
accepts a Form and a local store for trying the same design in memory.
For example, preview the Prisma Component from a script in `model/` without opening a connection.

```ts
import { suppliers } from './examples/studio/suppliers';
import { bindRecord } from './src/generator';

const preview = bindRecord(suppliers, {
  read: () => suppliers.store.initial,
  replace: () => { throw new Error('Read-only preview'); },
});
console.log(preview.design.controller.bindings);
console.log(preview.controller.open([], 'orders@alder'));
```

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
| MVC vocabulary and component dependencies | [mvc.gdsl](../gds/examples/dataset_mvc/mvc.gdsl) and [Kernel rules](../gds/src/collections/dataset/lab/mvc.rs) |
| Contact in both business examples | [contact.gdsl](examples/business-forms/contact.gdsl) and [MVC templates](../gds/examples/dataset_mvc/templates) |
| Customers, Invoices, Revenue, navigation and Gallery | [dashboard.gdsl](examples/business-dashboard/dashboard.gdsl), [Dashboard renderer](../gds/examples/dataset_mvc/dashboard/render.rs) and [templates](../gds/examples/dataset_mvc/dashboard/templates) |
| Doctrine studies | [doctrine.gdsl](examples/organon-doctrine/doctrine.gdsl), [components](examples/organon-doctrine/components) and [Doctrine driver](../gds/examples/dataset_doctrine/design.rs) |
| Shared React components and theme | [Model Graphics](src/graphics/README.md) and [Zod Shapes](src/schema). [form_target.rs](../gds/examples/dataset_mvc/form_target.rs) maps each source to an Agent component and output path. |
| Business data, specialized tables and server adapters | [Original Dashboard](workbench/app) and [TypeScript renderer](../gds/examples/dataset_mvc/typescript.rs) |
| Contact in the original Dashboard only | [Handwritten record](workbench/app/data/schema/contact.ts). This is separate from the GDSL Contact. |
| Package setup, tests, scripts and database migrations | Tracked files in each [example package](examples/README.md) |

The original [workbench/app](workbench/app) is source. The three Rust examples
generate their `app/` trees. The local `.frame` holds the installed design and component
files. A clean Git status cannot rule out edits to these ignored files.
The two business examples also generate `.mvc-language` and
`prisma/schema.prisma`. [Preview and compare](examples/README.md#review-a-change)
before replacing an installation.

## Follow Contact.email through generation

1. The [scaffold script](examples/scaffold.sh) builds and calls the
   [Rust MVC driver](../gds/examples/dataset_mvc/main.rs). The driver opens
   the MVC language Dataset. Oculus evaluates MetaFrame stages for the
   program and Form. The saved record carries the string type, email kind,
   length limit and uniqueness constraint.
2. The [TypeScript renderer](../gds/examples/dataset_mvc/typescript.rs)
   reads the record. `Agent.Zod` names the output component responsible for
   `app/data/schema/contact.ts`. Its [template](../gds/examples/dataset_mvc/templates/schema.ts.in)
   supplies the Zod pattern. The renderer also produces the record declaration,
   Form controls and Prisma columns. These are parallel projections of the
   record. Prisma enforces uniqueness across rows.
3. The driver submits the rendered files to Oculus and saves them in
   `MVC.TypeScript` for Business Forms or [MVC.Application](../gds/examples/dataset_mvc/dashboard/mod.rs)
   for Business Dashboard. It reads back the recorded files before installation.
   Customer and Invoice still specialize or copy original Dashboard code.
   [Doctrine](../gds/examples/dataset_doctrine/design.rs) has a separate assembly path.
4. In the running business apps, `app/data/contact-program.ts` imports
   [RecordSpecSchema](src/sdsl/record-model.ts). The
   [record Agent](src/sdsl/record-context.ts) exposes Features and Plans.
   Next controllers and Prisma handle requests and transactions.

## Which TypeScript sources participate?

| Source | Current use |
| --- | --- |
| [src/schema](src/schema/index.ts) | Handwritten Zod contracts for the SDK and React Shapes. [ApplicationSchema](src/schema/application.ts) is compiled, but has no consumer in the three apps and is absent from the schema barrel. |
| [src/sdsl](src/sdsl/index.ts) | Record, Form and Agent MVC. The original Dashboard and both business examples resolve selected modules directly from source. Doctrine runs its own server model against Rust. |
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
The Rust generators install copies from `src/schema` into standalone apps.
See the [Contact pipeline](doc/INDEX.md#the-contact-pipeline) for the
Prisma data path and the [component map](src/graphics/README.md#shapes-and-rendering)
for the React consumers.

See the [SDK guide](doc/INDEX.md) for the Agent APIs and the
[example guide](examples/README.md) for regeneration and standalone experiments.
