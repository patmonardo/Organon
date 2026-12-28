# Business Dashboard

This is a legacy installation. The commands below date from before the MVC
generator was archived and the Contact design removed. The current example
checks leave this installation alone.

Start with [dashboard.gdsl](dashboard.gdsl). This design imports
[the MVC language](../../../gds/examples.old/dataset_mvc/mvc.gdsl) and
the former Contact program. It adds the Customer
and Invoice editors, their relationship, an independent Revenue series
and the original Dashboard's business navigation.

## Open the example

With the workspace dependencies, Rust and PostgreSQL server tools installed,
run these commands from the repository root.

```sh
cd model/examples/business-dashboard
corepack pnpm demo
```

Start at [Business models](http://127.0.0.1:3011/dashboard/design).
The page shows the four Models, the Plans behind the [overview](http://127.0.0.1:3011/dashboard)
and the installed GDSL sources. The [specification](http://127.0.0.1:3011/dashboard/schema)
and [Agent context](http://127.0.0.1:3011/context) describe the same Dashboard.

| Model | Features | Plans |
| --- | --- | --- |
| [Contact](http://127.0.0.1:3011/contacts/design) | name, email, address | List, search, create, edit, delete |
| [Customer](http://127.0.0.1:3011/customers/design) | name, email, imageUrl | List, search, create, edit, delete, count |
| [Invoice](http://127.0.0.1:3011/invoices/design) | customerId, amount, status, date | List, search, create, edit, delete, totals, latest |
| [Revenue](http://127.0.0.1:3011/revenue/design) | month, revenue, expenses | Monthly series |

Follow [Invoice search](http://127.0.0.1:3011/invoices/trace?fact=sdsl.PlanSpec%3Ainvoice.search)
to [Customer email](http://127.0.0.1:3011/customers/trace?fact=sdsl.FeatureSpec%3Acustomer.email).
The search follows the Customer relation. The separate Contact email stays
outside that Plan. The Agent trace shows the declaration event, controller
query, fact and qualified access edges. Inspecting a declaration never runs
a Plan or fetches Customer records. The original Contact context remains at
[/contacts/context](http://127.0.0.1:3011/contacts/context).

The demo uses loopback, no authentication and fictional data. PostgreSQL
listens on a private Unix socket under
`$XDG_DATA_HOME/organon/business-dashboard`, normally
`~/.local/share/organon/business-dashboard`. The first run seeds six
Contacts, six Customers, thirteen Invoices and twelve Revenue rows. Edits
survive restarts. The other demos have separate databases.

## Try an experiment

Change `derive Latest = Invoice limit 5;` to
`derive Latest = Invoice limit 3;` and run `corepack pnpm preview`.
Compare the candidate's `app/data/business.json` with the installed
version. The limit on `invoice.latest` should be three. The same Plan
supplies the limit for the Prisma query and the description on the design page.

| In the design | In the application |
| --- | --- |
| Move an Invoice field | Control order and section order move together. Storage order stays fixed. |
| Change the Customer name limit | The Zod input rule and React control change together. |
| Change `procedure list 10 by name asc;` to `procedure list 4 by email desc;` | Customer pagination and sort change together. |
| Change Invoice search to `procedure search amount;` | Both list and count filter only by amount. The Agent removes the Customer search edges. |
| Change `procedure monthly 12;` to `procedure monthly 6;` | The Revenue report and overview chart read the latest six observations. |
| Omit `procedure delete;` on Customer or Invoice | The corresponding action, route, button and delete methods disappear. |
| Reorder or omit panels in `derive Overview` | The overview renders the selected panels in that order. |
| Reorder the five providers of Navigation | The sidebar follows that order. |
| Omit `derive Agent.Study` | The business pages and Agent context remain. The design, trace and schema routes disappear. |
| Change the Invoice customer reference to Contact | Oculus refuses the field and dependent declarations. No source files are emitted. |

Use `corepack pnpm regenerate` to install a reviewed design. The command
checks existing generated files, rejects edits to them and stops if the
Prisma schema changes. It keeps the previous app tree and Dataset in the
printed local backup folder. Keep design changes in GDSL. The generated
`app/`, Prisma schema, public assets and Datasets are ignored by Git.
The starter owns the dependencies, configuration, migration and local
database launcher.

## Component gallery

Open [Design → Component gallery](http://127.0.0.1:3011/dashboard/components).
Choose an accent, try the button states, switch the card metrics or compare
six and twelve months on the Revenue chart. Submit the sample Contact form
to add a row to the preview table. The gallery uses the generated Contact
input schema and checks duplicate sample emails in memory. It never calls
Prisma. The table hides navigation and all live record actions.

**Lists** uses the four installed Models. Search their displayed Features
or link labels, change pages, or switch between rows, a grid and a hierarchy
of Models and links. Revenue has no Create Plan, so it has no creation link.
**Links** shows navigation, action and reference links. Try the current-page
and icon controls. A normal click in either preview shows the destination
and keeps your reviews open.

For live navigation, follow a Plan in **Overview composition** on
[Business models](http://127.0.0.1:3011/dashboard/design). The same
[List](../../src/graphics/list/render.tsx) and
[Link](../../src/graphics/list/link.tsx) components come from
`Agent.Navigation`. The [List shape](../../src/schema/list.ts)
selects a static list for this page. Search and pagination enable client
state for a collection already supplied to the browser. The transactional
tables continue to query PostgreSQL on the server.

**Inspect** shows the inputs, related business Plans and generated UI source.
**Review** lets you mark a component Approved or Needs work and write a note.
**Export reviews** downloads those decisions, notes, accents and component
paths as JSON. Reset previews keeps your reviews. Leaving the page clears
them. Reviews are personal notes and do not change the installed Dataset.

The two [dashboard.gdsl](dashboard.gdsl) declarations serve different purposes.

```gdsl
derive Gallery = Button Card List Link ContactForm RevenueChart ContactTable;
derive Agent.Gallery = Gallery Agent.Navigation Agent.Form Agent.Table Agent.Overview Agent.Revenue;
```

Change the first list to select or reorder the examples. The Kernel checks
the names and rejects duplicates. The second declaration installs the route
and its navigation link. Omit it to build without the gallery. The
[generator](../../../gds/examples.old/dataset_mvc/dashboard/gallery.rs) takes
each source from its provider's emitted files before writing the app.
`MVC.Dashboard` records the selection and `MVC.Application` records
`Agent.Gallery`, including `app/data/gallery.json`. The [Zod schema](../../../gds/examples.old/dataset_mvc/dashboard/templates/gallery/schema.ts.in)
checks that manifest before the Next page prepares the previews.

## Shared table components

`Agent.Table` supplies the [table renderer](../../src/graphics/table/renderer.tsx),
[Search](../../src/graphics/search/input.tsx) and
[Pagination](../../src/graphics/list/pages.tsx). Search waits
250 ms after typing, or submits immediately on Enter or clear. It updates
`query` and resets `page` in the URL. The Next controller and server model
apply the business Plan. The delay is a UI choice in the shared component.

`Agent.Customers` supplies the [Customer image](../../workbench/app/graphics/image/customer.ts)
to both Customer and Invoice tables. The form and thumbnail share the
[local path rule](../../workbench/app/data/schema/customer.ts). The server
prepares the image Shape. The [React avatar](../../src/graphics/image/renderer.tsx)
shows initials when a picture is absent or fails to load.

### How a table action gets its appearance

Open [Contacts](http://127.0.0.1:3011/contacts) and tab to the trash icon.
The Contact Delete Plan supplies its label. The [table template](../../../gds/examples.old/dataset_mvc/templates/table.tsx.in)
selects the `danger` variant. The [Button renderer](../../src/graphics/button/renderer.tsx)
keeps the link and its accessible name, and uses Radix Tooltip to show
the label on focus or hover. Escape dismisses it.

To change the scarlet used by destructive actions, edit `--color-danger`
in the [Dashboard theme](../../src/graphics/theme/theme.css).
The [shared Agent.Form target](../../../gds/examples.old/dataset_mvc/form_target.rs)
records that stylesheet in the generated Dataset for each app. Preview
the result before regenerating. Each app's Tailwind 4 entry point scans
its own generated TypeScript, including files ignored by Git.

The [dashboard dependency catalog](../../../pnpm-workspace.yaml) pins the
shared packages. The three examples use TypeScript 7. The original Dashboard
keeps TypeScript 6 for its ESLint parser. Recharts renders the Revenue series.
The original Workbench uses TanStack Query for live server state.

## What Oculus records

Run `corepack pnpm dataset` to verify the two program sources, the MVC
architecture and the generated files. The application directory holds
`.frame/`. The imported language has its own `.mvc-language/.frame/`.

| Stage | Result |
| --- | --- |
| `MVC.Program` | The imported Contact field and Plan judgments |
| `MVC.Form` | The admitted Contact record and Kernel Form Shape |
| `MVC.Dashboard` | The additional business fields, Plans, dependencies, reports and composition |
| `MVC.Application` | The source files grouped by Agent component |

The [design reader](../../../gds/examples.old/dataset_mvc/dashboard/design.rs)
checks fields and Plans. [Business](../../../gds/examples.old/dataset_mvc/dashboard/business.rs)
projects the additional Models and report Plans. The generator compares that
saved specification with the admitted composition before emitting it as
`app/data/business.json`. The [Agent program](../../../gds/examples.old/dataset_mvc/dashboard/templates/business-program.ts.in)
imports the original Contact specification and validates all four Models together.
The [shared study components](../../../gds/examples.old/dataset_mvc/dashboard/study.rs)
bind model IDs to Next routes. The editor patterns preserve the authored
Dashboard Forms. The read-only Revenue target only provides a monthly query.

This is a bounded experiment. The Customer, Invoice and Revenue fields
have fixed names and kinds. The editor patterns require List, Search,
Create and Edit. The imported Contact retains its original CRUD requirements.
Adding a new business concept or storage type still needs a component
implementation. The running server writes transactions to PostgreSQL.
Oculus evaluates and records the design during generation.

## Verification

Run `corepack pnpm test:db` for the disposable PostgreSQL tests and
`corepack pnpm build` for the Next.js production build. From the
repository root, run the Kernel and generator checks with

```sh
CARGO_PROFILE_DEV_DEBUG=0 cargo test --locked -j 4 -p gds --example dataset_mvc
```
