# @organon/model

The package contains the TypeScript Agent SDK, the original Dashboard and three
generated applications. **Rust currently generates the apps.** The business
apps use the TypeScript record SDK at runtime. The TypeScript Agent
can inspect the resulting specifications and Plans.

## Where to edit

| Change | Authored source |
| --- | --- |
| MVC vocabulary and component dependencies | [mvc.gdsl](../gds/examples/dataset_mvc/mvc.gdsl) and [Kernel rules](../gds/src/collections/dataset/lab/mvc.rs) |
| Contact in both business examples | [contact.gdsl](examples/business-forms/contact.gdsl) and [MVC templates](../gds/examples/dataset_mvc/templates) |
| Customers, Invoices, Revenue, navigation and Gallery | [dashboard.gdsl](examples/business-dashboard/dashboard.gdsl), [Dashboard renderer](../gds/examples/dataset_mvc/dashboard/render.rs) and [templates](../gds/examples/dataset_mvc/dashboard/templates) |
| Doctrine studies | [doctrine.gdsl](examples/organon-doctrine/doctrine.gdsl), [components](examples/organon-doctrine/components) and [Doctrine driver](../gds/examples/dataset_doctrine/design.rs) |
| Shared React components and theme | [Model UI](src/ui/README.md) and [Zod Shapes](src/schema/graphics). [form_target.rs](../gds/examples/dataset_mvc/form_target.rs) maps each source to an Agent component and output path. |
| Business data, specialized tables and server adapters | [Original Dashboard](dashboard/app) and [TypeScript renderer](../gds/examples/dataset_mvc/typescript.rs) |
| Contact in the original Dashboard only | [Handwritten record](dashboard/app/data/schema/contact.ts). This is separate from the GDSL Contact. |
| Package setup, tests, scripts and database migrations | Tracked files in each [example package](examples/README.md) |

The original [dashboard/app](dashboard/app) is source. Each `examples/*/app`
is generated. The local `.frame` holds the installed design and component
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
| [src/ui](src/ui/README.md) | Reference library for shared React components and adapters. The [package entry point](src/index.ts) exports the adapters. The original Dashboard re-exports shared components. Each generator installs its selection under `app/graphics`. |
| [src/data](src/data/index.ts) and [src/execution](src/execution/index.ts) | SDK services, FactStore, SQL generation and hydration, exercised in [package tests](test). The business apps have separate Prisma clients. |
| [prisma](prisma) | Package-level schema and database scripts. The original Dashboard has [its own schema](dashboard/app/data/prisma/schema.prisma). Both [Dashboard](dashboard/scripts/dashboard.sh) and [Business Dashboard](examples/business-dashboard/scripts/postgres.sh) read the shared seed SQL in `prisma/backups`. |

### One name, three Form contracts

- [schema/shape.ts](src/schema/shape.ts) defines the SDK Form with identity, fields and optional layout.
- [sdsl/types.ts](src/sdsl/types.ts) extends the Logic Form. [recordShape](src/sdsl/record.ts) uses this contract.
- [schema/graphics/form.ts](src/schema/graphics/form.ts) defines fields, layout and state for the shared Dashboard JSX adapter.

A proposed first handoff to a TS Agent generator is to take the saved MVC
record for one Contact and reproduce the current Zod and Form outputs in
TypeScript. Compare validation, controls and Plans against the current Rust
output. The generator reads shared Shapes from `src/schema/graphics` and
writes application schemas into each example.

See the [SDK guide](doc/INDEX.md) for the Agent APIs and the
[example guide](examples/README.md) for regeneration and standalone experiments.
