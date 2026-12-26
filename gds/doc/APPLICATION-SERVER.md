# Organon Application Server

The Kernel exposes three applications through one [ApplicationServer](../src/applications/server/mod.rs).
The Agent selects an application and an operation. TSJSON and REST share validation,
catalog selection, dispatch and the [response envelope](../src/applications/response.rs).

| Agent entry point | Application | Example operation | What the Agent addresses |
| --- | --- | --- | --- |
| Direct Compute | `algorithms` | `pagerank` | A procedure to run on a graph |
| Direct Collect | [`collections`](../src/applications/collections/README.md) | `baseframe.collect`, `language.tokenize` | A Frame or Component operating on an inline program |
| Direct Form | `form_eval` | `catalog`, `preview`, `evaluate` | The Form catalog or a Form to prepare or evaluate |

**Direct** describes what the Agent can address in one call. Each application
retains its own mediation. For Direct Form the AppDaemon supplies the catalog,
FormServer prepares Forms and AppFrame controls execution. Collections also
supports named Datasets and GraphFrame commands outside Direct Collect.

[GraphFrame commands](../src/collections/graphframe/commands/README.md) operate on
graphs. [Form catalog operations](../src/applications/form/graphs.rs) manage their
names. Both see the same graphs for the selected Agent and database.

Follow the [FormServer control flow](FORM-SERVER-CONTROL-FLOW.md) from the
PageRank request below through Form preparation, execution and return judgment.

Direct Compute and Form execution are independent entry points. The direct
[algorithms service](../src/applications/algorithms/service.rs) resolves catalog entries.
Pipeline training procedures use [AlgorithmMachinery](../src/applications/algorithms/machinery/algorithm_machinery.rs)
to manage progress. Each application retains its own execution rules.

## Run the local REST service

From the Organon workspace root, run

```sh
CARGO_PROFILE_DEV_DEBUG=0 cargo run --locked -j 3 -p gds --features rest --bin applications_http
```

The host binds to `127.0.0.1:8080`. Supply a different port after `--`, for example
`-- 8081`. The host prints a temporary bearer token at startup unless you set
`ORGANON_APP_TOKEN` in its environment. In a second Bash terminal, enter the token at the prompt.

```bash
read -rs -p 'Local application token ' ORGANON_APP_TOKEN
echo
api=http://127.0.0.1:8080/v0.3
organon_request() {
  curl -sS -H "Authorization: Bearer $ORGANON_APP_TOKEN" \
    -H 'Content-Type: application/json' "$api/$1" --data "$2"
}

organon_request collections/graphPut '{
  "user":{"username":"astra"}, "databaseId":"demo", "graphName":"contacts",
  "snapshot":{"nodes":[0,1,2],"relationships":[
    {"source":0,"target":1,"type":"REFERS_TO"},
    {"source":1,"target":2,"type":"REFERS_TO"}
  ]}
}'

organon_request form_eval/catalog '{"user":{"username":"astra"}, "databaseId":"demo"}'

organon_request algorithms/pagerank '{
  "user":{"username":"astra"}, "databaseId":"demo", "graphName":"contacts",
  "mode":"stream", "config":{}
}'

form='{
  "user":{"username":"astra"}, "databaseId":"demo", "graphName":"contacts",
  "program":{"morph":{"patterns":["algo.pagerank","form.return"]}}
}'
organon_request form_eval/preview "$form"
organon_request form_eval/evaluate "$form"
curl -sS -H "Authorization: Bearer $ORGANON_APP_TOKEN" "$api/task.snapshot"
```

The [Form Catalog](FORM-CATALOG.md) includes the new `contacts` graph in
`data.entries`. Catalog inspection, Direct Compute and preview create no
TaskDaemon jobs. The final snapshot should
show one PageRank job from the Form evaluation. A preview releases its
PreparedForm and the enclosed AppFrame. Evaluation prepares a new invocation
against the current catalog.

### Run the TypeScript Contact experiment

The [Contact experiment](../../model/examples/contact-referrals.ts) accepts
`--rest` to use the [HTTP KernelPort](../../model/workbench/app/model/application-rest.ts).
In the same second terminal, with the token from the previous step, run

```sh
export ORGANON_APP_TOKEN
pnpm exec tsx --tsconfig model/examples/tsconfig.json model/examples/contact-referrals.ts --rest
```

Set `ORGANON_APP_PORT` if the host uses a different port. Repeated runs replace
the two demo graphs in the `contact-demo` user and database. The named graph
remains readable after the script exits. The Form still reports the missing
`dataset_artifact` required by its return contract. Omit `--rest` to run
the experiment in a fresh TSJSON process.

