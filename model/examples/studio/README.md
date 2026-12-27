# Studio · Organon Runtime and Plugins

Studio is the Application. Suppliers is its first Plugin. The Dashboard
and sidebar both read the generated [Plugin catalog](app/components.ts).
On Home, choose **Logic**, **Model** or **Agent** to open the application,
or select the question below its name to start a study. Each **Oculus Frame**
pairs the Frame with a working example from its Widget declarations.

The System menu places **Logic → Model → Agent** together above Shell.
[Model](http://localhost:3000/model) opens the local
[Kant Workbooks](../../../reality/src/logos/kant-logic/KANT-WRAPUP-STUDY-MAP.md)
at the fourfold judged object in Logogenesis. Select **Relation** and follow
Judgment, Categories, Schema and Principle to the Analogies of Experience.
This sequence is a Studio reading guide. **Workbook relations** displays the
authors’ recorded links and flags unresolved references separately.

Choose a Workbook or search its entry titles and IDs. Select a claim to
see its cited lines, labeled by source, distillation, Workbook or study note.
Model preserves the recorded review status and flags invalid ranges without
truncating them. Both [entries](http://localhost:3000/model?entry=kant-trans-principles-schema)
and [claims](http://localhost:3000/model?claim=kant-trans-principles-schema-c2)
can be bookmarked.

**[Plugin inspector](http://localhost:3000/model?plugin=model)** opens Model’s
MVC classes. Choose any installed Plugin or call `api.model.inspect({ plugin: 'suppliers' })`.
Class links open the local source. Generator markers identify generated files.
When source is unavailable, the installed names remain browsable.

Open [Agent](http://localhost:3000/agent?verse=3.27) to read the
[Kośa Workbooks](../../../reality/src/logos/kosa-logic/workbooks/README.md#read-in-studio),
trace a claim to a numbered study and draft a judgment.

## Studio Catalog

Choose **Catalog** in the sidebar and select **Studio**, or open
[Catalog → Studio](http://localhost:3000/catalog?view=studio).
Studio is a top-level catalog namespace. Its catalogs share the existing declarations.

- **Studio.Frames** lists the Design plugins and links to each Frame’s Widgets.
- **Studio.Widgets** contains one entry per `Studio.Widget` declaration.
- **Studio.ServerActions** groups declared Widget events by server action. Monitor shows recorded calls.

[Studio Catalog](app/data/pinakes/studio-catalog.ts) reads the installed Design plugins
and the Widget declarations. Each server action links back to the Widget events
that name it. Follow **Studio.ServerActions → logicframe.tokenize → Token inspector**
to see the TSX interaction and its local selection alongside the server call.

Use [Studio links](app/data/pinakes/studio-links.ts) for navigation.
`studioHref('actions')` opens the action list. `widgetHref({ widget: 'tokens', design: true })`
opens the design card. Older `?view=widgets` bookmarks and printed links still work.

### Widget design

The [Studio widget cheat sheets](http://localhost:3000/catalog?view=studio&section=widgets&sheets=1)
include a working control, an index by question, a BIBFRAME trace and a TSX
example. The [Design and MVC sheets](http://localhost:3000/catalog?view=studio&section=widgets&sheets=1#Design)
use the same [ClaimCase](app/graphics/metaframe/claim-case.tsx) widget as the
SML Designer. Selecting a case changes the TSX view of the current Design.
Editing SML rebuilds the Design and its RSX reading. Choose **Print or save PDF**
for a copy with links back to Studio.

Open [Catalog → Studio → Widgets](http://localhost:3000/catalog?view=studio&section=widgets). The catalog is a curated index
of working examples. Look up a Frame, a term such as **concordance**, or a
method such as **logicframe.wordIndex**. Each entry links to its running
example and, on a local checkout, its TSX implementation. A related API link
describes a dependency or companion operation. Monitor shows actual calls.

### The Studio.Widget type

Choose [Widget design](http://localhost:3000/catalog?view=studio&section=widgets&widget=tokens&design=1)
to read a registered design and copy its TypeScript declaration. The
[Studio.Widget contract](app/schema/studio.ts) describes the Model input and
mode, the TSX View and the Controller events. Each event stays local or names
an exported Server Function. For example, the Token inspector declares a
remote Tokenize action and a local Select token event.

The [Pinakes declarations](app/data/pinakes/widgets.ts) supply the Widget IDs
and event names checked by the Monitor hook. TSX still binds the actual
handlers. Copying a declaration creates a starting point for another design.
The Browser does not install it or execute the copied code.

### What belongs where

| Place | Responsibility | Working example |
| --- | --- | --- |
| Kernel Component | Compute reusable results and preserve source identities | [Corpus word index](../../../gds/src/collections/dataset/corpus/word_index.rs) |
| Logic and Agent SDK | Type the request and check the returned evidence | [Word index verifier](../../src/execution/corpus.ts) |
| Studio data and Model | Select a domain, interpret fields and prepare a small display model | [BIBFRAME corpus](app/data/pinakes/hub-corpus.ts) |
| Controller and parent View | Mediate events, own the selection and coordinate perspectives | [BaseFrame controller](app/controller/baseframe.ts) and [HubCorpus](app/graphics/baseframe/hub-corpus.tsx) |
| Widget | Render typed values and report the selected identity | [CountBars](../../src/graphics/chart/count-bars.tsx) |
| Pinakes | Make a working example discoverable | [Widget entries](app/data/pinakes/widgets.ts) |

The unit of design is a question a person can answer. A single Plugin can
host many widgets. A single Component method can supply many perspectives.
A Widget can also operate entirely on a local model.

Compare [Token inspector](http://localhost:3000/logicframe?study=tokens) with
[Supplier questions](http://localhost:3000/logicframe?study=suppliers).
Both use [TokenStrip](../../src/graphics/text/token-strip.tsx) with the source
text and verified UTF-8 spans from `logicframe.tokenize`. The control returns
an occurrence index. One parent shows bytes for that occurrence. The other
shows the lowercase word passed to the grammar or explains its omission.

### A Widget between client MVC and server MVC

On the Agent side, think of a server-backed Widget as a **Client–Server MVC
transducer**. A Designer specifies what an interaction means, which Component
can answer it and what evidence should appear. Studio takes care of the call
and the return. A useful design question is **does this event need new
evidence, or can we show another aspect of what we already have?**

Follow [Token Inspector](app/graphics/logicframe/token-inspector.tsx) through
three events.

| Designer action | Client MVC in TSX | Server MVC in Studio |
| --- | --- | --- |
| Open the inspector | Render the source editor and the available actions. | [LogicFrameController](app/controller/logicframe.ts) loads the [Model](app/model/logicframe.ts) and passes it with the actions to [LogicFrameView](app/view/logicframe.ts). |
| Choose **Tokenize** | Submit the text. Display the checked spans or the error. | The [Server Function](app/(controller)/logicframe/actions.ts) calls the Controller. The [Plugin API](app/server/plugin-api.ts) delegates to `collections.logicframe.language.tokenize`. The [Agent verifier](../../src/execution/language.ts) checks each span against the input. |
| Select the second **café** | Keep the same result, change the selected occurrence and redraw the bytes. | No call. The existing spans already distinguish the two occurrences. |

Follow the same exchange in reverse. Monitor records
`gds.collections.language.tokenize`. The request and Kernel reply both
carry `language.tokenize`. [Pinakes](app/data/pinakes/runtime-contract.ts)
uses the [Component registration](../../../logic/src/schema/collections.ts)
to find the Studio method `logicframe.tokenize`. Several Widgets can share
that method. The activity ID identifies the particular interaction.

React’s [`'use client'`](https://react.dev/reference/rsc/use-client) marks
the module boundary at the [LogicFrame graphics entry](app/graphics/logicframe/index.tsx).
The inspector inherits that boundary. The remote proxy is the reference to
the [`'use server'`](https://react.dev/reference/rsc/use-server) function
`tokenize`. The local callback `onSelect` stays in the browser.

For future SML designs, describe the event, operation, result and selection
that survives a change of View. TSX can present the interaction and RSX could
compose server operations. Today the example uses explicit TypeScript
bindings. A general Component Bus and a server RSX interpreter remain design
ideas.

### Build one

1. **Name the question and the evidence.** For example, how many Hubs mention
   Hegel? Keep the source field and Hub ID on every occurrence. A change of
   projection can change the count.
2. **Give related views one owner for their state.** In [HubCorpus](app/graphics/baseframe/hub-corpus.tsx),
   fields, language, word and page determine the selection. Selecting a bar
   changes the word and resets the page. Opening a Hub preserves the query.
   In [SML Designer](app/graphics/metaframe/sml-designer.tsx), the schema is
   the shared object. Changing perspectives preserves the draft.
3. **Define the smallest typed interaction.** A count bar receives ordered
   rows with a stable ID, label and count, the selected ID and an
   `onSelect(id)` callback. The concordance uses words as IDs. The
   [widget catalog](app/graphics/catalog/widgets.tsx) uses Frame IDs. The
   parent owns both the data and the meaning of selection.
4. **Choose the execution boundary.** Keep domain-specific TSX under
   `app/graphics/<plugin>` and data preparation under `app/data/<plugin>`.
   Pinakes owns cross-Plugin Directory and bibliographic data. For a new
   Kernel operation, add the Logic contract, Agent verification and a real
   consumer. Existing recordings or a client-side transformation often
   suffice. Move a control into [shared graphics](../../src/graphics/README.md)
   when another consumer can use the same interaction.
5. **Make the result inspectable.** Distinguish a recording, local calculation,
   Kernel response, external calculation and unchecked export. Preserve
   refusals. A sample agreement, a polynomial identity and a HOL theorem
   answer different questions. Replace stale results when inputs change.
6. **Register the example.** Add an entry in [widgets.ts](app/data/pinakes/widgets.ts).
   Include the question, an installed Frame, a stable ID, the query that opens the example,
   the TSX file stem and function name, and the input, action and expected
   observation. Both directions of related method links come from this entry.
   This leaves Plugin generation and Kernel dispatch unchanged.

### Review a change

- Open the example directly and reload it. Check that switching perspectives
  preserves the object. Give controls accessible names, keyboard operation,
  and a readable narrow layout. Keep a visible value beside a visual encoding.
- Exercise an empty selection, invalid input, a failed request and retry where
  applicable. A late response should never replace the current selection.
- Check one answer independently. For Hegel, excluding catalog headings
  changes three mentions to two while preserving both Hubs.
- Run the [catalog checks](../../test/studio-browser.test.ts) and
  [graphics tests](../../test/ui-components.test.tsx). Check the Plugin
  in a browser, including the links to source and methods. The catalog
  checks resolve declarations and source locations. Browser checks establish
  that the intended controls actually appear.

## Where to change a Plugin

Studio is in the TypeScript Agent layer. **MVC is the Seer. Data and Graphics
are the Seen.** The Plugin selects the object, coordinates the interaction
and presents a perspective on it. A Widget can change perspective while
keeping the same object and evidence.

Each [installed Plugin](app/components.ts) has three classes under the same
file name. For example, follow DataFrame through these files.

| Class | Responsibility |
| --- | --- |
| [DataFrameModel](app/model/dataframe.ts) | Select recordings and prepare the requested lesson and example. |
| [DataFrameView](app/view/dataframe.ts) | Render the [graphics](app/graphics/dataframe/index.tsx) with the supplied input and route. |
| [DataFrameController](app/controller/dataframe.ts) | Receive the request, select the Model and View, bind Collect and handle its invocation. |

Use a Model method called `load` when the page needs initial data. Each Model
defines the operations it needs. [GraphFrameModel](app/model/graphframe.ts)
loads just the transport label. [AnalyticsController](app/controller/analytics.ts)
opens the View with two actions. Only a later interaction invokes
[AnalyticsModel](app/model/analytics.ts) through the Plugin API.
[SupplierModel](app/model/suppliers.ts) has record operations including
`list`, `find`, `save` and `remove`.

Keep shared infrastructure in [app/server](app/server). For example,
[withApi](app/server/with-api.ts) binds the session and Monitor to the
[Plugin API](app/server/plugin-api.ts). Dashboard and Runtime are host pages.
They use their graphics directly. The [boundary tests](../../test/runtime.test.ts)
check the MVC files against the Plugin list and follow the Next handlers to
their Controllers.

### Data function libraries

Organize Data functions by subject, alongside the corresponding Graphics.
Give each function a named operation with typed inputs and an inspectable
result. Keep the source of a value visible. A recorded request, a returned
result and an Agent verification answer different questions.

| Data function | Input and result | Consumer |
| --- | --- | --- |
| [widgetActivity](app/data/monitor/widget-activity.ts) | Apply one event to the ordered history of Widget actions. | [MonitorPanel](app/graphics/monitor/panel.tsx) |
| [activitySelection](app/data/monitor/widget-activity.ts) | Select an action and match its ID to zero or more Kernel calls. A local selection has none. | [WidgetTimeline](app/graphics/monitor/widgets.tsx) |
| [observeCall](app/data/monitor/frame-observation.ts) | Read a Kernel exchange and report the available facts about the request and result. | [StudioMonitor.detail](app/server/monitor.ts) |
| [summarize](app/data/suppliers/locations.ts) | Group addresses, count pairs and select the record IDs for one page. | [overview](app/data/suppliers/dashboard.ts) |

Studio owns the design of **RSX** as a language for Data functions. The
[MetaFrame reader](app/data/metaframe/rsx.ts) already evaluates a specific
language of studies. A general RSX protocol for these libraries remains a
design question. The functions above run as TypeScript today.

### Follow a Plugin request

To write a MetaFrame experiment, start with [the SML examples](app/data/metaframe/index.ts).
The [Model](app/model/metaframe.ts) selects `functionExample()` for
[`?study=rsx&example=functions`](http://localhost:3001/metaframe?study=rsx&example=functions).
In the Designer, replace `(x ∪ y) ∖ (x ∩ y)` with `x & y`. The number of
marking patterns where the two definitions disagree falls from 6 to 2 out of 16.
The [reader](app/data/metaframe/rsx.ts) evaluates the source against the
[observations](app/data/metaframe/sets.ts). Edit the [graphics](app/graphics/metaframe/rsx-designer.tsx)
to change how the results appear.

For example, to change what happens when someone edits a supplier, open
[SupplierController.editForm](app/controller/suppliers.ts). The
[Next edit page](app/(controller)/suppliers/%5Bid%5D/edit/page.ts) passes it the
supplier ID. The Controller checks the Plan, loads the record and displays
the [SupplierView](app/view/suppliers.ts). The [save action](app/(controller)/suppliers/actions.ts)
calls `SupplierController.save`, which handles validation errors and redirects.

For DataFrame, [DataFrameController.display](app/controller/dataframe.ts)
calls `DataFrameModel.load(request)` and attaches the [Collect action](app/(controller)/dataframe/actions.ts).
The graphics entry describes that combined input as `DataFrameInput`.
The Model owns `DataFrameData` and has no dependency on the action.
`DataFrameController.collect` dispatches the operation using the current session.
Edit the [workspace](app/graphics/dataframe/workspace.tsx) to change its presentation.

The Plugin declaration names the Controller class. Its file is
`app/controller/<plugin-id>.ts`. The installer checks that this file exists
and belongs to Studio. TypeScript checks the named export and its methods.
The generated Plugin pages and Views carry a header identifying their owner.

## Start Studio

Install the workspace dependencies first. Studio has its own lockfile.
From the repository root, install Studio and generate its Prisma client.

```sh
cd model/examples/studio
corepack pnpm install --frozen-lockfile --ignore-workspace --ignore-scripts
corepack pnpm db:generate
```

Suppliers and its dashboard use PostgreSQL. Set `DATABASE_URL` in the shell
to an **empty local development database dedicated to Studio**. The following
commands apply the schema, add six example Records and start the server.
`db:push` changes the selected database. Other Plugins can run without a
database connection.

```sh
corepack pnpm db:push
corepack pnpm db:seed
corepack pnpm dev --port 3001
```

Open [Suppliers](http://localhost:3001/suppliers).
Expand **Component design · SDSL** below the table to inspect the Model,
Features, Plans and React components. The [context endpoint](http://localhost:3001/suppliers/context)
returns the design and Agent context without supplier rows.

## Runtime Browser

Open [Runtime](http://localhost:3000/runtime) to follow Studio’s installation
from its Application Idea to the generated Plugin catalog and API bindings.
Each installed module opens its source file. Search by method, directory path
or Kernel model, or select a Plugin. The selected method has a shareable URL,
for example [baseframe.collect](http://localhost:3000/runtime?method=baseframe.collect).
Its binding opens the generated TypeScript line. Inspect MVC opens the Plugin
in Model. Frame collectors also link to their examples in Monitor.

Choose **Code map** to follow a Plugin or a concern across packages.
The [Studio review](CODE-REVIEW.md) gives a guided reading and the open findings.
From a selected Monitor exchange, **Browse code** opens the matching contract
in a separate tab. The link carries only the model ID. Shared Form operations
can appear in several Plugin methods.

**Source** searches paths in the local Organon Git checkout. It includes
uncommitted source files in the project directories. Open a file, select
a line number and save the file or line in **Bookmarks**. Bookmarks stay
in local storage for this browser and Studio address. Edits can move the
code under a saved line number.

The reader is read-only and intended for localhost. It uses the [source
index](app/server/source.ts) and skips symlinks, hidden directories and
files larger than 512 KiB. The [map](app/data/pinakes/code-map.ts) associates
source anchors with the installed Plugins. The [browser tests](../../test/studio-browser.test.ts)
check those anchors and method names against the checkout.

## Inspect Suppliers in Prisma Studio

In a second terminal, run this from `model/examples/studio`.

```sh
corepack pnpm db:studio
```

Open [Prisma Studio](http://localhost:5555) to browse the Supplier table,
explore the Visualizer or use the SQL console. The command connects to
`organon_studio` as your current OS user through `/var/run/postgresql`.
It overrides `DATABASE_URL` for Prisma Studio only. Edits affect the local
database immediately. To use another port, run `PRISMA_STUDIO_PORT=5556 corepack pnpm db:studio`.

## Organon Catalog

### Grammar · Follow the owner of a name

Open [Catalog → Grammar](http://localhost:3000/catalog/grammar). Type a name
or choose one from **Browse names**. The [FeatureGrammar](app/data/pinakes/grammar.ts)
takes its vocabulary from the installed Plugins, their local Components
and their API methods. The grammar itself is the Component `catalog.grammar`.

1. Start with `suppliers.dashboard`. Select a chart edge to read the rule
   that produced it. The two children of the complete Entry must agree on
   the same owner. **Open component** follows the declared route.
2. Try `catalog.dashboard`. Both words exist, but the owner features disagree.
   Try `supplier-dashboard` to see a lexical failure instead.
3. Try `baseframe.collect`. Five Plugins supply a method called `collect`.
   Only one owner agrees. Switch from **Bottom up** to **Top down** to
   compare filling spans by width with requesting cells from the start rule.
4. **Check with Kernel** sends the same productions and tokens through
   `language.parse`. Studio compares the complete feature readings with
   the independent Rust reader. No selected method is invoked by parsing.

A Studio Plugin ID contains only lowercase ASCII letters. The [Suppliers
declaration](suppliers.ts) supplies a set of local Components. Each gets a
page beneath the Plugin route and a handler on its Controller. The dashboard
uses `suppliers.overview`. It has no separate Plugin, MVC classes or navigation
item. Component and method names must be distinct within a Plugin.

### Logic · Inspect a Form and its compiler

[Logic](http://localhost:3000/logic) opens a read-only
simulation on the local Studio server. The [reader](app/data/pinakes/workbooks.ts)
loads the source-guided chapter Workbooks directly under the nine divisions of
[Being, Essence and Concept](../../../reality/src/logos/hegel-logic). Each entry
supplies a candidate Form. The Workbook retains its claims and review status.
The Logic Plugin owns the MVC interface. Catalog still forwards existing links.
The compiler runs in Studio and returns
a candidate relation for inspection. Generating TypeScript in
`logic/src/compiler` and supplying the [dialectical Form engines](../../../logic/src/relative/form/dialectic/)
remain future work.

1. Start with **Ground**. Expand the source claim to read the cited lines.
   Follow the relation to concrete existence or select another relation.
2. Open **Compiler Form** to see the productions used by the
   [Logic Compiler](app/data/pinakes/logic.ts). **Resolve references** checks
   the named Workbook, entry identities and cited claim IDs. Change a target
   claim and inspect the feature chart. **Restore cited claims** restores the original input.
3. **Examine warrant** shows what the binding establishes. The simulation
   leaves logical necessity open. **Inspect references** lists pending links
   and rejected references separately.

### Logic · Test an inference

Open [Induction](http://localhost:3000/logic?study=concept/subject/syllogism/SYLLOGISM-PART-B-WORKBOOK.md).
Follow **Measure** and **Law** to compare what a coefficient, an observed
regularity and a proof of necessity each contribute. The two sample rules
use invented values. These studies are Organon readings awaiting review.

Withdraw `syllo-ref-b-003-c3` and open the uncited passage. The link to
Analogy survives while the two references to the presupposition lose a
claim. Restore it to see the original coverage. The same local operation
is available through the generated API.

```ts
await api.logic.inference({ entry: 'syllo-ref-b-003', without: 'syllo-ref-b-003-c3' })
```

[Reality](../../../reality/src/logos/hegel-logic/inference.ts) reads the
Workbooks and checks the source ranges. The [Logic processor](../../../logic/src/relative/inference.ts)
reports direct references and uncited lines within the selected Part entry.
An uncited passage is a question for the reader. Full coverage leaves the
warrant open. The operation never edits the Workbook.

### BIBFRAME · Follow a contribution

Open [BaseFrame → Tools → BIBFRAME](http://localhost:3000/baseframe?study=bibframe)
from Catalog. The recording covers the Library of Congress Hubs sample in
[Step 16](../../../gds/src/collections/dataset/base_frame/FLOWQUERY-ROADMAP.md#16--rdf-into-native-baseframe-gql).

1. Start with **Wisdom of the Buddha**. Compare the variant title with the
   catalog title, the language tag and the citation. **Graph** shows which
   relationships supplied those values. The translation points outside the
   sample. Follow the external link to open that record at the Library.
2. Choose **Dharmasaṅgraha. English.** and follow **Translation of**. Both
   Hubs are present here. Follow **Translated as** in the other direction or
   use **Back to previous record** to recover the previous search and page.
   Browse the four Hubs linked to the same Agent in this sample.
3. Search for **Hegel** or **Mathematics**. Try **English language tag** to
   restrict results to the 1,616 Hubs with an explicit English language Link.
   Studio translations are labeled separately. An English title alone says
   nothing definite about the language of the work.
4. Open **Identifiers and BaseFrame paths** for the local Node and Link IDs.
   **Schemas** gives the source tables and the contribution query result.
   **RSX · RustScript** shows the [typed query](../../../gds/examples/dataset_bf_rdf.rs).
   [Studies](http://localhost:3000/baseframe?study=studies) compares path and Hub counts.

The [catalog index](app/data/pinakes/hubs.ts) searches all 21,809 Hubs,
including 6,740 without a matched Agent. Names come from selected authority
labels or the name portion of a MARC heading for a sole primary contribution.
Other contributors retain their IDs. The heading is a display aid. Hub and
Agent identities come from the graph.

In **Source and verification**, **Collect & verify** runs the fixed Rust example on localhost and compares
its schemas, totals and contributing paths with the saved study. Build it
from the repository root with `cargo build --locked -p gds --example dataset_bf_rdf`.
The recording works without the binary. This study reads Parquet directly
and keeps the graph on the server. The inline GQL editor has separate limits.

### BIBFRAME · Corpus

Open [Hegel in context](http://localhost:3000/baseframe?study=bibframe&view=corpus&word=Hegel).
The catalog recording supplies 72,565 text entries from 21,809 Hubs. Each title,
variant, MARC heading and citation is a separate Corpus document. The first
visit runs the Rust `collections.logicframe.corpus.wordIndex` operation once
per field. Build `cargo build --locked -p gds --bin tsjson_cli` from the
repository root for local use. Studio caches the index in the server process.

1. Hegel occurs three times on two Hubs. Deselect **MARC headings** to see
   why the number of mentions falls while the Hub count stays the same.
2. Choose **Mathematics** with all fields selected. The index finds 28
   mentions on 13 Hubs. Masking the MARC subfield code in `$tMathematics`
   makes the word searchable and preserves its original UTF-8 byte offsets.
3. Select a frequency bar for a new concordance. The chart ranks words with
   four or more letters. Search also accepts shorter words and numbers.
   **Only Hubs tagged English** uses the catalog language Link.
4. Open a Hub to see its contributors and Graph, then use **Back** to
   return to the same page. The highlighted source text excludes Studio
   translations. Inspect the [Component contract](http://localhost:3000/catalog?method=logicframe.wordIndex)
   for the document and position formats.

### Follow one method

Start in [Runtime](http://localhost:3000/runtime). Choose **BaseFrame** and
alternate between **compile** and **collect**. Compilation stays in Studio.
Collection crosses into the Kernel. The three panels give the names to
look for at each boundary.

```text
Directory path               Plugin API          Kernel model
/studio/baseframe/collect → baseframe.collect → gds.collections.baseframe.collect
```

[Catalog → Directory](http://localhost:3000/catalog?method=baseframe.collect)
reads the installed method declarations. Search for a Directory path,
a method, a Direct API or a related Kernel model. Each example is a declared input.
This view works independently of the FormServer connection and saved snapshots.

| Method group | Studio method | Kernel model |
| --- | --- | --- |
| [Direct Compute](http://localhost:3000/catalog?set=algorithms) | `algorithms.degreeCentrality` | `gds.algorithms.degree_centrality` |
| [Direct Collect](http://localhost:3000/catalog?set=collections) | `logicframe.tokenize` | `gds.collections.language.tokenize` |
| [Direct Form](http://localhost:3000/catalog?set=form_eval) | `analytics.query` | `gds.form_eval.preview` and, after successful preparation, `gds.form_eval.evaluate` |

Logic builds the model ID from the application and the complete operation.
For example, `language.tokenize` stays together as a single operation.
The Directory lists the methods that can use each address. Monitor records which
calls occurred during a particular Widget interaction.

In [Monitor](http://localhost:3000/monitor?method=metaframe.collect), choose
**Pause** and **Collect example**. Which Features has the Model proposed?
Choose **Step** and compare the proposals with the admissions and refusals.
Choose **Resume** before running another example. Only installed Frame collector
examples are available here. The server supplies the input and the selected
Workspace draft stays untouched.

For a second experiment, minimize the connected Monitor and collect
[Method counts](http://localhost:3000/catalog?view=gql&query=counts).
Reopen Monitor and compare **Returned rows** with **Contributing paths**.
Expand the GQL to find the grouping key. The request identifies a Kernel
contract. Several methods can share it, and a replay reuses a recorded reply.
The Agent checks the reply separately after the wire returns.

### Directory Dataset

Studio builds the
[graph](app/data/pinakes/dataset.ts) from installed Plugins, local Components,
methods, MVC source paths, Widgets and their declared actions. Paths distinguish
the API method `/studio/baseframe/collect` from the server action
`/studio/baseframe/actions/collect`. Follow either link back to Directory GQL.

Build the [Rust study](../../../gds/examples/dataset_pinakes.rs) from the
workspace root. Run the optional CLI commands from the Studio directory.

```sh
cargo build --locked -p gds --example dataset_pinakes
cd model/examples/studio
corepack pnpm pinakes --dataset
corepack pnpm pinakes --dataset --save
```

The local Studio server passes the current graph to a fixed native executable.
A named `pinakes` Dataset holds the Nodes, Links and three live Frame artifacts.

- BaseFrame follows each directed Link and preserves its identity and Path.
- MetaFrame compares the declared owner with the source of a containment Link.
  For a Widget reference it compares the declared name with the destination.
- LogicFrame admits the resulting Boolean Feature over one Corpus Document
  per Link. Each Document records both endpoints and the declaration. The
  sentence `all x.Agrees(x)` ranges over these declarations. Execution of
  a Widget or a Kernel operation needs separate evidence.

Studio checks every result against its original Link and Corpus source hash.
Browsing leaves the checkout unchanged. Each `--save` writes a separate
verified stage under `target/pinakes/studio-*/.frame`. This preserves the
Frame records for inspection. Live objects last for one native run.

### Registry and coverage

[Pinakes](app/data/pinakes/index.ts) compares Studio declarations with a
Catalog observation. The Registry identifies each installed Plugin and its
registered API methods. The first coverage study asks which operation and
mode each Shell workflow step and each Algorithms method requires.
The CLI uses the recorded Shell inventory. A match establishes that the
recording lists that mode. It says nothing about permission or success at runtime.

Open [Catalog → Directory → View in GQL](http://localhost:3000/catalog?view=gql).
**Entries** starts at `/studio`. Choose [Algorithms](http://localhost:3000/catalog?view=gql&entry=/studio/algorithms)
and then **pageRank**. The first query follows `CONTAINS` down to the methods.
The second follows it back to the parent Plugin. The [Directory paths](app/data/pinakes/entries.ts)
come from installed declarations. A path such as `/studio/algorithms/pageRank`
and its API name `algorithms.pageRank` identify the same method in different ways.

**Registry** follows each Plugin to its methods via `PROVIDES`. **Coverage**
matches a requirement to a listing in the recorded Shell. Each view shows the
GQL pattern and TypeScript preview. **Collect** runs the underlying BaseFrame program
and checks every returned path against that preview. Select a cell to trace
the bound Nodes and Links. In Coverage, omit a listing to change the graph
while keeping the query fixed. Choose **None** to restore the recording.

[Method identity](http://localhost:3000/catalog?view=gql&query=methods)
projects eight matching entries to two names or four Plugins. Collect
**Counts by Plugin** to check the declarations against the Kernel.

### Edit Directory GQL

Open [Registry](http://localhost:3000/catalog?view=gql&query=registry)
and try this query. Use **Collect** or Ctrl/⌘ + Enter. Select a result cell
to see which Nodes and Link produced it.

```gql
MATCH (p:Plugin {id: "algorithms"})-[:PROVIDES]->(m:Method)
RETURN p.id AS plugin, m.id AS method
```

The [BaseFrame reader](../../src/sdsl/baseframe/gql.ts) accepts a single
read-only MATCH, optional WHERE, RETURN, ORDER BY and LIMIT over the active study's inline graph. **Graph
fields and GQL syntax** lists the available labels, types and properties.
Use named Nodes, optional labels and quoted id filters. Links may be named
or anonymous and must have a direction. In **Entries**, choose **Try two hops**
and **Collect**. This follows both CONTAINS Links from Studio through each
Plugin to every method. **Reset** restores the selected entry's query.
A bare variable returns its id. A property without AS gets a column name
such as `m_id`. Aggregation and updates are outside this subset.

Open [Shared methods](http://localhost:3000/catalog?view=gql&query=shared).
Choose **Collect**, then select a result cell to see the values compared
by `WHERE a.name = b.name` and both Method identities. Try adding
`AND b.name = "collect"` to the WHERE line and collect again. **Reset**
restores the original query and the independent TypeScript preview.

Use `=` or `<>` for equality or inequality, and `<`, `<=`, `>` or `>=` for
numeric comparisons. Combine up to eight comparisons with AND.
[Step 13](../../../gds/src/collections/dataset/base_frame/FLOWQUERY-EXPRESSION-PARITY.md#inline-where-comparisons)
describes the BF equivalent, null handling and FlowQuery checks.

[Distinct Plugins](http://localhost:3000/catalog?view=gql&query=distinct)
keeps the Shared methods walk and changes the end of the query.

```gql
RETURN DISTINCT q.name AS plugin
ORDER BY plugin ASC
LIMIT 3
```

Choose **Collect** and switch between **Path 1** and **Path 2** to see
which methods contributed to the selected Plugin. Change `ASC` to `DESC`
or raise the limit to 4. DISTINCT groups the entire output tuple. Adding
`, b.name AS method` to RETURN therefore separates the two methods again.
Use multiple sort keys for ties, for example `ORDER BY plugin, method DESC`.
After DISTINCT each sort key must appear in the projection.
[Step 14](../../../gds/src/collections/dataset/base_frame/FLOWQUERY-EXPRESSION-PARITY.md#ordered-directory-results)
explains the binding groups and BF script.

[Step 15 · Method counts](http://localhost:3000/catalog?view=gql&query=counts)
groups the same matches by Plugin. Choose **Collect**, select DataFrame's
count and compare the Method ids on **Path 1** and **Path 2**.
[Exemplar 034](../../../gds/Doctrine/EXEMPLARS/dataset/034-baseframe-gql.md#in-studio-what-does-the-2-mean)
explains what each path contributes. See [grouped WITH](../../../gds/src/collections/dataset/base_frame/FLOWQUERY-EXPRESSION-PARITY.md#inline-grouped-with)
for the equivalent BF script.

In [Entries](http://localhost:3000/catalog?view=gql), choose
**Find collect** and **Collect**. Change the method name to `compile` and
collect again. Select a row to inspect both Links.

```gql
MATCH (s:Application)-[a:CONTAINS]->(p:Plugin)-[b:CONTAINS]->(m:Method {name: "collect"})
RETURN p.name AS plugin, m.key AS method, m.id AS path
```

Any Node can require multiple exact values, for example
`(m:Method {name: "collect", key: "baseframe.collect"})`. Use strings,
numbers, booleans or null matching the source columns. In BF scripts chain
`with_property("name", "collect")` on a Node. Use `with_identity` for its id.

Custom queries show their projected columns before collection. The Agent
checks returned bindings and values. Only the study query also compares the
complete result with its independent TypeScript preview. Changes clear the
previous result. Studio keeps a separate session draft for each query
and Directory entry path. **Reset** restores the current study query.
The **Original BaseFrame script** includes the source tables. **Compiled
BaseFrame · TSJSON** shows the current pattern and projections.

### Pinakes CLI

From `model/examples/studio`:

```sh
corepack pnpm pinakes --registry
corepack pnpm pinakes
corepack pnpm pinakes --without pagerank@mutate --check
```

The last command removes one listing in memory. The referrals workflow
loses its first requirement while `algorithms.pageRank` still finds
`pagerank@stream`. Try `--without wcc@stream` to see two affected consumers.
Neither experiment executes a workflow or edits the recording.

Use `--check` on either study to compare the TypeScript result with the
paths returned by the [BaseFrame Kernel](app/data/pinakes/baseframe.ts).
The check uses the same Collections transport as Studio. To inspect the
graph yourself, run `corepack pnpm --silent pinakes --script` or
`corepack pnpm --silent pinakes --registry --script` and paste the output into
[BaseFrame](http://localhost:3000/baseframe). Select **GQL** to inspect the
pattern and **Collect** to see the matching paths. The coverage graph
includes only the capabilities required by the study. A missing listing
leaves its requirement in the input graph but removes its matching path.

## Catalog

[Catalog](http://localhost:3000/catalog) opens on the Directory view. The
tree follows Studio → Plugin → Component or Method. Sections organize the display and
leave Directory paths unchanged. Select a Plugin for its members, then a
method for its example, source, related methods and Kernel contracts.

**Map and Matrix.** Each band in the map represents the methods of one
Plugin with one declared source. Select the band or its count in the
[Matrix](http://localhost:3000/catalog?display=matrix). For example,
[BaseFrame × Recording](http://localhost:3000/catalog?plugin=baseframe&source=Recording)
contains the walks and surprisal studies. The radial diagram in the
header has one spoke per Plugin and one dot per method. Gold dots mark
the five Frame collectors with runnable Monitor examples.

**Compare two relationships.** The five Frames share the name `collect`.
Each has its own Kernel contract. By contrast,
[Shared contracts](http://localhost:3000/catalog?set=shared) includes
`catalog.preview` and `analytics.query` because both can use
`gds.form_eval.preview`. The Directory describes declared relationships.
Use Monitor to inspect a particular exchange.

### FormServer

[FormServer](http://localhost:3000/catalog?view=form) retains the read-only
operation and resource browser. Opening the Directory does not run a
FormServer request.
The [Next page](app/(controller)/catalog/page.ts) calls the
[Controller](app/controller/catalog.ts) named in the [declaration](catalog.ts).
The Controller displays the [View](app/view/catalog.ts).
Studio owns the [Model](app/model/catalog.ts), [Zod schema](app/schema/catalog.ts)
and [React components](app/graphics/catalog). Search and filtering operate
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

On localhost, [Frame Components](http://localhost:3001/catalog?view=form&group=components)
can also read driver schemas through `tsjson_cli` without an Application Server.
This one-shot process only supplies Component declarations to the view.
Session resources and saved catalogs still use the server.

## Plugin API

The [external CLI](#preview-and-regenerate) installs the selected Plugins
and checks the generated files. Studio runs from those files.

For a server-side caller in Studio, the [server bindings](app/server/plugin-api.ts)
create the [generated API](app/api.generated.ts).

```ts
import { studioApi } from '@/server/plugin-api';

const api = studioApi();
const manual = await api.shell.operations({ name: 'pagerank' });
const selection = await api.dataframe.selection({});
```

All five Frame Plugins compile and collect inline programs.
DataFrame, BaseFrame and MetaFrame also read recorded studies.
The [Collections Application](../../../gds/src/applications/collections/README.md) describes
how the Agent and Rust routes are generated from the same Logic declarations.
The five Form operations under
`api.catalog` that use Absolute Logic require an explicit
`studioApi({ kernel })`. They validate the original TSJSON, preserve
omitted fields for the Kernel and return the Agent projection with its
source. Pass a connected Monitor as `studioApi({ monitor })` to inspect or
control that session. Supplier methods use Studio's Prisma Repository.

### Register a Plugin API

1. Add the Plugin to [Studio](../studio.ts) and name its Controller in the Plugin declaration. Register its
   methods under the same id in [plugin-api.ts](plugin-api.ts). Each method
   declares a source, description, request schema, response schema and example.
2. Use `operation` for a normal Model method, `wireOperation` to preserve the
   submitted Form payload, or `inspectorRead` to explicitly allow a local read.
3. Bind the methods in [the server API](app/server/plugin-api.ts). Keep
   credentials and execution ports out of the request payload.
4. Regenerate Plugins, run `check`, then run `corepack pnpm typecheck` in
   Studio. Installation checks the two sets of Plugin ids. TypeScript checks
   the bindings and the generated API validates requests and responses.

## Monitor

Catalog declares what Studio can do. [Runtime](http://localhost:3000/runtime)
shows how Studio installed those declarations. [Monitor](http://localhost:3000/monitor)
shows what happened during an interaction. Start from any of the three and
follow the same names through a running example.

### Choose what to watch

| Start in Catalog | What Monitor records | Who shares it |
| --- | --- | --- |
| [Studio → Widgets → Token inspector](http://localhost:3000/catalog?view=studio&section=widgets&widget=tokens) → **Watch in Monitor** | Instrumented actions for this Widget, including local selections | This tab |
| [Studio → Server actions](http://localhost:3000/catalog?view=studio&section=actions) → **Watch in Monitor** beside `logicframe.tokenize` | Only Widget events bound to this Server Action | This tab |
| [Catalog → Directory → logicframe.tokenize](http://localhost:3000/catalog?method=logicframe.tokenize) → **Watch Kernel calls** → **Apply watch** | Calls matching `gds.collections.language.tokenize` on the Studio wire | The browser session |

Open **Monitor** at the bottom right of any local Studio page or use the
[full inspector](http://localhost:3000/monitor). First opening starts both
Widget recording and the Kernel connection. Minimizing keeps both active.
The two status buttons show the current selections and switch views.
The Studio and Kernel selections are independent. Changing either affects
new activity and keeps the earlier history.

**Studio** reads the [Widget declarations](app/data/pinakes/widgets.ts).
Choose **All instrumented Widgets**, one Widget or a declared Server Action.
**Stop recording** affects only this tab's Widget history. **Disconnect wire**
ends this tab's Kernel subscription. These choices survive reloading and
reopening Monitor in the same tab. Use **Start recording** and **Connect wire**
to restore them. The tab stores preferences in session storage.

**Kernel** reads the [method directory](app/data/pinakes/methods.ts).
A link from Catalog or Runtime proposes a method. Review the models and
choose **Apply watch** in the full inspector to change the shared session.
Use **All Kernel calls** to reset it. Resume before changing the watch.
The server checks the [application address and contract](app/data/pinakes/runtime-contract.ts)
when each call arrives. Other calls run normally, bypassing recording and
Pause. A Frame example must match the active watch. Explicit **Mock preview**,
**Live catalog** and **Replay** commands always enter Monitor.

A shared contract limits what we can infer. For example, both
`analytics.query` and `catalog.preview` can issue `gds.form_eval.preview`.
Either method's watch can capture that request. **Related Pinakes methods**
lists possible callers. To follow a particular interaction, use the action
ID linking the two histories.

### Studio · Widget actions

Open [Studio Monitor](http://localhost:3000/monitor?view=studio) and use its
links in the same tab. Start with the Designer's action and follow it across
the client and server. A single action can have several Kernel requests.

| Try this | What the Studio history shows |
| --- | --- |
| Token inspector → Tokenize, then select the second café | One server action linked to one Kernel request, followed by a local TSX selection |
| Supplier questions → Read question, then Run in Oculus | Two Language requests for the first action. The second repeats them, collects a MetaFrame and runs Form preview and evaluation |
| SML Designer → change perspective or pick an input | A local event. Editing the draft reports the reading when the editor loses focus |
| SML Designer → Run Maxima | A server round trip to a local process with no Kernel dispatch |

Select **Inspect in Kernel** to see a linked request. **Back to Widget action**
returns to its context. The action status covers the server round trip. A
Widget can reject a result even when the Kernel returned successfully.

The [Widget recorder](app/graphics/monitor/widgets.tsx) observes explicitly
instrumented events. Its [history](app/data/monitor/widget-activity.ts) keeps the
last 64 action summaries in tab memory. Reloading clears them. **Stop recording**
and **Clear events** apply to this history only. Source text stays out of
these summaries. Kernel request details can contain the original input.

To instrument a Widget, set `monitored: true` on its declaration and use
`useWidgetMonitor(widgetId)` with the Pinakes entry ID. Call `local` in
the user handler or wrap the Server Function with `rpc`. For Kernel work,
forward the optional action ID through the Controller to `withApi`. The
Monitor matches IDs within the session. Unlinked, cleared or evicted requests
cannot be inferred from timing or method names.

### Kernel · Requests

The [Monitor session](app/server/monitor.ts) observes requests routed through
its Kernel port. This includes **Absolute Form** and **Collections** calls
from all five Frames. To try the steps below, select **All Kernel calls**.
Live, mock and replay identify the source of each exchange. Relative Form
and Core have no instrumentation here yet.

1. Choose **Pause**, then **Mock preview**. Inspect the Contact request
   before dispatch. This example works without a Kernel or database.
2. **Step** releases the oldest held request and leaves the wire paused.
   Inspect **Response** and **Trace** to see the reply and paired events.
3. **Replay** uses the recorded exchange and preserves its original source.
   **Cancel** drops a held request. **Resume** releases all held requests.
   Controls cannot recall a request already sent to the Kernel.
4. With the Application Server configured as above, choose **Live catalog**
   or refresh Catalog, Last snapshot or Shell. The wire observes their
   Form calls after connection. Recorded Shell data generates no live calls.
5. On DataFrame, choose **Pause** and then **Collect**. Inspect the program
   in `gds.collections.dataframe.collect`. **Step** sends it to Rust. Inspect
   **Response** for the columns, rows and plans, then **Resume**.

### Session lifetime and data

The [wire controller](app/controller/monitor.ts) accepts local, same-origin
requests. It streams summaries over `/monitor/wire` and fetches the selected
exchange on demand. The server owns credentials and scope. Requests, replies
and traces may include source text and application data. Review them before
sharing a screenshot or trace.

An HTTP-only cookie identifies a session in one Studio process. Its watch,
Pause, controls and history are shared. While any tab stays connected,
calls from other tabs with that cookie can still be recorded or held.
The last disconnect cancels held calls and resets Pause. The session retains
its watch and up to 32 exchanges in memory for up to a minute after the last
disconnect. **Clear** removes the shared history when idle. **Clear events**
removes only this tab's Widget summaries.

If a request appears to hang, check the **held** count and choose **Step** or
**Resume**. If a Widget has no linked requests, check both selections and the
connection. A local action, a Server Action that uses a local process, and a
call excluded by the watch can all legitimately have zero linked requests.

## Shell

[Shell](http://localhost:3001/shell) is a read-only System Plugin. Its
[Model](app/model/shell.ts) selects the operation entries from Catalog.
The [React components](app/graphics/shell) show the operator, supported modes
and, when available, live Kernel defaults. The illustrated pipelines and
settings come from the Doctrine examples. Selecting a step opens its
manual entry. It does not run a job.

Try [PageRank](http://localhost:3001/shell?component=pagerank) and follow
the second step to WCC. The [declaration](shell.ts) names the
[Controller](app/controller/shell.ts) that connects the generated
[route](app/(controller)/shell/page.ts) to the [View](app/view/shell.ts).

## DataFrame

[DataFrame](http://localhost:3001/dataframe) opens the [DF workspace](app/graphics/dataframe/workspace.tsx).
Use **Tools** for the two window examples and **Studies**. **← Workspace**
returns to the main script and its last collected table.
The [Plugin declaration](dataframe.ts) supplies the contracts for
`dataframe.compile`
and `dataframe.collect`.
The first compiles a script to TSJSON locally. The second takes that program
through the Logic port to [Rust Collections](../../../gds/src/applications/collections/direct/dataframe.rs).
The Kernel prepares a lazy GDS DataFrame and returns the authored and optimized
Polars plans with the collected table. Collection leaves the catalog unchanged.

From the repository root build the local Kernel with
`cargo build --locked -p gds --bin tsjson_cli`. Studio runs that binary on
localhost when you choose **Collect** or press Ctrl/⌘ + Enter. Set
`ORGANON_TSJSON_CLI` to override its path. If Studio has `ORGANON_APP_TOKEN`,
it uses the Application Server instead. Rebuild and restart that server
with the new Collections operation before collecting.

The editor accepts a subset of the [TypeScript DF API](../../src/sdsl/dataframe/functions.ts).
It parses declarations and DF calls without evaluating JavaScript. The last
statement supplies the DataFrame. Studio keeps the script in this tab's
session storage across navigation and reloads, including unfinished edits.
**Reset** clears the draft and restores the example. Returning to the page
rebuilds the input preview without running another collection.

```ts
const df = tbl_def({ id: i64([1, 2, 3]), score: f64([10, 25, 40]) });
const high = col("score").gt(20);
const result = select(filter(df, high), col("id"), col("score").mul(2).alias("double"));
```

The example returns IDs 2 and 3 with doubles 50 and 80. Change the threshold
to 30 to keep only ID 3. **TSJSON** shows the compiled program. **Schema**
shows the projected fields before collection and verifies them against the
Kernel result afterward. Select a cell to inspect its Series. Studio summarizes
the displayed non-null values with numeric min, mean and max, string lengths
or Boolean counts. Editing clears
the previous result. BaseFrame uses the same column profiles and table for
its source nodes, links and result projections.

### Windows in the workspace

[Filter after window](http://localhost:3001/dataframe?example=after) and
[Filter before window](http://localhost:3001/dataframe?example=before)
load the observations from [Doctrine 046](../../../gds/Doctrine/EXEMPLARS/dataframe/046-windows.md).
Choose **Collect** in each. The five visible events stay in arrival order.
Event 102 has signal 12 in both results. When event 101 contributes to the
window, the red mean is 12 and the previous event is 101. Excluding 101
first lowers the mean to 8 and leaves 102 without a predecessor.
Compare the placement of FILTER and SELECT in **Query plan**. Each example
keeps a separate draft, and **Reset** applies to the open example.

Inside `select`, these DF expressions attach a value to each input row.

| Expression | Result within each run |
| --- | --- |
| `col("signal").mean().over("run")` | Numeric mean as f64, null when all values are null |
| `col("signal").count().over("run")` | Number of non-null signals as i64 |
| `col("event").shift(1).over("run", "tick")` | Previous event by ascending tick, null at the boundary |

Use a unique ordering key within each group for an unambiguous predecessor.
Shift takes an integer from −1,000 to 1,000. Negative periods look ahead.
Name a window with `alias` and use that column in a subsequent step.

### Collection API

In TypeScript, import `DF` from the Model SDSL or use the generated API
with a Kernel port and optional connected Monitor.

```ts
const api = studioApi({ kernel, monitor });
const program = await api.dataframe.compile({ script });
const reply = await api.dataframe.collect(program);
```

The [wire schema](../../../logic/src/schema/dataframe.ts) accepts 1–32
columns. The [Model SDK](../../src/sdsl/dataframe/schema.ts) checks that lengths agree. Each column has
1–1,000 rows. A program can contain up to 16 steps and 8 operators per expression. Columns support nullable `i64` (safe JS integers), `f64`, `str`
and `bool` values. Arithmetic produces `f64`. A filter retains true rows.
Profiles count null as a distinct value.

**Studies** retains four bakery lessons and five Doctrine studies.
The [declaration](dataframe.ts) names the
[Controller](app/controller/dataframe.ts) that connects the generated
[route](app/(controller)/dataframe/page.ts) to the [View](app/view/dataframe.ts).
The [Model](app/model/dataframe.ts) selects a lesson from the
[recordings](app/data/dataframe/index.ts) validated with [Zod](app/schema/dataframe.ts). Selecting a lesson
or cell does not run a new Kernel calculation.

Start with the [React component](app/graphics/dataframe/index.tsx). Follow
[Arithmetic](app/graphics/dataframe/arithmetic.tsx) into the shared
[FrameTable](app/graphics/dataframe/frame.tsx). Select a cell and switch
from **Full bags** to **Leftovers**. The same table also shows how
[Windows](http://localhost:3001/dataframe?lesson=windows) returns a group
mean to each event.

## BaseFrame

[BaseFrame](http://localhost:3001/baseframe) opens a live [BF workspace](app/graphics/baseframe/workspace.tsx).
It uses the same local Kernel setup, script editor, per-tab draft storage,
table inspector and Monitor controls as DataFrame. Each Frame has
its own draft. **Reset** restores the Token and Lemma example.
Open **Tools** for BIBFRAME, FormDB and Studies. Choose
**← Workspace** to return to the script and its last result.

The three Frame Components edit the same inline program. Open
[Node](http://localhost:3001/baseframe?component=node) to edit identities, labels and properties.
[Link](http://localhost:3001/baseframe?component=link) connects existing Nodes.
[Path](http://localhost:3001/baseframe?component=path) edits the GQL pattern and projection.
**Apply to script** writes standard BF source, replacing custom formatting, comments
and declaration names. **Undo last edit** restores the previous source. **Collect**
runs the applied program. These edits affect the workspace draft only.

The [BF API](../../src/sdsl/baseframe/functions.ts) accepts two inline DataFrame
tables. Declare Nodes with unique string `id` and a `label`. Links require a
unique string `id`, a `kind`, and `source` and `target` Node IDs. Properties
can use any of the four DataFrame column types. For isolated Nodes, omit
the Link table and call `matching(node("t").with_label("Token"))`.

1. Inspect **Nodes** and **Links**. The **GQL** tab renders a textual reading
   of the pattern. **TSJSON** shows the executable program.
2. Choose **Collect**. Select the two rows for `runs` to see the same Token
   and Lemma bound by distinct Links `a` and `b`. **Plan** shows the authored
   and optimized Polars plans. **Schema** checks the returned projection.
3. Replace the path and final projection in the example with the following
   two-hop query. It returns `a` then `b` and `b` then `a`. Repeating `t`
   requires the same Node at both ends. Each Link can be used once per walk.

```ts
const path = matching(node("t").with_label("Token").with_identity("t1"), [
  outgoing("r", node("m").with_label("Lemma")).with_type("HAS_LEMMA"),
  incoming("s", node("t")).with_type("HAS_LEMMA"),
]);
const result = gql_return(graph, path,
  gql_col("r", "id").alias("first"),
  gql_col("s", "id").alias("second"),
);
```

The [Plugin](baseframe.ts) registers
`baseframe.compile`
and `baseframe.collect`.
The latter sends `gds.collections.baseframe.collect` to the
[BaseFrame runner](../../../gds/src/applications/collections/direct/baseframe.rs).
Each collection builds a temporary KnowledgeGraph. The inline DSL accepts
zero to eight directed fixed hops and up to 32 projected fields. Input
tables and the result each allow 1,000 rows. Before a multi-hop query runs,
the Kernel [counts candidate paths](../../../gds/src/collections/dataset/base_frame/compute/FLOWQUERY-COMPUTE-PARITY.md#inline-fixed-hop-expansion)
at each hop after filtering the target Node. A step with more than 1,000
candidates fails even if a later constraint would remove some matches.
Filter either endpoint or narrow the Link type to reduce the expansion.

### Studies · What counts as one?

[BaseFrame Studies](http://localhost:3000/baseframe?study=studies) asks when
a function preserves the size of a finite set. In the
[Studio evaluator](app/data/pinakes/identity.ts), the SML expression
`hub[P]` becomes the RSX term `(image hub P)`. The evaluator groups inputs
by output and keeps every witness. Each study supplies a finite domain P
and a fixed choice of projections.

1. **BIBFRAME Hubs**. Choose the first Agent. The 134 paths reach 107 Hubs.
   Select Hub `n17829` and compare two of the eight Contributions. Switch
   to the second Agent and explain why all 109 paths survive projection.
   Open **Collections Components** below the witnesses to inspect both
   result Nodes, the lazy Links and the replayed Paths.
2. [Integer squares](http://localhost:3000/baseframe?study=studies&topic=squares).
   Compare the squares of −4 and 4. Remove negative inputs and try again.
   Which property changed when the function stayed the same?

Each example opens the same [HOL Light proof](../../../gds/examples/dataset_bf_identity.ml).
It establishes a law of finite sets. The browser runs the selected image
term locally. **Collect & verify** runs the two fixed RustScript queries on
the Parquet sample. These are separate checks.

### LogicFrame Major Mode

Open [Dhātu 1.01](http://localhost:3000/logicframe?study=dhatu) from **Catalog → Logic**
or the opening Agent Workbook. Corpus, Language and Logic are independent
minor modes on one draft. Hiding an editor keeps its input in the study.
The source is [VAK 1.01](../../../reality/src/logos/kosa-logic/01-dhatu/VAK_1.01.md).

1. Choose **Check study** or press Ctrl/⌘ + Enter inside the editor. Inspect
   the phrase spans, the composed semantics and the tableau for a shared witness.
2. Choose **Identify as Buddha** and check again. The finite model satisfies
   the stronger goal. The tableau uses only the parsed verse as its premise.
3. Clear the model identification and check again. Compare the goal and the
   commentary theory with the verse. Edit the grammar to test agreement.

This speculative study runs [local NLTK](app/server/dhatu.py) using
`python3 -I -B` with NLTK installed in that interpreter. The Studio action
is visible in Monitor. It makes no Kernel calls and claims no BaseFrame or
MetaFrame derivation. **Download** keeps the draft and the current check as
JSON. The editor leaves the Markdown and the Agent review untouched.

#### Language → Feature Grammar

[Open the minor mode](http://localhost:3000/logicframe?study=dhatu&mode=grammar).
It sends only the draft tokens and feature grammar to the local NLTK chart parser.
Select a word or branch to inspect its span, resolved features, production and
semantic expression. The glosses come from §3. The guided explanations describe
the original reading and disappear when you change the grammar or tokens.

**All rules** shows the productions together. **Edit rule** selects a line in
the same draft used by Major Mode. Source links require a unique matching
single-line production in the Workbook notation. Parse again to refresh the
tree. **Follow the sentence into Logic** returns to the proof goal. **Check study**
runs the full study with the current draft.

### Supplier questions in LogicFrame

Open [Supplier questions](http://localhost:3000/logicframe?study=suppliers).
The exercise uses the six seed suppliers and thirteen illustrative offers from
[Supplier coverage](app/data/metaframe/supplier-coverage.ts). It leaves Prisma records untouched.
Build the local Kernel with `cargo build -p gds --bin tsjson_cli` from the repository root.
Studio uses the same Frame transport for language and data operations.

1. Read **Who supplies paper?** Inspect the original tokens, normalized words,
   grammar and parse tree. The product ID passes from the noun phrase to the question. The
   [tool binding](app/data/metaframe/supplier-questions.ts) requires a Product.
2. Choose **Run in Oculus**. The MetaFrame Plan filters the offers by product.
   Studio gives the selected links to `analytics.gql`. Its one-hop query
   returns supplier IDs. Check Alder, Delta and Elm against the receipt.
3. Read **What does Alder Paper Co. supply?** The whole name is one Supplier.
   The same relation now yields product IDs for Paper and Envelopes.
4. Try **Who supplies Alder?** The grammar rejects the supplier in a product
   position before a tool runs. An unknown word also stops the query.

The Agent API exposes `collections.logicframe.language.tokenize` and
`collections.logicframe.language.parse`. The Studio bindings are
`api.logicframe.tokenize({ text })` and `api.logicframe.parse({ grammar, tokens })`.
Token offsets are half-open UTF-8 byte ranges. The first category starts the
grammar. Use flat features, quoted terminals and up to 64 tokens. Rust returns
all complete readings within the search limits or reports a limit error.
Studio requires exactly one reading and checks the tool and entity kind.
The [NLTK reference](app/data/metaframe/supplier-grammar.py) runs only in the
optional comparison test. This controlled parser supports a subset of NLTK feature grammars.
Open [Catalog](http://localhost:3000/catalog?method=logicframe.parse)
for the declared example. With Monitor connected, **Read question** records
both Language calls. **Run in Oculus** reads the question again on the server
before it runs the bound data operations.

The tool signatures describe this adapter. The polynomial SML Designer and
the LogicFrame quantified document example are separate studies.

### Language studies in LogicFrame

[LogicFrame](http://localhost:3000/logicframe?study=surprisal&row=1)
presents the two recorded language studies from
[Exemplar 034](../../../gds/Doctrine/EXEMPLARS/dataset/034-baseframe-gql.md).
The [lesson loader](app/data/baseframe/index.ts) reads the GQL notation and
validates the BaseFrame bindings, results and plans with [Zod](app/schema/baseframe.ts).
Old BaseFrame study links redirect with the selected row.

For *sing*, the [graph](app/graphics/logicframe/graph.tsx) highlights Tokens
t2 and t6. Select **Node** to inspect the probability in DataFrame's
[FrameTable](app/graphics/dataframe/frame.tsx). Select **Link** to see the
deferred expressions or **Path** to compare the resolved and optimized
[Polars plans](app/graphics/logicframe/polars.tsx).
The [study](app/graphics/logicframe/studies.tsx) keeps the selection across
perspectives and on the trip to MetaFrame. The Agent context link still
calls the [BaseFrame recording route](app/(controller)/baseframe/context/route.ts).

## MetaFrame

[MetaFrame](http://localhost:3001/metaframe) opens a live [MF workspace](app/graphics/metaframe/workspace.tsx).
Choose a program beside **Collect**. Each example keeps its own draft in
the current browser tab. The examples use sample data. Collect sends the
current program to the Kernel.

| Example | Experiment |
| --- | --- |
| [Terms](http://localhost:3001/metaframe?component=model) | Change the Model's part of speech while keeping its Features and Plan fixed. |
| [Reader agreement](http://localhost:3001/metaframe?example=readings&component=feature) | Change the `selected` Feature from intersection to union. Compare the Word image with its Token preimage. |
| [Supplier coverage](http://localhost:3001/metaframe?example=offers&component=plan) | Change the supplier-to-product mapping from relation to image and see why a repeated input matters. |

Select **Model**, **Feature** or **Plan** below the editor. The left side
edits the inline proposal. The right side reads the saved stage's storage
schema from the Kernel catalog on demand. Collection works independently
of this lookup. **Apply to script** updates the draft and clears the old
result. **Undo last edit** restores the previous source. Recollect to see
the Kernel's decisions.

The experimental [TypeScript API](../../src/sdsl/metaframe/functions.ts) covers one inline
DataFrame, a plain or tagger Model, 1–16 additive Features and a Plan. The tagger declares
a part of speech for the experiment. It does no automatic tagging.

1. **Collect** the [opening script](../../src/sdsl/metaframe/script.ts).
   The Kernel admits `token_len` and `is_long`. The Plan returns “judgment”
   and “syllogism”. Inspect **Result** for the grounds of each refusal and
   **Execution** for the authored and optimized Polars plans.
2. Change only `tagger("terms", "noun")` to `tagger("terms", "verb")`.
   Collect again. The Kernel now admits `verb_flag`. The output rows stay
   the same because the Plan uses neither its value nor its name.
3. Add `lemma: str(["concept", "judge", "syllogism"]),` to the table.
   The Kernel can now resolve `lemma_len`. Add it to `project` to inspect
   its values. A Plan that reads a refused Feature fails to materialize.

The [Plugin](metaframe.ts) declares
`metaframe.compile`
and `metaframe.collect`.
The editor parses a restricted call grammar into [validated TSJSON](../../../logic/src/schema/metaframe.ts).
Monitor can pause, step and replay the single `gds.collections.metaframe.collect`
call. The [Collections adapter](../../../gds/src/applications/collections/direct/metaframe.rs)
uses Rust's `MetaFrame::build` and `materialize` in Fit mode, following
[dataset_meta_frame](../../../gds/examples/dataset_meta_frame.rs).

### MetaFrame Objects and the Model SDK

[Absolute Logic](../../../logic/src/schema/collections.ts) publishes `Program`,
`Result` and `Collect` for DataFrame, BaseFrame, MetaFrame, LogicFrame and
GraphFrame. The Oculus 3×3 covers BaseFrame, MetaFrame and LogicFrame.
Those three Frames have Component declarations in the
[Kernel catalog](http://localhost:3001/catalog?view=form&group=components&frame=MetaFrame).
The catalog describes table layouts. Reading a saved stage requires the
stage identity and its records.

| MetaFrame Component | What Oculus saves for one stage | What Studio authors for inline collection |
| --- | --- | --- |
| [Model](../../../gds/src/collections/dataset/model/frames.rs) | Specification, Form, seed and its input evidence, resulting essence | Identifier and optional tagger mark |
| [Feature](../../../gds/src/collections/dataset/feature/frames.rs) | Ordered proposals with modality, requirement, subject, marks, dependencies and admission or refusal grounds | Named expressions with optional marks |
| [Plan](../../../gds/src/collections/dataset/plan/frames.rs) | Name, ordered steps, projection columns and subsort inferences. A raw step retains only its kind. | Optional filter and image, plus projection |

In [stage 0002](../../../gds/fixtures/collections/dataset/dataset_frame_folder/.frame/mf)
the Form of `model:judge` permits `sg` and `pl`. The seed says `sg`.
The Feature record retains both refusals. The mark `pl` contradicts the
accumulated essence, while `dual` is outside the Form. The Kernel admitted
`fine` and recorded an unnamed Plan with zero steps. For replay,
[FrameFolder](../../../gds/src/collections/dataset/core/folder.rs) recovers
executed Feature expressions from the lowered plan in BaseFrame Path.
Refused proposals have no executed expression to recover.

The [Model SDK](../../src/sdsl/metaframe/functions.ts) separates a design
from its source. The original `meta_frame` spelling remains available.

```ts
import { MetaFrame, createLogicApi } from '@organon/logic';
import { MF, createAgentApi } from '@organon/model';

const design = MF.logic(MF.model('terms'), [
  MF.feature('length', MF.len_chars('word')),
], MF.plan().project('word', 'length'));
const program = MF.bind(MF.tbl_def({ word: MF.str(['term']) }), design);
const input = { user: { username: 'studio' }, databaseId: 'studio', program };

// Pick one route for a collection. Both use the same TSJSON.
const raw = () => createLogicApi(port).collections(MetaFrame.Collect, input);
const checked = () => createAgentApi(port).collections.metaframe.collect(input);
```

[Revise](../../src/sdsl/metaframe/revise.ts) a typed proposal without parsing text.
The following edit renames the first Feature and its reference in the projection.
The original program remains available for comparison.

```ts
const next = MF.revise(program, {
  component: 'feature', index: 0,
  feature: MF.feature('characters', MF.len_chars('word')),
});
const fields = MF.fieldsOf(next);     // word, characters
const script = MF.formatScript(next); // editable MF source
```

`MF.fieldsOf(program, index)` gives the inputs visible before a Feature.
`MF.revise` can replace a Model or Plan, append a Feature at the current
length or remove an unused Feature with `feature: null`. Renaming updates
later references and the Plan. `MF.editScript` applies the same edit to a
handwritten draft, rewriting only the affected declarations.

Logic validates the wire fields and result shape. The SDK checks references,
predicts columns and verifies the returned decisions against the submitted
Plan. `MF.inspect(program)` describes the proposal. With a successful reply,
`MF.inspect(program, reply.output)` also reports admissions and grounds.
Inline collection does not write a FrameFolder. On the Relative Logic side,
[`inspectFormPillar`](../../src/sdsl/formdb.ts) connects a GivenForm's record,
its counterpart and the corresponding reference in an Application Form.

### SML Designer

Open [SML Designer](http://localhost:3000/metaframe?study=sml) and choose **New pairs**.
The [editor](app/graphics/metaframe/sml-designer.tsx) displays a Z-inspired schema.
Read the declarations above the line, then the assumptions and conjecture below it.
The [reader](app/data/metaframe/sml.ts) accepts one real variable, up to six
unary real functions, optional integer bounds and one equality.

```text
schema NewPairs
  n : real
  pairs : real → real := λx. x * (x - 1) / 2
where
  n ≥ 0
claim
  pairs(n + 1) - pairs(n) = n
```

1. With five members there are ten pairs. Slide to six and watch the edges.
   In the diagram the slider counts the existing members. The teal vertex is the newcomer.
2. Compare the derivative with the change over one whole step. In **Algebra**
   select **Custom expression** and enter `pairs(n + 2) - pairs(n)`. The
   simplified expression is `2n + 1`. The two newcomers pair with each of
   the n members and also with one another.
3. Change only the left side of the claim to that expression. Inspect **Cases**
   and repair the right side with `2*n + 1`. Try **A counterexample** to
   see why passing the first two tests is insufficient.
4. Choose **Maxima** and run `ratsimp` on the left side of New pairs. The
   result is `n`. Now enter `n^2 - 1` and run `factor`. Look for the two
   `MPLUS` lists inside `MTIMES`. The Maxima result keeps the product while
   Studio expands it to compare exact coefficients. A match checks the
   calculation independently of HOL.
5. **Pure RSX** displays the nested reading. In **HOL Light** switch between
   **Goal command** and **Proof command**. The plan changes the command around
   the same quantified claim. Save schema keeps one
   browser-local draft. The scratch expression is temporary.

The [algebra](app/data/metaframe/polynomial.ts) uses exact rational coefficients,
constant nonzero divisors and degree at most 24. Equality of the normalized
polynomials covers all real inputs. The assumptions limit the integer cases
and enter the HOL implication. Integer inputs give the counting interpretation.
Studio runs locally and never executes a prover or sends the source to Rust.

The [Maxima translator](app/data/metaframe/maxima.ts) inlines unary functions
and uses `n` for the schema variable. On **Run Maxima** the [server](app/server/maxima.ts)
reparses the source, generates one of `ratsimp`, `expand`, `factor` or `diff`,
and starts `maxima` from the server PATH with initialization files disabled.
The returned Lisp tree is decoded as polynomial arithmetic. The check compares
coefficients with the input polynomial or its derivative. Each run has a fresh
session and an eight-second limit. Sage is independent of this study.

The [HOL API](../../src/sdsl/hol.ts) in `@organon/model` defines a Model with
one real variable, unary Features, assumptions and a claim. Each Feature
can use its own parameter and earlier Features. The default plan exports an
open goal. Studio selects `REAL_FIELD` for polynomial identities. Both plans
export unchecked commands. From the repository root, run
`corepack pnpm exec tsx model/examples/hol.ts` for a [reciprocal example](../hol.ts)
that constructs the Model directly, outside the polynomial reader.

To reproduce the proof check, open HOL Light and paste the **HOL Light**
export of each of **New pairs**, **Odd numbers** and **Sum of cubes**.
Each should return a theorem. The last example, **A counterexample**, exports
a goal only. Its proposed equality fails at 2.

### RSX Designer

Open [RSX Designer](http://localhost:3000/metaframe?study=rsx) to edit a
small TypeScript experiment in your browser. Each token is one occurrence
of a word. Two readers, A and B, score each token from 0 to 2. By default
only a 2 counts as a mark. A marks “judgment” at t2 and B marks it at t3.
Click **B 1** under t2 to increase B’s score there to 2. Both readers
now mark the same occurrence. Reset, then try **Either**.

The [Standard Modeling Language reader](app/data/metaframe/rsx.ts) accepts one study
name, a score threshold of 1 or 2, an optional function and two named
definitions, each on its own line. Write
`w[A ∩ B]` to combine tokens first or `w[A] ∩ w[B]` to combine words first.
The keyboard shortcuts `&`, `|`, `-` and `^` stand for ∩, ∪, ∖ and △.
Intersection binds first. Use parentheses to group operations. The second
definition can use the first. Try `(define extra := (w[A] & w[B]) - together)`
as the last definition to isolate “judgment” with the original scores.

**Pure RSX** shows the nested expressions that Studio evaluates.
**Copy RSX** copies that read-only representation. The editor accepts
the SML notation shown on the left. Scores stay separate from the program.
**Save study** replaces one browser-local copy of the source, scores and
selected word. Reloading restores it. This experiment runs locally,
independently of the Kernel check in Typed sets.

#### One function, two types

[Try a function](http://localhost:3000/metaframe?study=rsx&example=functions)
opens a fresh example. **Restore saved** brings back your saved study.

```text
(study TwoReadings
  (mark score >= 2)
  (fun one(x,y) := (x ∪ y) ∖ (x ∩ y))

  (define byToken := w[one(A,B)])
  (define byWord := one(w[A],w[B])))
```

`one` keeps elements marked by exactly one reader. Studio infers
`Set<α> × Set<α> → Set<α>` from the function body. In the first call α
is Token. Both t2 and t3 survive, and both spell “judgment”. In the second
call α is Word. Both readers chose “judgment”, so it drops out.
The local reader supports one nonrecursive function of two sets. Calls
can nest, and a body can refer to the readers A and B.

The grid varies only the marks on t2 and t3. Select a square to inspect
the scores and results. The two orders differ in 6 of these 16 cases.
Change the body to `x & y` for 2 differences or `x | y` for none. These
counts describe this finite experiment.

[The apostrophe survives](../../../gds/Doctrine/OCULUS/the-apostrophe-survives.md)
imagines how the six Tokens in this study could become a first lesson in
writing experiments with SML and RSX.

### Typed sets and functions

[Typed sets](http://localhost:3001/metaframe?study=sets) asks when two readers
agree. Each reader scores six Tokens from 0 to 2. Click a score to change it.
The [set design](app/data/metaframe/sets.ts) defines a small experiment independently
of those observations. The [TSX study](app/graphics/metaframe/typed-sets.tsx)
applies it with `metaFrame(design).process(base)`.

1. Start with **Token ID** and **Both**. A marks “judgment” at t2 and B at t3.
   Only t1 belongs to both sets. Change t1's A score to 0 for an empty intersection.
2. **Reset** and choose **Word**. Mapping each set to spellings before
   intersecting adds “judgment”. Switch to **Either** to see why the two
   orders agree for union.
3. Choose **A by Token · B by Word**. The proposed Plan requires both operands
   to have the same element type. Studio withholds the result and shows
   two ways to satisfy the requirement.

The RSX tab sketches the proposed notation. **Check with Kernel** runs the
`baseframe.collect` node match and passes the observations to `metaframe.collect`.
MetaFrame computes A, B and their composition with a third Boolean Feature,
for example `feature("selected", set_op("intersection", "a", "b"))`.
Studio checks all three values by Token ID, including excluded Tokens.
The Plan then runs `image("id", "word", "a", "b", "selected")` on the
projected rows. Each ID must occur once and have one Word. Studio compares
the Kernel's Word sets and Token preimages with its own computation.
The mixed-type refusal stays local to Studio. Inspect GQL, TSJSON and
Kernel results or follow both calls in Monitor.

Under **Which Tokens come back?**, select **A**. Token t2 puts “judgment”
in the Word image. Both t2 and t3 come back because they share that spelling.
Select **B** to see the other direction. Selecting the combined set traces
the operation on Tokens, even when viewing the Word-first comparison.

The Kernel's [Plan](../../../gds/src/collections/dataset/plan/prediction.rs)
owns each fit and prediction pair. A [two-round example](../../../gds/examples/dataset_mf_functions.rs)
maps Token to Word and then Word to Class. Each round fits its complete
lookup table and predicts on the preceding BaseFrame. The first round
uses the supplied cases. The run retains each fitted MetaFrame and its
prediction evidence separately. The classifications are explicit examples.
Run `cargo run -p gds --example dataset_mf_functions` from the repository root.

### Model and Feature in one Plan

The Kernel's [Determination](../../../gds/src/collections/dataset/plan/determination.rs)
lets `Plan::fit_predict(&component, &observations, &cases)` take a Model,
a Feature, a derived Feature or a prepared MetaFrame. Fit returns a MetaFrame with the observation
record in `last_fit()`. Predict returns a BaseFrame. The paired call keeps the
prediction report too. This API is available in Rust.

Run `cargo run -p gds --example dataset_mf_determination` from the repository
root. The [example](../../../gds/examples/dataset_mf_determination.rs) runs
two rounds and checks that one combined Plan produces the same records.

- `Model::of_sort("is_cat", form, "kind", "cat")` uses the Form's hierarchy.
  A kitten qualifies, a dog falls outside the focus, and a null kind stays
  unknown. `cat.as_feature("is_cat")?` carries that test and its mark into
  the encounter Model. The mark applies to each row.
- `Feature::as_model` gives a named operation its own Model and Plan.
  Running a Feature directly uses its own name for the Model. A refusal in
  either half of the round returns an error with the ground. The example's
  `may_claw` rule is authored. Fit checks that it can run on the observations.

### Features of Features

The [derived Feature API](../../../gds/src/collections/dataset/feature/derived.rs)
lets one Feature use another's answer. In the encounter example, the first
derivation predicts and the second checks the prediction against a recorded event.

```rust
let forecast = cat.derive("may_claw", |is_cat| is_cat.and(col_exact("startled")))?;
let agreement = forecast.derive("agrees", |answer| answer.eq(col_exact("clawed")))?;
```

Run `forecast` on new encounters. Run `agreement` later on records that include
`clawed`. This evaluates the rule again, so the example checks that the forecast
stays the same. A null forecast or outcome leaves agreement unknown. A missing
outcome column prevents review and leaves the original forecast usable.

Each derivation reads its provider's single output. The Plan retains every
Feature and its admission separately. Inspect the order and dependency links
with `agreement.as_model("review", Plan::from_var("cases"))?.review()`.
If the BaseFrame already contains a provider's output column, the Plan refuses
the prediction and reports the collision.

The [HOL Light laws](../../../gds/examples/dataset_mf_determination.ml)
describe substitution under pure row tests. Applying the same function to the
same row and equal answers preserves equality. The converse can fail. Two
classifiers can disagree about a calm animal and both predict false because
`startled` is false. The Rust tests check all eight combinations of the three
Boolean inputs and separately exercise missing values, refusal and Path replay.

### Supplier coverage with typed relations

Open [MetaFrame → Relations](http://localhost:3001/metaframe?study=relations).
The six seed suppliers have illustrative product offers. The study leaves
saved records unchanged. Start with five products covered, add Fir Packaging
for Boxes, then remove Birch Bindery to see who can supply Notebooks and Folders.

The [coverage study](app/data/metaframe/supplier-coverage.ts) defines the
supplier–product relation, computes coverage locally and compares it with
the Kernel on request. The [Graphics component](app/graphics/metaframe/supplier-coverage.tsx) displays both.

**Check coverage with Kernel** runs two Plans. The first takes the image of
available suppliers in the offer relation. Studio subtracts that set from the
sample catalog and runs the relation in reverse on the missing products.
A candidate must cover at least one gap. Inspect both requests and their
results beneath the check. Changing the selection clears the previous check.

The workspace accepts the same relation syntax.

```ts
const offers = tbl_def({
  supplier: str(["alder", "alder", "cedar"]),
  product: str(["Paper", "Envelopes", "Envelopes"]),
});
meta_frame(offers, model("offers"), [
  feature("active", col("supplier").eq("alder")),
], plan().relation("supplier", "product", "active")
  .project("supplier", "product", "active"));
```

A relation permits several products per supplier. Each occurrence of the
same supplier must agree on its active flag. The inline Plan takes its two
sets of IDs from the projected rows. Rust's [Plan::relation](../../../gds/src/collections/dataset/plan/relation.rs)
also accepts separate directories that include IDs with no links.

### Recorded studies

**Studies** starts with BaseFrame's recorded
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

The [declaration](metaframe.ts) names the
[Controller](app/controller/metaframe.ts) that connects the generated
[route](app/(controller)/metaframe/page.ts) to the [View](app/view/metaframe.ts).
The [Model](app/model/metaframe.ts) loads the rows. The
[simulation rules](app/data/metaframe/design.ts) are plain TypeScript.
The [React component](app/graphics/metaframe/index.tsx) connects the
[design controls](app/graphics/metaframe/design.tsx) to the
[return tables and evidence links](app/graphics/metaframe/return.tsx).

## LogicFrame

[LogicFrame](http://localhost:3001/logicframe) takes a Corpus, a length threshold
and quantified claims in one [LF script](../../src/sdsl/logicframe.ts).
Input shows a browser preview. The second argument is a strict length threshold.
**Collect** asks the [Kernel](../../../gds/src/applications/collections/direct/logicframe.rs)
to realize the Boolean Feature internally, interpret `Long(x)` over the document IDs
and evaluate the requested claims. Result shows the extension of Long and the evidence for each claim.

The Component editors share the LF script. The **Oculus storage schema**
beside each editor shows the tables and columns declared by its Kernel driver.
Opening an editor reads the declarations without collecting or saving the program.
[Corpus](http://localhost:3001/logicframe?component=corpus) edits documents by position.
[Language](http://localhost:3001/logicframe?component=language) sets the threshold for
`Long(x)` and can tokenize the selected document separately.
[Logic](http://localhost:3001/logicframe?component=logic) selects the quantified claims
and shows the evidence after collection. **Apply to script** updates the draft.
The [LF language reference](http://localhost:3001/logicframe#lf-reference) below the three
Components shares the selected example's starting script, expected result and exercise.
Each example keeps a separate draft in this tab. The API links open Runtime.
**TSJSON** shows the compiled program. After collection, expand **Inspect logicframe.collect output** for the verified rows and claims.

**Tools** opens Major Mode, Language studies, Token inspector and Supplier questions.
[Dhātu Major Mode](http://localhost:3001/logicframe?study=dhatu) keeps its own draft.
Its local NLTK check distinguishes a proof from the parsed sentence from truth
under the supplied valuation. It runs independently of `logicframe.collect`.

1. **Terms** starts at threshold 7. Two of the four documents satisfy
   `Long(x)`. Select a row to see a witness or counterexample.
2. [Repeated texts](http://localhost:3001/logicframe?example=repeated#lf-reference)
   gives two copies of “river” distinct IDs. Change only the first copy and collect again.
3. [Unicode boundary](http://localhost:3001/logicframe?example=boundary#lf-reference)
   starts with an empty extension. Each document contains one Unicode code point.
   Lower the threshold to 0 and every ID enters the extension.

## GraphFrame

[GraphFrame](http://localhost:3001/graphframe) opens an inline directed graph.
The [GF script](../../src/sdsl/graphframe.ts) supplies original node IDs, edges
and an optional relationship type selection. Each **Collect** builds a fresh
[Kernel GraphFrame](../../../gds/src/applications/collections/direct/graphframe.rs)
from the snapshot. It never registers a graph in the catalog.

1. Click a type in the diagram to highlight its edges. This changes the display only.
2. Collect the opening script to stream four `CITES` edges. Switch to
   `stream_relationships(["EXTENDS"])` for two edges or `stream_relationships()`
   for all six. Isolated nodes remain in the graph.
3. The input supports 1–256 nodes and up to 2,048 edges. **Inspect input edges**
   gives the full list even when a graph is too dense to draw or contains parallel edges.

Both Plugins use the shared workspace. **Plan** describes the collection steps.
**View API** opens the generated operation. Pause Monitor before collecting,
inspect the held `gds.collections.logicframe.collect` or `gds.collections.graphframe.collect`
request, then **Step** to run it. **Resume** releases subsequent calls.

## Operations

Design supplies a graph through `api.graphframe.compile({ script })`.
Three Operations Plugins consume that typed program. Choose **Example** for
all six edges or **This tab’s GraphFrame** to use the current GF script,
including its relationship selection. The script lives in session storage.
A draft can be used before collection. The diagram highlights edge types
without changing the query.

- [Algorithms](http://localhost:3001/algorithms) exposes
  [three stream methods](algorithms.ts). Run **WCC** on both sources.
  The full example has one weakly connected component. The initial GF
  script keeps only CITES, leaving node 40 isolated. Try **Degree** in
  each direction, or increase the iteration limit in **PageRank** and
  check convergence before interpreting the scores.
- [Analytics](http://localhost:3001/analytics) exposes
  [preview and query](analytics.ts). Choose **Link types** and **Preview plan**.
  **Run query** prepares the current request again, checks the plan and
  evaluates it. With the full example, the six matches include four CITES
  and two EXTENDS. Under **Characters and bytes** inspect both the admitted
  column and the ground for refusal. Choose **None** to run GQL alone.

This example uses the current GF script in a local Studio server call.

```ts
const api = studioApi({ host: 'localhost' });
const graph = await api.graphframe.compile({ script });
const rank = await api.algorithms.pageRank({ graph, maxIterations: 80, dampingFactor: 0.85 });
const matches = await api.analytics.query({ graph, query: 'MATCH (a)-->(b) RETURN b.id' });
```

Build `tsjson_cli` as described under [DataFrame](#dataframe). Each Algorithms or Analytics
call uses a [fresh CLI catalog](app/server/operation-port.ts), even when
Studio has an Application Server token. The CLI loads only the selected
snapshot and discards it on exit. No shared graph or Supplier database
changes. In Monitor, inspect `params.snapshot` and the Kernel
request. A query has separate preview and evaluation exchanges.
An injected test port receives the snapshot in the same request parameters.

### Automation

Open [Automation](http://localhost:3001/automation) under **Operations**. The first
task asks whether each node’s degree agrees with the links in the selected
GraphFrame. Studio generates a proposal on page load. Changing the direction,
graph or evidence source clears the proposal and any results. Choose
**Generate plan** to inspect the revised steps, their rationale and the TSJSON.

[Automation](automation.ts) derives the workflow without calling the Kernel.
**Run workflow** gives the reviewed plan to [Automation](app/model/automation.ts).
These are separate, typed operations on the same Studio API.

```ts
const plan = await api.automation.generate({ graph, direction: 'incoming', evidence: 'auto' });
const report = await api.automation.run(plan);
```

1. Algorithms computes degree. Incoming uses reverse orientation and outgoing
   uses natural orientation.
2. Analytics queries target or source IDs. When the selected edge count
   exceeds the [GQL projection limit](../../src/sdsl/analytics-gql.ts),
   Automation chooses the complete GraphFrame stream instead. Select **Full
   GraphFrame stream** to request this route for any graph. It uses the
   configured Collections transport.
3. The Agent counts endpoints by original node ID, including parallel links
   and nodes with zero degree. DataFrame compiles the resulting DF script.
   Inspect the comparison and copy the script into Design to continue.

The runner checks that the submitted steps still follow from the task.
A refused call stops the run and identifies the step. A disagreement returns
both counts. This is a rule-based generator for one task. It keeps the plan
available for review and runs only on request.

## Inspect the Supplier dashboard

Open [Supplier dashboard](http://localhost:3001/suppliers/dashboard) and switch
between **State** and **City**. Pick two different suppliers uniformly from
those with a recognized location. How likely are they to share a state or
city? Expand **How are pairs counted?** to see the arithmetic. With three
suppliers in Oregon and two in Washington, four of ten pairs share a state.

Select a bar to see its records in the directory. The comparison shows
what would happen if you set that group aside. This leaves the database
unchanged. **Review unmatched** lists addresses excluded from both counts.
The parser recognizes a city followed by a comma, a two-letter code and
an optional ZIP code. Coverage measures this format only.

Under **Experimental Design**, choose **Compare state and city**. Both
measurements use the same snapshot of all located suppliers, including
when you filter the directory. The [experiment](app/data/suppliers/experiment.ts)
sends one count per group to the local SML Kernel. Each supplier in a group
of size n has n − 1 partners. Studio sums n × partners and divides by two,
then checks each total against the direct Record calculation. Expand
**SML Feature** to inspect the submitted Model and returned values. The SML check
accepts at most 100 groups across both measurements. The direct comparison
remains available when the Kernel is offline or the check exceeds that limit.

The [Suppliers Controller](app/controller/suppliers.ts) passes the query and
the [overview operation](plugin-api.ts) to [loadDashboard](app/data/suppliers/dashboard.ts).
The operation reads addresses and one page of matching records in the same
Prisma transaction. The [dashboard graphics](app/graphics/suppliers/dashboard.tsx)
render the result. Existing `/supplier-dashboard` bookmarks redirect with
their query parameters.

## Preview and evaluate an SML count Model

The [handwritten Studio API](app/server/sml.ts) accepts the existing
[Feature proposal](../../src/sdsl/analytics-sml.ts) on the server.
From Studio, a local TypeScript caller can run the following example.

```ts
import { studioApi } from './app/server/plugin-api';
import type { FeatureModel } from './app/server/sml';

const { sml } = studioApi({ host: 'localhost:3001' }).analytics;
const model: FeatureModel = {
  kind: 'features',
  values: [3, 1],
  schema: { units: ['count'], sorts: [] },
  features: [
    { name: 'bothWays', unit: 'count', left: 'partners', right: 'partners' },
    { name: 'partners', unit: 'count', left: 'value', right: -1 },
  ],
};

const preview = await sml.preview(model);
const { stage } = await sml.evaluate(model);
console.log(preview.task.modelReview.order, stage.result.columns, stage.result.refusals);
```

The Kernel schedules `partners` before `bothWays` and returns `[2, 0]`
and `[4, 0]`. Try changing the unit of `partners` to `weight` while
keeping the schema fixed. The Kernel explains the refusal of that Feature
and its dependent. Preview starts no job. Evaluation prepares the supplied
Model again, checks the linked Form and verifies the returned input and
Feature order. These methods are outside the generated Plugin inventory.

## Follow the Suppliers CRUD Plugin

1. [suppliers.ts](suppliers.ts) declares the Supplier, three Features, five
   Plans, the View layout, route and sample data. Edit this file to change the Plugin.
2. [studio.ts](../studio.ts) selects the Plugins to install. The
   [Generator](../../src/generator/application/idea.ts) validates the whole
   selection and emits [TypeScript](../../src/generator/template/typescript.ts).
3. The [Prisma generator](../../src/generator/prisma.ts) derives the
   [PostgreSQL schema](prisma/schema.prisma) from the declared Models and Features.
   The generated [Model](app/model/suppliers.ts) wraps the Repository's Records.
   The [View](app/view/suppliers.ts) builds the design and
   calls the shared React RecordPage. The [Controller](app/controller/suppliers.ts)
   joins the Model and View.
4. The [list page](app/(controller)/suppliers/page.ts) passes the search and page
   parameters to `SupplierController.list`. Creation, detail, edit and deletion
   have separate pages. The [server actions](app/(controller)/suppliers/actions.ts)
   delegate saves, deletion and cancellation to the same Controller.

The Repository accepts Model, Feature and Plan declarations as JSON. The
[schema](../../src/sdsl/record-model.ts) validates identities, scalar types,
references and Plan targets before generation. The current Editor supports
one string-valued Model per Plugin. A blank address becomes SQL `NULL`.
The database enforces unique email addresses. The list and its count share
a repeatable-read transaction.

Earlier Studio versions wrote `$XDG_DATA_HOME/organon/studio/suppliers.json`.
Studio leaves that file alone and does not import those rows. The optional
[seed](prisma/seed.ts) skips duplicate identities and emails. Regenerating
Plugins leaves database contents alone. Use sample data on a local machine.
There is no authentication.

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
After changing the generated Prisma schema, review the diff and rerun
`corepack pnpm db:generate` in Studio. Apply database changes separately.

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
| [data](app/runtime/data.ts) | Bind Repository Models, local JSON storage and in-memory services on the server |
| [execution](app/runtime/execution.ts) | Execute record Controllers and generate SQL |

Studio owns the [Dashboard](app/page.tsx), [Runtime page](app/(host)/runtime/page.tsx)
and [navigation](app/graphics/navigation.tsx). Next owns the Dev Tools
button and issue count in the lower left. The development footer is
omitted in production.

[Runtime tests](../../test/runtime.test.ts) cover installation, removal,
source checks and rendering.
