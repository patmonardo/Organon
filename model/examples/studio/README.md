# Studio · Organon Runtime and Suppliers

Studio is the Application. Suppliers is its first Plugin. The Dashboard
and sidebar both read the generated [Plugin catalog](app/components.ts).

With local dependencies installed, run `cd model/examples/studio` and
`corepack pnpm dev --port 3001`. Open [Suppliers](http://localhost:3001/suppliers).
Expand **Component design · SDSL** below the table to inspect the Model,
Features, Plans and React components. The [context endpoint](http://localhost:3001/suppliers/context)
returns the design and Agent context without supplier rows.

## Follow one Plugin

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
