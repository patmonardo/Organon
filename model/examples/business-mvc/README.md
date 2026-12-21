# Business MVC · Suppliers

[Open Suppliers](http://127.0.0.1:3000/samples/suppliers) in the Dashboard
under **Design → Business MVC**. With workspace dependencies and the Logic
and Task packages built, run `corepack pnpm --filter dashboard-v4 dev` from
the repository root. This sample runs in the TypeScript Agent. It needs
neither a Kernel session nor a PostgreSQL server.

Start with [suppliers.ts](suppliers.ts). One SDSL record declaration and a
local store supply the Model, View and Controller. The scaffold composes
them when TypeScript loads the module. It writes no application source files.
The Rust example generators retain their own build and install workflows.

## Follow a change

1. Open **Application design · SDSL** below the table. Compare the Plans
   with their React Components and inspect the original Feature constraints.
2. Search for `Portland` to find two suppliers on different pages. The
   Controller resolves the search and list Plans together.
3. Create a supplier. Try `ORDERS@ALDER.EXAMPLE` before using a fresh address.
   The Model normalizes email and checks it against the existing rows.
4. Open the detail page, edit the record and save. **Delete** opens a
   confirmation. **Cancel** leaves the collection untouched.
5. To change the design, set the list Plan's `pageSize` to 3 in
   [suppliers.ts](suppliers.ts). Or remove the delete Plan. The links
   disappear and the Controller refuses direct delete calls too.

## Where the triad lives

| Source | Responsibility |
| --- | --- |
| [Scaffold](../../src/generator/scaffold/record.ts) | Build the triad and expose a declaration-only Agent context. |
| [Model](../../src/generator/application/record.ts) | Validate rows, generate identities, check uniqueness, query and persist. |
| [Controller](../../src/generator/component/record-controller.ts) | Resolve screens, bind route identities and enforce the declared Plans. |
| [View template](../../src/generator/template/record.ts) and [RecordPage](../../src/ui/record/page.tsx) | Compose the shared Table, Search, Pagination, RecordForm, links, breadcrumbs and card with the detail and confirmation screens. |
| [Catalog](../../src/generator/catalog/record.ts) | Describe the Components used by each Plan for inspection. |
| [Next bridge](../../workbench/app/(controller)/samples/suppliers) | Forward route parameters and server actions, handle missing pages and redirect after a write. |

The record template supports the existing SDSL string kinds `text`, `email`
and `address`. The first Feature links to record details. The Model owns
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
