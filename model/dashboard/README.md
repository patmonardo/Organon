# Organon Dashboard

The Dashboard lives in `model/dashboard` and keeps the pnpm package name
`dashboard-v4`. From that directory, run `pnpm workbench --demo` to start
the Application Server, live Jobs monitor, private PostgreSQL demo and Next.js
development server together.

## Run the local demo

From the Organon workspace root, with workspace dependencies installed, run

```sh
corepack pnpm --filter dashboard-v4 run demo
```

The demo builds the app before starting it. For live editing, use `corepack pnpm --filter dashboard-v4 run demo --dev` instead. Run one mode at a time on port 3000. Both commands use Webpack to resolve the workspace TypeScript sources with ESM `.js` imports.

Open [the dashboard](http://127.0.0.1:3000/dashboard). Use the terminal URL if port 3000 was occupied. Stop with Ctrl+C.

The demo uses Bash and PostgreSQL server and client tools on Linux. It starts a private PostgreSQL cluster over a Unix socket with peer authentication. Data persists under `$XDG_DATA_HOME/organon/dashboard` (normally `~/.local/share/organon/dashboard`). It applies the checked-in migrations and loads fictional contacts, example customers, invoices and monthly revenue once. Subsequent launches keep your changes. The demo sets its own `DATABASE_URL` for this process.

The paid and pending cards summarize invoices. The chart reads independent monthly revenue records. The demo has no sign-in or authorization layer. Keep it on loopback with sample data.

## Algorithms workbench

From the Organon root, start a local Application Server, its Jobs monitor and Next.js together.

```sh
pnpm --filter dashboard-v4 workbench
```

Open [Algorithms](http://127.0.0.1:3000/algorithms). Use the port printed by Next.js if different.
This command needs Cargo and the installed workspace dependencies. It runs without PostgreSQL.
Append `--demo` to also start the private PostgreSQL demo for the business pages.
Stop the launcher with Ctrl+C. It owns the Kernel process and its temporary monitor socket.
Set `ORGANON_APP_PORT` to change the Kernel port from 8080.

1. **Direct Compute** starts on a synthetic graph with five contacts and five referrals.
   Run PageRank, inspect the scores and expand the resolved Kernel settings. Try breadth-first
   search with `{"sourceNode":0}`. The menu comes from `algorithms/list`. Only read-only
   modes appear here because direct mutation would replace a catalog graph.
2. **Pipeline** starts with PageRank writing a temporary rank property and weakly connected
   components reading the working graph. Edit JSON settings, reorder steps and preview the
   Kernel's compiled dependencies. Run the pipeline to inspect individual call outcomes,
   the Form judgment and the corresponding TaskDaemon job. Editing invalidates the preview.
   Evaluation prepares a fresh Form. Pipeline results here are receipts, and the working
   graph is discarded. The editor supports up to eight distinct algorithms because
   `opInputs` identifies settings by component name.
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

Open the [Shell manual](http://127.0.0.1:3000/doctrine/shell) to search
Components by task, name or mode. Choose a pipeline, then select a step to
read its settings. The [terminal commands](../../gds/Doctrine/WORKBENCH.md#shell-manual)
run from the Organon root. **Rank contact referrals** opens the sample
pipeline in Algorithms. Opening it starts no job.

Open [Doctrine](http://127.0.0.1:3000/doctrine) for the BaseFrame collection.
Search by question, topic or Rust example. Select **Needs a lesson** to
review examples that have no paired exemplar. Save questions to a browser-local
reading list and export the selection as JSON. The [Agent context](http://127.0.0.1:3000/doctrine/context)
reports the shared catalog and recorded review independently of personal bookmarks.

See [Curate a lesson](../../gds/Doctrine/WORKBENCH.md#curate-a-lesson)
for the publishing and verification steps.

Open **Doctrine** in BaseFrame, Forms or Jobs for a reading from the [Kernel references](../../gds/Doctrine/REFERENCES), a Workbench exercise and the recorded output of its Rust example. The Dashboard reads these sources at build time. The panel keeps the teaching example separate from your own records and live jobs.

## BaseFrame Manager

Open [BaseFrame](http://127.0.0.1:3000/baseframe) with the Dashboard running.
This page works without PostgreSQL or a daemon. Its two studies come from
[Exemplar 034](../../gds/Doctrine/EXEMPLARS/dataset/034-baseframe-gql.md).

- **Token and Lemma** highlights the two Links of a selected walk back to the same Token.
- **Unigram surprisal** connects each word's information content to the Tokens that supplied its count.

**GQL notation** displays the two queries as written in Doctrine. The page
reads the [Rust recording](../../gds/fixtures/collections/dataset/baseframe/dataset_bf_path_gql_surprisal.json)
for the results, bindings, authored and optimized Polars plans and replay
fingerprints. **Agent context** serves the same study and selected row as
[JSON](http://127.0.0.1:3000/baseframe/context?study=surprisal&row=1).

To refresh the recording, run the following from the Organon root and restart
the Dashboard. Polars can change cache IDs and predicate order between runs.

```sh
cargo run --locked -p gds --example dataset_bf_path_gql_surprisal -- --record
```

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

- **GDSL plan** (`gdsl`) shows the compiled Shell components in execution order. Numbers refer to the original declarations, starting at 1 on screen and 0 in JSON. A component can require a later declaration. Oculus operations are analytic and GML pipeline operations are synthetic. Check the ledger for which calls actually ran. Plans above 64 components carry only a count to avoid displaying incomplete dependencies.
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

Set `DATABASE_URL` in `model/dashboard/.env` for a dedicated PostgreSQL database. From that directory run `corepack pnpm run generate`, `corepack pnpm run migrate` and `corepack pnpm run dev`. This path leaves seeding to you.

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
