# Business MVC · Suppliers

[Open Suppliers](http://127.0.0.1:3000/samples/suppliers) in the Dashboard
under **Design → Business MVC**. With workspace dependencies and the Logic
and Task packages built, run `corepack pnpm --filter dashboard-v4 dev` from
the repository root. This sample runs in the TypeScript Agent. It needs
neither a Kernel session nor a PostgreSQL server.

## From Idea to Application

The [Idea](idea.ts) is the SDSL declaration of a Business Application. It
names the Application and declares its Forms. Each Form has a route, one
record specification and optional View settings. The [Idea schema](../../src/sdsl/idea.ts)
checks Feature and Plan references, primary fields, unique Form ids and
unique routes. This step needs neither React nor a database.

The [Application Generator](../../src/generator/application/idea.ts) binds
each Form to a store by Form id. [Suppliers](suppliers.ts) instantiates it at
module load.

```ts
const business = generateApplication(supplierIdea, { 'business.suppliers': store });
const suppliers = business.form('business.suppliers');
```

```mermaid
flowchart TD
  I[Idea in SDSL] --> G[Application Generator]
  G --> A[Business Application]
  A --> F[Suppliers Form]
  F --> M[Model · Being]
  F --> V[View · Essence]
  F --> C[Controller · Concept]
  N[Next request] --> C
  C -->|Run declared Plan| M
  M -->|Read or save| S[Record store]
  C -->|Present screen| V
  V --> R[React components]
```

The Application is the executable whole. A Dashboard is one possible
presentation. The Workbench hosts this Form at an existing Next route.
Generating the Application creates objects in memory. Adding a new URL to
Next still requires a route. Calling the Generator again with a revised Idea
creates a separate set of Components. Storage remains shared when the same
store is supplied. There is no live replacement or database migration step.

## Follow a change

1. Open **Application design · SDSL** below the table. Compare the Plans
   with their React Components. The [Agent context](http://127.0.0.1:3000/samples/suppliers/context)
   carries the same generated design and the Feature and Plan facts without rows.
2. Search for `Portland` to find two suppliers on different pages. The
   Controller resolves the search and list Plans together.
3. Create a supplier. Try `ORDERS@ALDER.EXAMPLE` before using a fresh address.
   The Model normalizes email and checks it against the existing rows.
4. Open the detail page, edit the record and save. **Delete** opens a
   confirmation. **Cancel** leaves the collection untouched.
5. To change the design, set the list Plan's `pageSize` to 3 in
   [idea.ts](idea.ts). Or remove the delete Plan. The links
   disappear and the Controller refuses direct delete calls too.

The primary Feature controls the link to details and the record heading.
Set `view.primary` to `email` or `view.columns` to `double` to try a different
presentation while keeping the Model and Plans unchanged.

## Where the triad lives

| Source | Responsibility |
| --- | --- |
| [Template](../../src/generator/template/record.ts) | Project the record into the three inspectable Component specifications. |
| [Scaffold](../../src/generator/scaffold/record.ts) | Build the triad and expose a declaration-only Agent context. |
| [Model](../../src/generator/component/record-model.ts) | Validate rows, generate identities, check uniqueness, query and persist. |
| [Controller](../../src/generator/component/record-controller.ts) | Resolve requests, enforce Plans, invoke the Model and direct the View. |
| [View](../../src/generator/component/record-view.ts) and [RecordPage](../../src/ui/record/page.tsx) | Compose the shared Table, Search, Pagination, RecordForm, links, breadcrumbs and card with the detail and confirmation screens. |
| [Catalog](../../src/generator/catalog/record.ts) | Describe the Components used by each Plan for inspection. |
| [Next bridge](../../workbench/app/(controller)/samples/suppliers) | Forward route parameters and server actions, handle missing pages and redirect after a write. |

The record template supports the existing SDSL string kinds `text`, `email`
and `address`. The first Feature is the default primary field. The Model owns
`id`. List is required. Search, create, edit and delete are optional.

## Local storage and checks

The seven fictional suppliers appear until the first write. The sample then
stores the collection in `$XDG_DATA_HOME/organon/business-mvc/suppliers.json`
(default `~/.local/share/organon/business-mvc/suppliers.json`). An empty saved
list stays empty. The [store](json-store.ts) replaces the file by rename
and assumes one local server process. Keep this unauthenticated sample on
loopback with fictional data. It has no coordination between concurrent
server processes.

Run the [MVC tests](../../test/business-mvc.test.tsx) from the repository root
with `corepack pnpm --filter @organon/model exec vitest run test/business-mvc.test.tsx`.
They exercise the shared React controls, changed Plan declarations and
persistence using isolated fixtures.
