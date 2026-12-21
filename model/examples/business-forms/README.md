# Business Forms

A Contact has a name and a unique email address. An address is optional.
A clerk can list, search, create, edit and delete Contacts. If a save
fails, the clerk sees the draft and can correct it.

The [MVC architecture](../../../gds/examples/dataset_mvc/mvc.gdsl) defines
the language and selects the Kernel and Agent components.
[Contact](contact.gdsl) is a program in that language. The TypeScript
application folder is also its Oculus Dataset.

## What does the Design decide today?

The [Kernel](../../../gds/src/collections/dataset/lab/mvc.rs) accepts one
concept per MVC program. The [Rust driver](../../../gds/examples/dataset_mvc/main.rs)
runs Oculus during generation. Each row below describes a different place
to look when reviewing the application.

| Where | What it holds |
| --- | --- |
| `.mvc-language/.frame/` | The MVC vocabulary and dependencies between two Kernel and nine Agent components. |
| `.frame/` → `MVC.Program` | The GDSL source, three field judgments and five Plan judgments for Contact. |
| `.frame/` → `MVC.Form` | The admitted record and its Shape, including required fields, types and validation kinds. |
| `.frame/` → `MVC.TypeScript` | The component dependencies and the generated files, including the layout, styles and Prisma schema. The renderer combines [Model UI](../../src/ui/README.md), original Dashboard sources and [MVC templates](../../../gds/examples/dataset_mvc/templates). |
| Running Next.js app | The [Agent context](app/context/route.ts) reads the generated specification. Contact reads and writes go through Prisma to PostgreSQL. |

The three stages describe one generation run. Editing a Contact leaves
them unchanged. The app currently has no editor for the GDSL program and
no process that sends business transactions to Oculus for analysis.

### Change one declaration

These comparisons used the same saved MVC language and fresh output
directories. Each change starts from the original [Contact](contact.gdsl).

| Design change | Observed effect |
| --- | --- |
| Reduce the email limit from 254 to 88 | The Zod schema, Agent specification and React form change. |
| Remove `unique` from email | The Agent specification, Prisma schema and model change. The database still needs a migration. |
| Add an optional text field named `phone` | The Zod schema, Agent specification, React form and Prisma schema change. The table reads its columns from the specification. |
| Omit `procedure search;` | Only the Agent specification changes. The table reads the Search Plan to decide whether to show the control. |
| Omit `procedure delete;` | Oculus admits the program and Form. The [renderer](../../../gds/examples/dataset_mvc/typescript.rs) requires Delete for its transactional table and emits no files. |

The last two cases suggest a test for the next design pass. Can one
Contact program omit Delete and still generate a working page with no
delete button, route, server action or persistence method?

## Run locally

From this directory, with workspace dependencies installed, Rust and
PostgreSQL server tools available, run

```sh
corepack pnpm demo
```

Open [Contacts](http://127.0.0.1:3010/contacts) or
[New Contact](http://127.0.0.1:3010/contacts/create). This local demo
has no authentication. It seeds six fictional records once. Its PostgreSQL
cluster uses a private Unix socket under
`$XDG_DATA_HOME/organon/business-forms`, defaulting to
`~/.local/share/organon/business-forms`. Ctrl+C stops the servers.
Edits persist between runs.

## Follow one field

Run `corepack pnpm scaffold` to create the local files linked below.

```gdsl
subfeature email: string as email max 254 unique;
```

| Question | Source |
| --- | --- |
| Which values can enter the application? | [Zod data, state, shape, create, update and input schemas](app/data/schema/contact.ts) |
| Which Features and Plans can the Agent see? | [Contact specification](app/data/contact-program.ts) and [context](http://127.0.0.1:3010/context) |
| Which controls can display the field? | [Graphics schema](app/graphics/schema/contact.ts) and [ContactForm](app/graphics/form/contact.ts) |
| How does the form become JSX? | [ContactView](app/view/contact.ts) → [FormView](app/view/form.ts) → [Form](app/graphics/form/form.ts) → [RecordForm](app/graphics/form/record.tsx) → [FormRenderer](app/graphics/form/renderer.tsx) → [FieldRenderer](app/graphics/form/field.tsx) |
| How does a draft reach the database? | [Next action](app/(controller)/contacts/actions/create.tsx) → [ContactController](app/controller/contact.tsx) → [saveRecord](app/controller/record.ts) → [ContactModel](app/model/contact.ts) |
| Where does uniqueness hold across records? | [Prisma schema](prisma/schema.prisma) and [PostgreSQL migration](prisma/migrations/0001_contacts/migration.sql) |
| How does a read become a page? | [List route](app/(controller)/contacts/page.tsx) → controller → model → view → [ContactTable](app/graphics/table/contact.tsx) |

The input schema trims and lowercases email. The database enforces
uniqueness of the stored value. The list and its count share one
repeatable-read transaction. Agent context exposes the declarations and
their access relationships without reading Contact rows.

## Inspect the design

From this directory run

```sh
corepack pnpm architecture
corepack pnpm dataset
```

The first command shows the language Dataset in `.mvc-language/.frame/`.
The second shows the program Dataset in `.frame/`, including the Form Shape,
component dependencies and paths. It checks both GDSL sources and compares
the saved output with the generator and the files on disk. Both Datasets
are local. Business transactions live in PostgreSQL.

Use `corepack pnpm preview` to generate a changed design in a fresh directory.
Follow the [example guide](../README.md) to review and install changes.

The [Rust renderer](../../../gds/examples/dataset_mvc/typescript.rs)
embeds Model UI and original Dashboard sources at compile time. The app runs
independently. The starter still supplies the package configuration,
database migration, seed and startup scripts.
Changing the storage design requires a corresponding migration.

Run `corepack pnpm typecheck`, `corepack pnpm test:db` and
`corepack pnpm build` to verify the application. The database tests use
a disposable cluster.
