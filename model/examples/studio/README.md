# Studio · Organon Runtime and Plugins

Studio is the Application. Suppliers is its first Plugin. The Dashboard
and sidebar both read the generated [Plugin catalog](app/components.ts).

With local dependencies installed, run `cd model/examples/studio` and
`corepack pnpm dev --port 3001`. Open [Suppliers](http://localhost:3001/suppliers).
Expand **Component design · SDSL** below the table to inspect the Model,
Features, Plans and React components. The [context endpoint](http://localhost:3001/suppliers/context)
returns the design and Agent context without supplier rows.

## Form Catalog

[Form Catalog](http://localhost:3001/catalog) is a read-only System Plugin.
Its [declaration](form-catalog.ts) generates the [Next page](app/(controller)/catalog/page.ts),
[Controller](app/controller/form-catalog.ts) and [View](app/view/form-catalog.ts).
Studio owns the [Model](app/model/form-catalog.ts), [Zod schema](app/schema/form-catalog.ts)
and [React components](app/graphics/form-catalog). Search and filtering operate
on the current result. Expand an entry to inspect the JSON.

- **Recorded Shell** uses the repository's Shell registry and descriptions
  from the GDS fixtures and Doctrine when the local Kernel is unavailable.
- **Kernel connected** uses the Application Server's `form_eval.catalog`.
  Start Studio with the same server-side `ORGANON_APP_TOKEN` and
  `ORGANON_APP_PORT` (default 8080) as the local Application Server.
  The Model reads `ORGANON_WORKBENCH_USER` and `ORGANON_WORKBENCH_DATABASE`
  for scope. Both default to `contact-demo`.
- **Last snapshot** reads `form_eval.savedCatalog` for that scope.
  A missing snapshot and an unavailable snapshot have separate displays.

## Shell

[Shell](http://localhost:3001/shell) is a read-only System Plugin. Its
[Model](app/model/shell.ts) selects the operation entries from Form Catalog.
The [React components](app/graphics/shell) show the operator, supported modes
and, when available, live Kernel defaults. The illustrated pipelines and
settings come from the Doctrine examples. Selecting a step opens its
manual entry. It does not run a job.

Try [PageRank](http://localhost:3001/shell?component=pagerank) and follow
the second step to WCC. The [declaration](shell.ts) generates the
[route](app/(controller)/shell/page.ts), [Controller](app/controller/shell.ts)
and [View](app/view/shell.ts).

## DataFrame

[DataFrame](http://localhost:3001/dataframe) presents four bakery lessons
and five Doctrine studies. The [declaration](dataframe.ts) generates the
[route](app/(controller)/dataframe/page.ts), [Controller](app/controller/dataframe.ts)
and [View](app/view/dataframe.ts). The [Model](app/model/dataframe.ts) validates
recorded GDS results with [Zod](app/schema/dataframe.ts). Selecting a lesson
or cell does not run a new Kernel calculation.

Start with the [React component](app/graphics/dataframe/index.tsx). Follow
[Arithmetic](app/graphics/dataframe/arithmetic.tsx) into the shared
[FrameTable](app/graphics/dataframe/frame.tsx). Select a cell and switch
from **Full bags** to **Leftovers**. The same table also shows how
[Windows](http://localhost:3001/dataframe?lesson=windows) returns a group
mean to each event.

## BaseFrame

[BaseFrame](http://localhost:3001/baseframe) follows two recorded Kernel studies
from [Exemplar 034](../../../gds/Doctrine/EXEMPLARS/dataset/034-baseframe-gql.md).
The [declaration](baseframe.ts) generates the [route](app/(controller)/baseframe/page.ts),
[Controller](app/controller/baseframe.ts) and [View](app/view/baseframe.ts).
Studio's [Model](app/model/baseframe.ts) reads the GQL notation from the lesson
and validates the recorded graph bindings, results and plans with [Zod](app/schema/baseframe.ts).

Open [the row for sing](http://localhost:3001/baseframe?study=surprisal&row=1).
The [graph](app/graphics/baseframe/graph.tsx) highlights Tokens t2 and t6.
Select **Node** to inspect the probability in DataFrame's
[FrameTable](app/graphics/dataframe/frame.tsx). Select **Link** to see the
deferred expressions or **Path** to compare the resolved and optimized
[Polars plans](app/graphics/baseframe/polars.tsx).

The [React component](app/graphics/baseframe/index.tsx) keeps the selection
across perspectives. Its Agent context link calls a
[Studio-owned route](app/(controller)/baseframe/context/route.ts) with the
study and zero-based row index. The endpoint reports the same recording.

## MetaFrame

[MetaFrame](http://localhost:3001/metaframe) starts with BaseFrame's recorded
rows. The two pages link to each other with the same study and selected row.
The browser simulates changes to the Model, Feature and Plan. The Kernel
recording stays unchanged.

- In **Token and Lemma**, choose **Keep walks**. Two rows would have the
  same Token key, so the return is refused. Change only the Model to
  **Ordered walk**. Both rows now return, each with `supported = false`.
- In [Unigram surprisal](http://localhost:3001/metaframe?study=surprisal&row=1),
  follow the two occurrences of “sing” to their probability of 0.25 and
  surprisal of 2 bits. Choose **As given** to see why returning a probability
  fails the Surprisal Model. **Read bits directly** repairs the design.

The [declaration](metaframe.ts) generates the [route](app/(controller)/metaframe/page.ts),
[Controller](app/controller/metaframe.ts) and [View](app/view/metaframe.ts).
The [Model](app/model/metaframe.ts) loads the rows. The
[simulation rules](app/model/metaframe-design.ts) are plain TypeScript.
The [React component](app/graphics/metaframe/index.tsx) connects the
[design controls](app/graphics/metaframe/design.tsx) to the
[return tables and evidence links](app/graphics/metaframe/return.tsx).

## Inspect the Supplier dashboard

Open [Supplier dashboard](http://localhost:3001/supplier-dashboard) to
see the same records as cards, charts and a directory. Switch between
State and City to change the chart. The counts cover all suppliers. The
directory previews the first six in alphabetical order.

[The declaration](supplier-dashboard.ts) installs a specialized Plugin.
The Generator writes the [Next route](app/(controller)/supplier-dashboard/page.ts),
[Controller](app/controller/supplier-dashboard.ts) and [View](app/view/supplier-dashboard.ts).
Studio supplies two parts.

- [The Model](app/model/supplier-dashboard.ts) reads the validated Supplier
  store. It groups addresses ending in a city, comma and two-letter code,
  optionally followed by a ZIP code. Coverage measures this format only.
- [The React components](app/graphics/supplier-dashboard) compose the
  shared stat cards, chart and table with Studio's coverage ring and
  [illustrations](public/supplier-dashboard).

## Follow the Suppliers CRUD Plugin

1. [suppliers.ts](suppliers.ts) declares the Supplier, three Features, five
   Plans, the View layout, route and sample data. Edit this file to change the Plugin.
2. [studio.ts](../studio.ts) selects the Plugins to install. The
   [Generator](../../src/generator/application/idea.ts) validates the whole
   selection and emits [TypeScript](../../src/generator/template/typescript.ts).
3. The generated [Model](app/model/suppliers.ts) binds the record specification
   to local storage. The [View](app/view/suppliers.ts) builds the design and
   calls the shared React RecordPage. The [Controller](app/controller/suppliers.ts)
   joins the Model and View.
4. The [Next route](app/(controller)/suppliers/%5B%5B...path%5D%5D/page.ts)
   passes the path and search parameters to the Controller. [Server actions](app/(controller)/suppliers/actions.ts)
   handle saves, deletion and cancellation.

Six fictional suppliers appear until the first write. A single local Next
process stores the collection in `$XDG_DATA_HOME/organon/studio/suppliers.json`,
defaulting to `~/.local/share/organon/studio/suppliers.json`. Regenerating
the Plugin leaves saved rows alone. Use sample data on a local machine.
There is no authentication or database connection.

## Preview and regenerate

Run these commands from the repository root. The one-time `scaffold` step
requires an empty directory and has already been run for Studio.

```sh
node_modules/.bin/tsx model/examples/studio.ts preview
node_modules/.bin/tsx model/examples/studio.ts runtime
node_modules/.bin/tsx model/examples/studio.ts preview plugins
node_modules/.bin/tsx model/examples/studio.ts plugins
node_modules/.bin/tsx model/examples/studio.ts check
```

Both previews and `check` are read-only. The `plugins` step checks the
Runtime first, then synchronizes the complete selection, including removal
of generated files for deselected Plugins. Each pass protects handwritten
files and stops on edits to its generated files before writing changes.

## Runtime and Application ownership

The [Runtime template](../../src/generator/template/runtime.ts) defines
six SDK entry points and the [module inventory](app/runtime/index.ts).
The SDK source and dependencies remain available through Studio's `@sdk`
path. Each Plugin imports the modules it uses.

| Generated module | Responsibility |
| --- | --- |
| [schema](app/runtime/schema.ts) | Validate Models, Forms and display shapes with Zod |
| [sdsl](app/runtime/sdsl.ts) | Describe records, queries, component designs and Agent context |
| [adapters](app/runtime/adapters.ts) | Translate documents and shapes into React elements |
| [ui](app/runtime/ui.ts) | Supply standard React controls and the record page |
| [data](app/runtime/data.ts) | Bind record Models, local JSON storage and in-memory services on the server |
| [execution](app/runtime/execution.ts) | Execute record Controllers and generate SQL |

Studio owns the [Dashboard](app/page.tsx), [Runtime page](app/(controller)/runtime/page.tsx)
and [navigation](app/graphics/navigation.tsx). Next owns the Dev Tools
button and issue count in the lower left. The development footer is
omitted in production.

[Runtime tests](../../test/runtime.test.ts) cover installation, removal,
source checks and rendering.
