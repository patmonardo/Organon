# Organon Workbench

From `model/workbench`, run `corepack pnpm dev` and open the
[Workbench](http://127.0.0.1:3000/workbench). Both the Relation Study and
Suppliers run in this app. For a live Kernel, use `corepack pnpm workbench`.
The equivalent from the repository root is `corepack pnpm --filter dashboard-v4 workbench`.

| Command in `model/workbench` | Services alongside Next.js | Default mode |
| --- | --- | --- |
| `pnpm dev` | None, for recorded studies | Development |
| `pnpm demo` | Private PostgreSQL with sample data | Production |
| `pnpm workbench` | Application Server and Jobs monitor | Development |
| `pnpm workbench --demo` | Application Server, Jobs monitor and PostgreSQL | Development |

Both `demo` and `workbench` accept `--dev` for live editing or `--production`
to build and serve the app locally. Use `--help` to see the options.

## One Application and its generated Components

[idea.ts](idea.ts) declares the two MVC Components currently managed by the
[Application Generator](../src/generator/application/idea.ts). The Workbench
owns the Next project. Its other routes and package configuration remain handwritten.

From `model/workbench`, use the following commands after editing the Idea.

```sh
corepack pnpm run generate:components
corepack pnpm run check:components
git diff -- app
```

The first command writes TypeScript and prints changed paths. The second
checks the files without writing. The [templates](../src/generator/template/typescript.ts)
select the imports, fields, component composition and routes. Next compiles
these files normally. No generator runs on page load.

| Component | Model | View | Controller | Next |
| --- | --- | --- | --- | --- |
| [Relation Study](http://127.0.0.1:3000/samples/graphics) | [edges and candidate](app/model/relation-study.ts) | [View](app/view/relation-study.ts) and [React composition](app/graphics/relation-study.tsx) | [query](app/controller/relation-study.ts) | [page](app/(controller)/samples/graphics/page.ts) |
| [Suppliers](http://127.0.0.1:3000/samples/suppliers) | [record and store](app/model/suppliers.ts) | [record page](app/view/suppliers.ts) | [CRUD](app/controller/suppliers.ts) | [pages and actions](app/(controller)/samples/suppliers) |

Try moving `Witnesses` before `Figures` in `sections` in [idea.ts](idea.ts).
Regenerate and read the JSX diff. Adding A → C still completes the same
two paths. Changing the candidate to B → D changes the result instead.
The TypeScript Model checks a finite relation. MathJax displays the rule.

For Suppliers, remove the delete Plan and regenerate. The delete link
disappears and the Controller rejects direct deletion. The
[Agent context](http://127.0.0.1:3000/samples/suppliers/context) exposes
the design and facts without rows. The local JSON store retains the same
`$XDG_DATA_HOME/organon/business-mvc/suppliers.json` location (by default
`~/.local/share/organon/business-mvc/suppliers.json`). Use fictional data
on loopback with one local server.

The [navigation entries](app/components.ts) are generated from the same
declaration. Removing a Component from the Idea retires its unchanged
generated files on the next installation. A changed or handwritten file
at a target path stops installation before any writes. Keep custom code
outside generated paths, or change the templates and regenerate.

### Scaffold a new application once

`corepack pnpm run scaffold ../my-workbench` generates a fresh Next project
from this Idea in an empty directory. It writes packaging, TypeScript
configuration, root layout, navigation and the selected Components.
It uses the local Organon SDK sources and workspace dependencies. It does
not copy unrelated Workbench pages, the Kernel launcher or Prisma setup.
The generator functions take an Idea and a destination directory. See
[generate.ts](generate.ts) for both calls. The existing Workbench uses
`generate:components` to preserve its shell. Plain `pnpm generate` runs Prisma.

## Workbench home page composition

The [home page](http://127.0.0.1:3000/workbench) uses one ordered list of
components. Change `workbenchDesign.components` in the [Model](app/model/workbench.ts)
to select or reorder them. Use `pnpm dev` for live edits. Development and
production both use Turbopack. A production build includes TypeScript checking.

The [View](app/view/workbench.ts) binds names to [React components](app/graphics/workbench).
Each binding selects the data its component receives. For example, `ReturnStudy`
receives the recorded study while `SessionStatus` fetches the live Kernel state.
The [Builder](../src/generator/scaffold/workbench.ts) validates the
[design](../src/schema/workbench.ts) and resolves these bindings before rendering.
It rejects missing bindings and duplicate names. The home page composes an
existing [page template](../src/graphics/workbench/page.tsx) in memory.

Inspect `design` in the [Agent context](http://127.0.0.1:3000/workbench/context).
It lists the selected components in display order alongside the recorded evidence.
The [Next route](app/(controller)/workbench/page.ts) supplies the Model to the View.

## DataFrame studies

From the Organon root, start just the Dashboard for the recorded lessons.

```sh
PORT=3000 corepack pnpm --filter dashboard-v4 dev
```

Open [DataFrame](http://127.0.0.1:3000/dataframe). Choose **046 · Windows**
and switch from GroupBy to Window. The red mean of 12 returns to event
102. Lessons 042–046 read the checked-in Rust recordings without a database
or a running Kernel. The replay commands on the page require Cargo.

For the full Workbench with the private demo database, use
`PORT=3000 corepack pnpm --filter dashboard-v4 workbench --demo`
instead. Reuse an existing server when the page is already available.

## Workbench home

Open [Workbench](http://127.0.0.1:3000/workbench) or visit the site root.
The **Kernel session** panel checks the Application Server version, Form
Catalog and TaskDaemon independently. It refreshes every ten seconds while
visible. Resource counts reflect the Workbench catalog. Job counts cover
the monitor's retained jobs across the session. Follow the latest job to
inspect its ledger. **Open PageRank in Automation** creates an editable
draft. You choose when to preview it and when to run it.

The recorded study below the live panel asks
[The job succeeded. Did the Form?](../../gds/Doctrine/REFERENCES/form/return-judgment.md).
Switch between **Named graph** and **In memory**. Both PageRank jobs finished
successfully. Only one return met its contract. **Inspect this Form** opens
the matching recording in Forms. **Agent evidence** opens the same run as
structured facts. The interpretation on the page is a curated reading of
those facts.

The graph, referral counts and PageRank scores come from the same five
sample contacts. Select a contact in the graph or chart, then switch measures.
The recorded PageRank run stopped after 50 iterations without converging.
[Agent context](http://127.0.0.1:3000/workbench/context) provides the
selected contact and measure alongside the full recording and catalog counts.

The home page works without PostgreSQL or a running Kernel. Opening a study
starts no job. Use **Business demo → Overview** for the original revenue and
invoice dashboard.

Home checks the Application Server and Jobs monitor independently every
10 seconds while visible. The referral study stays labeled as a recording
even when the Kernel is connected. **Open Analytics GQL** leads to the
live query browser when the local Application Server is available.

For a local production build alongside another dev session, run the following
from `model/workbench` with the example ports free.

```sh
PORT=3001 ORGANON_APP_PORT=8081 corepack pnpm workbench --demo --production
```

Open [Workbench on port 3001](http://127.0.0.1:3001/workbench). This uses
the same private PostgreSQL demo directory as development. Each Kernel
session has its own job monitor and in-memory graph catalog. Stop the
session with Ctrl+C before rebuilding the production bundle.

## Run the local demo

From the Organon workspace root, with workspace dependencies installed, run

```sh
corepack pnpm --filter dashboard-v4 run demo
```

For live editing, append `--dev`. Both modes use Webpack to resolve the workspace TypeScript sources with ESM `.js` imports.

Open [the business overview](http://127.0.0.1:3000/dashboard). Use the terminal URL if port 3000 was occupied. Stop with Ctrl+C.

The demo uses Bash and PostgreSQL server and client tools on Linux. It starts a private PostgreSQL cluster over a Unix socket with peer authentication. Data persists under `$XDG_DATA_HOME/organon/dashboard` (normally `~/.local/share/organon/dashboard`). It applies the checked-in migrations and loads fictional contacts, example customers, invoices and monthly revenue once. Subsequent launches keep your changes. The demo sets its own `DATABASE_URL` for this process.

The paid and pending cards summarize invoices. The chart reads independent monthly revenue records. The demo has no sign-in or authorization layer. Keep it on loopback with sample data.

## Form Catalog

Open [Form Catalog](http://127.0.0.1:3000/catalog) under Workspace.
The connected Dashboard reads a single [Form Catalog](../../gds/doc/FORM-CATALOG.md)
through `form_eval.catalog`. Searching and inspecting an entry never submits a job.

- Search for `maxIterations` and select PageRank to inspect its operator, modes and default Config.
- Choose **Open in Automation** on a live algorithm to start a single-call draft. Opening it submits no job.
- Filter **Frame Components** and select Model, Feature or Plan to inspect their declared tables and columns.
- **Resources** shows GraphStores and Datasets for the Workbench database, plus GML recipes and trained Models for the Workbench user. Refresh discovers saved Collections manifests after restart. File status describes presence only. Loading rows is a separate Collections operation.
- [**Last snapshot**](http://127.0.0.1:3000/catalog?view=saved) shows the last [JSON record saved through the Kernel](../../gds/doc/FORM-CATALOG.md#json-snapshots-and-live-resources) for this user and database. It includes the capture time. The Dashboard is read-only. Use **Live catalog** to check current availability before opening Automation.

When the Kernel is offline or unavailable, the live page identifies the recorded
Shell operations and omits live defaults, schemas and resources.

## Algorithms and Automation

From the Organon root, start a local Application Server, its Jobs monitor and Next.js together.

```sh
pnpm --filter dashboard-v4 workbench
```

Open [Algorithms](http://127.0.0.1:3000/algorithms). Use the port printed by Next.js if different.
This command needs Cargo and the installed workspace dependencies. It runs without PostgreSQL.
Append `--demo` to also start the private PostgreSQL demo for the business pages.
Stop the launcher with Ctrl+C. It owns the Kernel process and its temporary monitor socket.
Set `ORGANON_APP_PORT` to change the Kernel port from 8080.

1. **Algorithms** uses Direct Compute on a synthetic graph with five contacts and five referrals.
   Run PageRank, inspect the scores and expand the resolved Kernel settings. Try breadth-first
   search with `{"sourceNode":0}`. The menu comes from `algorithms/list`. Only read-only
   modes appear here because direct mutation would replace a catalog graph.
2. [Automation](http://127.0.0.1:3000/automation) opens the referral Form program from Doctrine.
   PageRank writes a temporary rank property. WCC runs on the resulting graph and
   checks connectivity using links alone. Select a Shell call to edit its mode
   and JSON settings, reorder steps and preview the
   Kernel's compiled dependencies. Run the pipeline to inspect individual call outcomes,
   the Form judgment and the corresponding TaskDaemon job. Editing invalidates the preview.
   Evaluation prepares a fresh Form. Pipeline results here are receipts, and the working
   graph is discarded. The editor supports up to eight distinct algorithms because
   `opInputs` identifies settings by component name. Even a single step uses
   the Form application. Old `/algorithms?pipeline=referrals` bookmarks redirect here.
3. **Agent context** displays the selected graph, steps and the same result or receipt.
   Direct Compute and previews do not submit jobs. The first sample request seeds the
   graph in the private `workbench` user and `algorithm-sample` database.
4. Expand **Direct Compute IR** or **Pipeline IR** below the workbench. With a live
   catalog, **Next request** compiles the current editor settings locally. The server
   adds the session when you submit. After preview, compare the proposed evaluation
   with **AppFrame**. After execution, **Form IR** shows the contract and linked
   operations when supplied by the Kernel. **Fact trace** shows the input to Agent
   context. Recorded examples only expose the evidence saved with them.

To connect to an [existing Application Server](../../gds/doc/APPLICATION-SERVER.md),
export its `ORGANON_APP_TOKEN` and `ORGANON_APP_PORT` in the Next.js terminal and run
`pnpm --filter dashboard-v4 dev`. For Jobs, both processes need the same `ORGANON_TASK_SOCKET`.
The graph menu also includes catalog entries for `ORGANON_WORKBENCH_USER` and
`ORGANON_WORKBENCH_DATABASE` (both default to `contact-demo`). Refresh after loading graphs.
The token stays on the server. Keep this trusted local Dashboard on loopback.
Without a connection, the page displays labeled recordings and disables execution.

## Doctrine and Workbench

Choose **Why does WCC wait?** in the recorded library or open **Doctrine** in Automation.
Switch PageRank between `mutate` and `stream` and watch WCC’s prerequisites.
The [lesson](../../gds/Doctrine/REFERENCES/shell/referral-plans.md) uses
two recorded AppFrame previews. Switching between them leaves the editor and
its live preview untouched. The Shell’s Agent context includes the
same requests and compiled plans under `referralStudy`.

Open [Shell](http://127.0.0.1:3000/doctrine/shell) to search
Components by task, name, Form operator or mode. Try `shell.analytics` to
see the Analytics entries, or `algo.bfs` to compare breadth-first and
depth-first search. Copy the [Form operator](../../gds/Doctrine/WORKBENCH.md#component-names-and-form-operators)
and use the adjacent Component name as the `opInputs` key.
Choose a pipeline, then select a step to read its settings. The [terminal commands](../../gds/Doctrine/WORKBENCH.md#shell-manual)
run from the Organon root. **Rank contact referrals** opens the sample
pipeline in [Automation](http://127.0.0.1:3000/automation?pipeline=referrals) without starting a job.
Use [Forms](http://127.0.0.1:3000/forms) to inspect a recorded program, its plan and the return judgment.
For a single Direct Compute call, open [Algorithms](http://127.0.0.1:3000/algorithms).

Open the [recorded library](http://127.0.0.1:3000/doctrine?view=library) and switch between **Count Links**
and **Count Tokens**. Two analyses of “runs” share a single Token. The three
illustrated studies below let you track a row across batches, inspect an
empty batch and explore the recorded query over Doctrine itself. All four
studies use the [BaseFrame recordings](../../gds/fixtures/collections/dataset/baseframe).

Choose **Browse collection** to search by question, topic or Rust example.
Select **Needs a lesson** to
review examples that have no paired exemplar. Save questions to a browser-local
reading list and export the selection as JSON. The [Agent context](http://127.0.0.1:3000/doctrine/context)
reports the shared catalog and recorded review independently of personal bookmarks.

See [Curate a lesson](../../gds/Doctrine/WORKBENCH.md#curate-a-lesson)
for the publishing and verification steps.

On **Workbench**, select Bea, switch to **PageRank** and open **Doctrine**.
The panel follows your selection. **Read Exemplar 034** opens the
[lesson](http://127.0.0.1:3000/doctrine?example=dataset_bf_path_gql_surprisal#reading)
in another tab, so you can return to the same graph. Try explaining why
three referrals to Astra count three times but two analyses of “runs” count
as one occurrence. **Agent context** on each page includes the same principle.

Analytics, Analytics GQL, Forms and Jobs also offer a Doctrine panel with a
[Kernel reading](../../gds/Doctrine/REFERENCES), an exercise and recorded
output. You can consult the contact example while editing your own GQL query.

## Analytics

[Analytics](http://127.0.0.1:3000/analytics) brings together the worked
`shell.analytics` calls and the recorded BaseFrame studies. **Analyze
documents** opens the host-bound example in Shell.

### Analytics GQL

Open the [Analytics GQL](http://127.0.0.1:3000/analytics/gql) to query the
contact graph or another graph in the local catalog. Use `pnpm workbench`
from `model/workbench` for live queries. **Preview query** checks the Form,
then **Run query** starts a job. Editing the query clears the preview.
**Form IR** shows the request, AppFrame plan and returned Agent context.
Without the Application Server the page shows a recorded run.
See the [Analytics GQL manual](../../gds/Doctrine/REFERENCES/shell/analytics-gql.md)
for the supported one-hop patterns and the 100-value receipt limit.

### Shell Analytics and the live MetaFrame

Start `pnpm --filter dashboard-v4 workbench` at the repository root.
On a local Dashboard configured with the Application Server token,
[Doctrine](http://127.0.0.1:3000/doctrine) opens the **Model builder**.
Offline it opens the [recorded library](http://127.0.0.1:3000/doctrine?view=library).
Existing links to individual examples still open their recordings.

* [Build a Model](http://127.0.0.1:3000/doctrine?view=model).
  Select **Analyze Model** to see the authored marks, their grounds,
  dependencies and Plan order. **Run Model** starts a job and shows
  the columns it produced. Try changing the sort that `citations` provides
  to `Quantity`. Analyze again and inspect the link to `references`.
  The editor retains the last fitted schema until reset or navigation.
  Each change clears the displayed evidence. **Model IR** includes
  the Form, the Kernel preview and, after Fit, the live Agent context.
  [Shell → analytics.sml](http://127.0.0.1:3000/doctrine/shell?component=analytics.sml)
  also links to this editor.

* [Design an experiment](http://127.0.0.1:3000/doctrine/experiments).
  Set rules for token recognition, review the full crossing and choose
  **Run experiment** to fit each trial. Filter the paired observations
  to see how a zero average effect can coexist with a counterexample.
  [Try the three-factor revision](../../gds/Doctrine/WORKBENCH.md#review-and-revise-a-live-study)
  and inspect the Form, AppFrame and execution evidence in **Experiment IR**.

* [Query a fitted Model](http://127.0.0.1:3000/doctrine?view=designer).
  Start with **Two hops**, select **Preview query**, then **Fit & query**.
  Pin that result, follow a Feature back to the editor and run the same
  query after a revision. Each job queries its own native SML stage.
  The [five exercises](../../gds/Doctrine/WORKBENCH.md#query-a-fitted-model)
  explore dependencies, decisions, refusal grounds and the governing Model.
* [Measure a GQL result](http://127.0.0.1:3000/analytics/gql?model=measure).
  Preview and run the query with both units allowed. Keep the query fixed
  and allow only bytes. Compare the admitted column and the refusal ground.
  The MetaFrame receives every match, even when the receipt stops at 100 rows.
  Choose **BaseFrame only** to run the query independently.
* [Check Doctrine 038](http://127.0.0.1:3000/doctrine/features).
  Select **double**, then **Preview Model** and **Run Model**. The diagram
  follows the recording. The live panel compares the independent Kernel
  result with it. **Model IR** contains the submitted Form, AppFrame plan
  and live Agent context. **Inspect job** opens the TaskDaemon ledger.
  [Query the Feature graph](http://127.0.0.1:3000/analytics/gql?study=features)
  follows the recorded provider links in the same study graph.

A successful job can return refused Features. See the
[Shell Model contract](../../gds/doc/OCULUS-CONTROL-FLOW.md#workbench-models)
for the difference between the schema check and the execution outcome.

### Doctrine studies

[Document judgments](http://127.0.0.1:3000/doctrine/documents) follows a row
across [all three Frames](../../gds/Doctrine/WORKBENCH.md#one-document-three-frames).
The selected document and premise determine the Agent evidence. Shell
links back to the study from `analytics.execute`.

[Feature dependencies](http://127.0.0.1:3000/doctrine/features) compares five
MetaFrame fits on the same input. Select a Feature to change its mark or
**Restore all** to compare the full result. The selected row determines
the [Agent evidence](http://127.0.0.1:3000/doctrine/features/context?conflict=plus&input=2).
[Exemplar 038](../../gds/Doctrine/EXEMPLARS/dataset/038-feature-dependencies.md)
explains how to refresh the recording.

[LogicFrame studies](http://127.0.0.1:3000/doctrine/logicframe/corpus)
cover a revised tagset, an unassessed document and a counterexample.
Each selection has a shareable URL and an **Agent evidence** link.
[Exemplars 039–041](../../gds/Doctrine/WORKBENCH.md#three-logicframe-studies)
use independent Rust recordings and require no live jobs.

In [Doctrine](http://127.0.0.1:3000/doctrine), use **Test a verb** to compare
the actions of a shared subject with the verb recorded for each sentence.
[Exemplar 036](../../gds/Doctrine/EXEMPLARS/dataset/036-sentence-scope.md)
explains the query. [Agent evidence](http://127.0.0.1:3000/doctrine/context?example=dataset_bf_path_gql_scope&sentence=s1&verb=v2)
shows the three Links for a selection. The Dashboard reads the recording offline.
Refresh it from the Organon root with
`cargo run --locked -p gds --example dataset_bf_path_gql_scope -- --record`.

## DataFrame lessons

Open [Design → DataFrame](http://127.0.0.1:3000/dataframe). Select Tuesday's
seeded rolls. Compare **Full bags**, **Leftovers** and **Divide**. Switch
from **One per day** to **Two tables** to give each variety its own bag size.

Choose **Compare, filter & summarize**. Select the missing count for Wednesday's
seeded batch and switch from **Keep matches** to **Remove matches**. The
second result has two rows and one known count. Set **>** and **30 rolls**
with **Keep matches** to explore an empty result.

In **Clean & count labels**, compare batches 4 and 5 under **Lowercase**.
The labels look the same. Select **Normalize** to see their two counts
merge. Select a group to find its first batch and inspect its Unicode
code points and byte length.

In **Price an order**, choose order 1. Follow its three rolls through
**Array**, **Struct** and **Unnest**. The pair of counts becomes three
named columns once the total has been added. Try the empty fourth order.

The page reads [arithmetic](../../gds/fixtures/collections/dataframe/dataframe_arithmetic.json),
[selection](../../gds/fixtures/collections/dataframe/dataframe_selection.json),
[label](../../gds/fixtures/collections/dataframe/dataframe_labels.json)
and [order](../../gds/fixtures/collections/dataframe/dataframe_nested.json)
results recorded by the Rust client.
Refresh and verify them from the workspace root.

```sh
cargo run --locked -p gds --example dataframe_arithmetic -- --record
cargo run --locked -p gds --example dataframe_selection -- --record
cargo run --locked -p gds --example dataframe_labels -- --record
cargo run --locked -p gds --example dataframe_nested -- --record
cargo test --locked -p gds --example dataframe_arithmetic --test dataframe_arithmetic
cargo test --locked -p gds --example dataframe_selection --test dataframe_selection
cargo test --locked -p gds --example dataframe_labels --test dataframe_strings
cargo test --locked -p gds --example dataframe_nested --test dataframe_nested
```

Embed `SelectionLesson` from `@view/dataframe/selection` with the parsed
`selection` data from `@model/dataframe` for the whole exercise.
For text, embed `LabelLesson` from `@view/dataframe/labels` with `data={labels}`
from the same model. For orders, import `NestedLesson` from
`@view/dataframe/nested` and pass `data={nested}`.
Import `FrameTable` and `SeriesDetails` from `@view/dataframe/frame` to
present a table on another page. The host supplies rows, typed columns,
the selected cell and a callback. In BaseFrame the same selection controls
the graph trace. In DataFrame it follows the operands into the result.

## BaseFrame design

Open [Design → BaseFrame](http://127.0.0.1:3000/baseframe). Choose **Token
and Lemma**, then select a walk in **Graph**. Switch to **GQL** and select
a result cell. **Schema** shows which graph role and expression supplied
that field. **Trace in Graph** returns to the selected walk.

Select a Component in the diagram to inspect the same study in **Polars**.

- **Node** shows the collected DataFrame, Series types, distinct counts and null counts.
- **Link** shows the LazyFrame operations and expressions. Compare **Same Token**
  with **Distinct Links** to see how the two graph constraints become filters.
- **Path** shows the resolved and optimized plans. Select an operation to inspect
  its expression inputs and output schema. Positions are local to each plan.
  Expand **Path replay** to compare the original and recollected fingerprints.

The Kernel records the data, bindings, expressions and plans. The Dashboard
supplies the explanatory readings. The proposed MetaFrame checks under
**Schema** are design questions. The [GQL browser](http://127.0.0.1:3000/analytics/gql)
opens a separate query session.

The same studies appear in [Analytics](http://127.0.0.1:3000/analytics#studies).
This page works without PostgreSQL or a daemon. Its two studies come from
[Exemplar 034](../../gds/Doctrine/EXEMPLARS/dataset/034-baseframe-gql.md).

- **Token and Lemma** highlights the two Links of a selected walk back to the same Token.
- **Unigram surprisal** connects each word's information content to the Tokens that supplied its count.

**GQL notation** explains the recorded Rust queries. They use features
beyond the one-hop Analytics GQL browser. The page
reads the [Rust recording](../../gds/fixtures/collections/dataset/baseframe/dataset_bf_path_gql_surprisal.json)
for the results, bindings, authored and optimized Polars plans and replay
fingerprints. **Agent context** serves the same study and selected row as
[JSON](http://127.0.0.1:3000/analytics/context?study=surprisal&row=1).

To refresh the recording, run the following from the Organon root and restart
the Dashboard. Polars can change cache IDs and predicate order between runs.

```sh
cargo run --locked -p gds --example dataset_bf_path_gql_surprisal -- --record
```

## MetaFrame design

[Design → MetaFrame](http://127.0.0.1:3000/metaframe) takes the two recorded
BaseFrame results from Exemplar 034 and asks what each row means. The
Dashboard simulates the proposed rules locally. Only the given rows are
Kernel evidence.

1. In **Token and Lemma**, select the returned Token to trace both walks.
   Choose **Keep walks**. The key now repeats. Change only the Model to
   **Ordered walk** and see why two rows can return with `supported = false`.
2. In **Unigram surprisal**, select **sing**. Choose **As given** to try
   using its probability as bits. Change the Feature to **bits** to read
   the recorded value directly, or reset to compute it from `p`.

## Form Manager

Open [Forms](http://127.0.0.1:3000/forms) in the sidebar. The **Form Manager** page keeps the selected run available to its tools. It starts with the Kernel's [recorded PageRank response](../../gds/fixtures/collections/form/form_pureform_shell_dispatch/02-form-response.json).

The **Form Inspector** tool groups several widgets around that run. **GivenForm** shows the general specification (PureForm) alongside its application to a particular domain. If the run includes several applications, use **ApplicationForm** to switch between them. **Run evidence** shows whether the task ran successfully, whether the record is internally consistent (organic unity), and whether the Form received everything it required (return judgment).

**Open JSON** reads one saved TSJSON `form_eval.evaluate` response (up to 4 MiB) locally in the browser. Opening a response never runs the program. The [shared Model schema](../src/sdsl/form-reflection.ts) checks the record's structure. It cannot authenticate a local file. **Agent context** displays and downloads the same selected evidence. The [server endpoint](http://127.0.0.1:3000/forms/context) serves the original example by default. Form Manager runs without a database or an active daemon.

### Compare two Contact runs

Expand **GDSL / SDSL IR**. For Contact, compare the current **Record SDSL** and
[Program](app/data/contact-program.ts) with the recorded **Contract** and
**AppFrame** compilation. For PageRank, **Linker** contains the operation sequence
and the rationale for each binding. Older recordings may omit those fields.
**Evaluation** shows the return judgment separately from job completion.
**Download IR** saves every available section, including the **Fact trace** used
for Agent context. A local file supplies only its own validated evaluation evidence.

Start the Dashboard with `pnpm --filter dashboard-v4 dev` and open [Forms](http://127.0.0.1:3000/forms).
Both Contact recordings use five synthetic contacts, five directed referrals and the same PageRank settings.
The only change in the evaluation request is `outputGraphName`.

| Recorded run | What the Agent and the human can verify |
| --- | --- |
| [Contact · In memory](http://127.0.0.1:3000/forms/context?run=ephemeral) | TaskDaemon completed the job and the Form accepted the return. |
| [Contact · Named graph](http://127.0.0.1:3000/forms/context?run=published) | TaskDaemon completed the job and the script read the ranks from `ranked-contacts`. The Form required an additional `dataset_artifact` and rejected the return. |

To run the [experiment](../examples/contact-referrals.ts) from the workspace root with a fresh Kernel session, use

```sh
pnpm exec tsx --tsconfig model/examples/tsconfig.json model/examples/contact-referrals.ts
```

The script validates synthetic records with the Dashboard Contact schema and sends node IDs and links to the graph.
It first checks that selecting the graph alone produces no task. For each PageRank run it compares the
previewed component plan with the job recorded by the same session's TaskDaemon. Each evaluation prepares
its own AppFrame. The named graph lasts for the session. Append `--record` to refresh the bundled
previews, Form evidence and scores in `app/data/contact-referrals.json`. The page reads these recordings
without starting a Kernel or loading contacts from PostgreSQL.

To run the same script against the [local REST Application Server](../../gds/doc/APPLICATION-SERVER.md#run-the-typescript-contact-experiment),
set `ORGANON_APP_TOKEN` and append `--rest`. The server retains the demo graphs and
job history after the script exits. Add `--record` only if you want to update the bundled recordings.

## Live TaskDaemon jobs

Open [Jobs](http://127.0.0.1:3000/jobs) in the running Dashboard. In another terminal, from the workspace root, run

```sh
corepack pnpm --filter dashboard-v4 run jobs
```

The [TaskFrame example](../../gds/examples/taskframe_daemon.rs) runs a traversal, a deliberately invalid Dijkstra call and a PageRank job stopped by the daemon. The last job adds a PageRank property and then runs WCC on the resulting graph. Press Enter to run them again on the same daemon. Type `q` and press Enter to close the session. Jobs also works with `corepack pnpm --filter dashboard-v4 run dev` and requires no database.

The page reads the selected daemon every 750 ms while visible. Select a status to filter, search by owner, job ID, task, stage or component, and select a job to inspect its ledger. Pause freezes the view while the Kernel keeps working. A disconnected view keeps the last confirmed snapshot and retries. A connected empty table means the session has no retained jobs.

For graph jobs the Kernel can supply two optional fields in the same version 1 snapshot.

- **GDSL plan** (`gdsl`) shows the compiled Shell components in execution order. Numbers refer to the original declarations, starting at 1 on screen and 0 in JSON. A component can require a later declaration. Analytics calls carry the direction `analytic` and GML calls carry `synthetic`. Check the ledger for which calls actually ran. Plans above 64 components carry only a count to avoid displaying incomplete dependencies.
- **Estimated graph memory** (`graphStore`) compares the input graph after seed with the graph returned by compute, when available. It uses the [catalog estimate](../../gds/src/types/catalog/in_memory.rs), which can undercount array properties. Jobs may share graphs. These values cannot be summed to obtain process memory or storage totals, and the output sample says nothing about persistence or disk I/O.

The [Kernel monitor](../../gds/src/applications/services/task_monitor.rs) sends one read-only TSJSON snapshot per local Unix socket connection. The example and the Next server default to `$XDG_RUNTIME_DIR/organon-jobs.sock`. To monitor a different session, set `ORGANON_TASK_SOCKET` in both processes to the same absolute path in a private directory. Only one publisher can own a path. Keep the Dashboard on loopback for trusted local use.

For example, to watch Form evaluations issued by an Agent instead of the sample, quit the sample and start the Agent's `tsjson_cli --session` process with `ORGANON_TASK_SOCKET="$XDG_RUNTIME_DIR/organon-jobs.sock"`. Each CLI session retains its own TaskDaemon across `form_eval` requests. It also accepts `{"op":"task.snapshot"}` on stdin. A Rust host can hold a `TaskMonitor::bind(path, server.task_daemon())` guard for the lifetime of its Form Server. Only jobs submitted to that daemon appear.

- [Snapshot](http://127.0.0.1:3000/jobs/snapshot) validates the [shared Model schema](../src/sdsl/task-snapshot.ts). It shows all active jobs and up to 50 retained ended jobs, newest admissions first. Each job carries its latest 48 lifecycle events, newest first, timed from acceptance. The call count includes all calls that reached an outcome. The projection omits free-text notes, failure messages, call details and evidence references.
- [Agent context](http://127.0.0.1:3000/jobs/context) projects a fresh snapshot through [taskContext](../src/sdsl/task-context.ts). Each job is one observed fact with its Kernel ID and ledger. This endpoint stays live while the human view is paused.

## Read and write paths

The Dashboard runs on Next.js 16, React 19, Recharts 3 and Prisma 7. Use Node 22.12 or newer in the 22.x line. Prisma generates a dashboard-specific client in `generated/prisma`. The CLI, client and PostgreSQL adapter are pinned together.

The [dashboard controller](app/controller/dashboard.tsx) asks the model for a single PostgreSQL snapshot of customer counts and invoice totals. The view formats the cents as dollars. Empty tables yield zeros. Failed queries display an unavailable message.

The [record controller helper](app/controller/record.ts) reads fields from the input schema and passes validated values to the model. Contacts derive their input schema from Features. Invoices and customers use explicit Zod schemas. All three render the same [React form](app/graphics/form/record.tsx) with pending state and field errors. Customer photos use local paths such as `/customers/amy-burns.png`.

From this package, `corepack pnpm run lint` checks the application, `corepack pnpm run typecheck` checks application types, and `corepack pnpm test` runs the controller, schema and adapter tests. With the demo running, `corepack pnpm run test:db` migrates a temporary database in its private cluster, runs the model tests and removes the test database. The legacy view and widget specs target earlier interfaces and are outside these checks.

## Contacts and Model:Feature

Start with [Model, Features & Plans](http://127.0.0.1:3000/contacts/design) to inspect the design, then open the [directory](http://127.0.0.1:3000/contacts). Contacts are separate from billing customers. The demo requires a name and a unique email, normalizes email to lowercase, and accepts a multiline postal address.

The [Contact declaration](app/data/schema/contact.ts) uses [defineRecord](../src/sdsl/record.ts) to specialize the [Logic SDSL schemas](../../logic/src/schema/sdsl.ts). The ordered Features determine the Zod validator, Form Shape and table columns. Each [Plan](../src/sdsl/record-plan.ts) belongs to the same Model and describes one controller operation.

| Plan | What the Dashboard does |
| --- | --- |
| List | Orders by the declared Feature and direction, breaking ties by record ID. The Plan sets the page size. |
| Search | Filters the list by the declared Feature IDs. Prisma uses the same filter for the rows and the count. |
| Create and Edit | Validate all submitted Features. Edit takes the record ID from the route. |
| Delete | Removes a confirmed record by ID. |

Expand Search to see its declaration. Removing `address` from its `featureIds` in the Contact declaration excludes addresses from directory searches while keeping the form and table intact.

[prepareRecord](../src/sdsl/record-model.ts) validates a declaration and builds its value validator. An Agent can pass the resulting specification directly to `recordContext`. The Dashboard uses `defineRecord` to also call `recordShape` on that specification. For example, the Agent sees an `address` Feature and the Form renders a `textarea`.

[JSON](http://127.0.0.1:3000/contacts/schema) returns the specification, the Form Shape and an Agent context. [recordContext](../src/sdsl/record-context.ts) publishes three Feature facts and five Plan facts through a request-local EssenceAgentRuntime. Dependencies link Plans to the Features they read or write. Only Features count as form fields. Inspecting the design requires no database.

### Follow the Agent trace

Open [Agent trace](http://127.0.0.1:3000/contacts/trace) and select Email.
The left side uses the same React field renderer as the Contact editor.
The right side shows the value of the asserted Agent fact. Follow **Search**
under **Read by** to see the Plan and navigate back to any Feature it reads.
Inspecting a Plan never runs a database operation.

Expand **Middleware trace** to inspect the bus event, AgentController query,
AgentView fact and complete context. [Trace JSON](http://127.0.0.1:3000/contacts/trace/context)
defaults to Email. Supply a fact ID such as
[`sdsl.PlanSpec:contact.search`](http://127.0.0.1:3000/contacts/trace/context?fact=sdsl.PlanSpec%3Acontact.search)
to query a different declaration. The [Model SDK example](../doc/INDEX.md#follow-a-declaration-through-agent-mvc)
shows how to use the same controller from TypeScript.

This first record SDSL supports one Model and string Features. The Prisma schema and migration are maintained explicitly, including the database index enforcing email uniqueness. The trace runs the local TypeScript Agent MVC classes. It requires no LLM, PostgreSQL or Rust MetaFrame.

## Use your own database

Set `DATABASE_URL` in `model/workbench/.env` for a dedicated PostgreSQL database. From that directory run `corepack pnpm run generate`, `corepack pnpm run migrate` and `corepack pnpm run dev`. This path leaves seeding to you.

## Dashboard architecture

The Organon Dashboard is also the reference implementation for generating schema-driven applications from Model and Feature declarations.

### 5-Layer Architecture

The application is structured into 5 distinct layers:

1.  **`(controller)`** (`app/(controller)`): **Routing Layer**

    - Next.js App Router file-system based routing.
    - Responsible for URL mapping and delegation to the Logic Layer.
    - Key file: `page.tsx`

2.  **`controller`** (`app/controller`): **Logic Layer**

    - Orchestration classes.
    - Handles business logic flow, data fetching via Model, and selection of View.
    - Example: `CustomerController`

3.  **`view`** (`app/view`): **Presentation Layer**

    - View Logic classes.
    - Responsible for preparing data for display (formatting, shaping) and selecting the concrete UI Strategy.
    - Example: `CustomerView`

4.  **`graphics`** (`app/graphics`): **UI Layer**

    - Pure React Components.
    - Reusable UI elements (Forms, Tables, Charts).
    - "Dumb" components that render data shapes.

5.  **`model`** (`app/model`): **Data Layer**
    - Data Access and Schema validation.
    - Extends `BaseModel` for consistent behavior.
    - Wraps Zod Schemas (`shape`) and Prisma Client (`data`).
    - Example: `CustomerModel`

## Pure Formal Ontology

This structure is designed to support a "System of Given Forms" generated from a "Rational System of Pure Forms".

- **Model**: Represents the **Substance** (Data/Being).
- **View**: Represents the **Manifestation** (Appearance/Essence).
- **Controller**: Represents the **Mediation** (Concept/Notion).

The Code Generator can synthesize these layers from a high-level Logic Model, ensuring that the implementation strictly follows the formal definitions of the entities.

| Layer     | Dashboard Component | Pure Form Primitive         | Role                     |
| :-------- | :------------------ | :-------------------------- | :----------------------- |
| **Logic** | `controller/*`      | `model/sdsl/FormController` | Mediation (Concept)      |
| **View**  | `view/*`            | `model/sdsl/FormView`       | Representation (Essence) |
| **Model** | `model/*`           | `logic/schema/FormShape`    | Substance (Being)        |
| **Data**  | `prisma/*`          | `logic/relative/FormEntity` | Storage                  |
| **UI**    | `graphics/*`        | -                           | Manifestation            |

## Reverse Engineered Codegen Architecture

This exemplar serves as the blueprint for the "Zod First" generation pipeline.

### The "Zod First" Pipeline

1.  **Input**: Pure Form Logic Definition (e.g., `Customer` Entity).
2.  **Transformation**:
    - Generate Zod Schemas (`FormShape`) -> `app/data/schema/*.ts`
    - Generate Prisma Models (`FormEntity`) -> `app/data/prisma/schema.prisma`
3.  **Synthesis**:
    - Generate `Model` class extending `BaseModel`.
    - Generate `View` class extending `FormView`.
    - Generate `Controller` class extending `FormController` (conceptually).
    - Generate Next.js Route Handlers (`app/(controller)`).

### Template Skeleton

The Code Generator targets the following "Skeleton" structure:

```text
app/
├── (controller)/
│   └── __entity_plural__/      # Next.js Route Handlers
│       ├── page.tsx            # List View
│       ├── create/page.tsx     # Create View
│       └── [id]/
│           └── edit/page.tsx   # Edit View
├── controller/
│   └── __entity__.tsx          # Orchestration Logic
├── view/
│   └── __entity__.ts           # Presentation Logic
├── model/
│   └── __entity__.ts           # Data Logic
├── graphics/
│   ├── form/                   # UI Components
│   └── schema/                 # Display Schemas
└── data/
    └── schema/
        └── __entity__.ts       # Zod Definitions
```