### Observe the server in the Dashboard

On Linux, set the following variable in the server terminal **before** starting
the host. The [Dashboard Jobs page](../../model/workbench/README.md#live-taskdaemon-jobs)
uses this path by default when it runs under the same login.

```sh
export ORGANON_TASK_SOCKET="${XDG_RUNTIME_DIR:?}/organon-jobs.sock"
```

Only one publisher can own that socket. Use a separate private path in both
processes if another daemon already publishes there. The Dashboard reads the
job table over the Unix socket and needs no HTTP bearer token.

### Local access

Use this host for **trusted local clients only**. Anyone holding the token can
supply the same user, role and database fields as the local CLI and use all
three applications, including file and catalog operations. The token grants access
to the entire session. Keep the token and terminal output private.
The host has no individual Agent authentication or tenant isolation.

## Transport contract

Existing clients can still send `graph_store.put` and `graph_store_catalog` commands.
The [compatibility adapter](../src/applications/services/applications_dispatch.rs)
uses the same handlers and preserves the original response operation names.
The Rust module `applications::graph_store_catalog` and its wildcard re-exports
have been removed. Use `collections::graphframe::commands::configs` for graph inputs.

- REST accepts `POST /v0.3/{service}/{op}` with a JSON object containing the remaining
  arguments. Supply `user.username` and `databaseId`. The URL owns `facade` and `op`.
  Including either in the body is an error. The request body limit is 8 MiB.
- `GET /v0.3/version`, `GET /v0.3/ping` and `GET /v0.3/task.snapshot` are session operations.
  The HTTP adapter serializes application calls within a router while observations can
  proceed during a computation. The optional Unix `ORGANON_TASK_SOCKET` monitor
  observes that same TaskDaemon.
- TSJSON continues to accept the [existing envelope](TSJSON_NAPI_FACADE_V1.md).
  For example, the equivalent direct call in the same catalog is
  `{"facade":"algorithms","op":"pagerank","user":{"username":"astra"},"databaseId":"demo","graphName":"contacts","mode":"stream","config":{}}`.
- Both return `{ok, op, data}` or `{ok, op, error: {code, message}}`. HTTP adds a
  status code. Inspect the Form's return judgment even on HTTP 200. A completed
  evaluation may report missing evidence.

## Server and request lifetimes

The [server module](../src/applications/server/mod.rs) owns the Agent directory
and the session's TaskDaemon. The [services module](../src/applications/services/mod.rs)
supplies REST and TSJSON adapters, operation handlers and task observation.
Both transports call [the same dispatcher](../src/applications/server/dispatch.rs).

| Lifetime | What happens |
| --- | --- |
| Server | The host constructs one `applications::server::ApplicationServer` and keeps it across calls. |
| Agent | The first valid application envelope for a username initializes its AppDaemon and GraphDaemon. Subsequent calls reuse them across database changes. |
| Request | The caller selects a database and role. The server resolves a catalog view only for operations that need it. DirectCollect can execute with inline data. |
| Form | Preview and evaluation obtain a fresh FormServer from the AppDaemon. Catalog inspection needs no FormServer. |

Session observations and invalid envelopes leave the directory untouched.
The [lifecycle tests](../src/applications/server/tests.rs) exercise these boundaries.
Looking up a username initializes resources. The trusted local client remains
responsible for the identity it supplies.

A Rust host can pass the same server to `rest::router` and `tsjson::invoke_on`.
The [cross-transport test](../src/applications/services/rest/tests.rs) checks that
a Form evaluated through TSJSON appears in the HTTP job table with the plan that
HTTP previewed. Separate CLI and HTTP processes have separate in-memory state.

The [AppDaemon](../src/applications/server/daemon.rs) supplies the providers
for the [Form Catalog](FORM-CATALOG.md#lifetime-of-the-agents-catalog). It
shares graph, Dataset and GML providers across Form requests. Graphs are local
to the server and database. Recipes and trained Models are local to the Agent
within that server. Collections continues to share open disk manifests by
username and database within a process. Job monitoring remains session-wide.

For a Rust host, use `server.agent("astra").catalog(&db).pipelines()` to create
training recipes in this session. Standalone native procedures and the
one-shot `tsjson::invoke` adapter retain the original process stores.

The [Form Catalog snapshot](FORM-CATALOG.md#json-snapshots-and-live-resources)
persists an explicit record of the owner's view in `form-catalog.json`.
After restart, the live Catalog reads saved Dataset metadata directly from
Collections. A historical record never adds graphs, recipes or Models to
the new session. Set `GDS_COLLECTIONS_ROOT` before launch to choose the
shared storage root for both JSON files.
