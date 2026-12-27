# Reboot the Catalog from the Kernel outward

27 December 2026 · Agent layer · Proposed work, with a CLI baseline and a Pinakes experiment

The target is conceptual validity and empirical adequacy. A person opening
Catalog should be able to tell **who supplied these entries, for which scope,
and when they were read**. A person closing Studio should still be able to
read the same source from another client.

## First independent application experiment

Before rebuilding Studio at the repository root, use [Pinakes](../examples/pinakes/index.ts)
to find out what a second application needs. Keep the existing Studio and
Workbench available for comparison. The proposed Catalog landing page below
is still pending.

Follow the [Pinakes expository example](../examples/pinakes/README.md)
to run the application and trace a word through the five Frames.

The Ocular API question is how a client should carry document identity,
byte positions and graph endpoints across calls. Today Pinakes makes that
connection in memory by path and row position. A search recollects all
declarations. The inline graph and quantified claim each accept at most
256 nodes or documents. There is no saved index or persistent graph.

The [Directory list](../src/graphics/list/directory.tsx) accepts display
data and links from its caller. Pinakes supplies the links, the application
host and the lookup. Model supplies the Widget, the host implementation,
the Frame APIs and the [CLI transport](../src/execution/kernel-cli.ts).
Studio uses the same [path builder](../examples/pinakes/entries.ts) for
its own declarations. Pinakes can run without importing either prior app.

For a separate compatibility check, pass trusted generated declarations
at startup. The command executes these TypeScript modules locally.

```sh
PINAKES_PORT=3388 node_modules/.bin/tsx model/examples/pinakes/server.tsx \
  model/workbench/app/components.ts model/examples/studio/app/components.ts
```

On port 3388, resolve `relation-study` as a Plugin and `catalog.grammar` as
a Component. Restart without the Studio module and repeat. Only the Workbench
path should remain from those two queries. This changes the startup inputs.
It does not uninstall a Plugin or modify a database.

**Open questions for the new Studio.** Can a second application reuse one
interactive Widget with its own action bindings? Can it install and remove a
Plugin independently of the Directory? This experiment reads declarations
in memory. It provides no persisted registration, runtime withdrawal or
service discovery.

## Where the confusion starts

At `/catalog`, [CatalogModel.workspace](../examples/studio/app/model/catalog.ts)
returns [methodCatalog()](../examples/studio/app/data/pinakes/methods.ts)
without asking the Kernel anything. The [tree](../examples/studio/app/graphics/catalog/pinakes.tsx)
starts at Studio. Choosing Operations, Frame Components or Resources finally
requests the Form Catalog. Choosing Studio opens a second inventory of Studio.

The [Studio adapter](../examples/studio/app/data/pinakes/entries.ts) supplies
Studio's identity and registry to the shared path builder. The
[host](../examples/studio/app/server/applications.ts) gives Pinakes only
[studioDataset](../examples/studio/app/data/pinakes/dataset.ts). This explains
why everything starts at `/studio`. Those paths identify one application's
declarations. They say nothing about other applications or current availability.

## Stop adding unsupported claims now

- Trace each visible claim and action to its source. Remove controls with no
  working implementation from navigation and direct routes. Preserve useful
  TSX separately. Give a broken real operation a visible failure.
- Keep declarations, observations and executions distinct. A registered
  method proves a declaration. A successful Catalog read proves discovery.
  Only an actual invocation can establish what happened on that call.
- Never replace a failed read with sample rows, a recording, a local simulation
  or an empty success. Show the failed source and allow retry. Keep snapshots
  and replay explicit, with their origin. Keep teaching material out of
  operational views.
- Preserve the Frame designers, the existing SDK and Kernel APIs, stored
  data and handwritten source. No database reset or Logic schema rewrite.

## Work in this order

1. **Catalog first.** Make the existing Form Catalog the first source at
   `/catalog`. Reuse the [Agent API](../src/sdsl/agent.generated.ts),
   [schema](../src/sdsl/form-catalog.ts) and [browser](../examples/studio/app/graphics/catalog/kernel.tsx).
   Show source, effective scope and read time. The local CLI can supply
   Operations and Frame Components. Studio's Resources view requires a
   scoped Application Server connection. Distinguish unavailable, partial,
   successfully empty and saved results. Merge Studio's Plugin tree and its
   Widgets and Actions into one Studio inspector. Keep Query and Grammar
   explicit about the Studio declarations they read.

   **Check** the same entries by type and name against a direct read using
   the same transport and scope. Disconnect that source and refresh. A
   working Studio menu must never make a failed Catalog read look successful.

2. **Directory and Plugins.** Keep [Pinakes](../examples/pinakes/index.ts)
   in TypeScript. Pass application identities and their declarations into
   the Directory. Let Studio contribute its own branch. Resolve names
   without importing Studio, React or Next. Keep the Plugin generator for
   composing applications. Installation, Directory registration and process
   activation are separate operations.

   **Check** resolution from a TypeScript process with Studio absent, using
   a second real application's declarations. Add Studio, then withdraw its
   branch. The first application's names and the Kernel Catalog must survive.

3. **Runtime.** Have Runtime report the applications actually registered
   with an [ApplicationHost](../src/execution/application-host.ts) and the
   lifecycle operations that host supports. Identify the host process.
   Today's Studio host runs trusted code in process. Verify activation,
   one real call and deactivation outside the web app.

4. **Monitor.** Use Logic's existing `recordKernel` at the calling boundary.
   Keep [Studio session controls](../examples/studio/app/server/monitor.ts)
   and tab-local Widget events scoped to Studio. Demonstrate one observed
   call outside Studio. Show the request, transport and outcome. A replay
   must remain distinguishable from a fresh call. An unobserved call is
   unknown to that Monitor.

## Removing a Studio Plugin today

Remove the selection and imports in [studio.ts](../examples/studio.ts) and
the matching [API registration](../examples/studio/plugin-api.ts). Inspect
handwritten callers, navigation, Widgets and deep links. From the repository
root, run `node_modules/.bin/tsx model/examples/studio.ts preview plugins`
to inspect the resulting sources. Run the same command with `plugins` to
apply the selection, review the diff, then run it with `check`.

The [installer](../src/generator/application/files.ts) removes obsolete
generator-owned files and refuses to overwrite edited output. Check the
removed URL and a surviving operation in the running app. This is a build
step. There is no general Directory withdrawal operation here.

## Reproduce the first check without Studio

From the repository root with the workspace dependencies and
`target/debug/tsjson_cli` available, run this read-only request.

```bash
set -eo pipefail
printf '%s\n' '{"facade":"form_eval","op":"catalog","user":{"username":"example"},"databaseId":"demo"}' |
  target/debug/tsjson_cli | node_modules/.bin/tsx -e '
import { readFileSync } from "node:fs"
import { formCatalogSchema } from "./model/src/sdsl/form-catalog"
const response = JSON.parse(readFileSync(0, "utf8"))
if (!response.ok || response.op !== "catalog") throw Error("Catalog read failed")
const { entries, datasetSource } = formCatalogSchema.parse(response.data)
console.log({ datasetSource })
for (const row of entries) console.log(row.type, row.name)
'
```

The local CLI returned 62 operations and 9 Frame Components with
`datasetSource` equal to `absent` on 27 December 2026. These counts describe
that read only. The check did not contact an Application Server, enumerate
its resources or execute any listed operation.
