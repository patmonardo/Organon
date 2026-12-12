# FlowQuery graph and source stack

Layer: Kernel. Target: conceptual validity and empirical adequacy. Source
mapping, reference cases and explicit capability limits preserve reflexive
consistency and dialectical mediation.

| FlowQuery | Rust |
| --- | --- |
| `graph/source_provider.ts` | `source_provider.rs`: capabilities, versioned requests, predicates, provider traits, read contexts and errors |
| `graph/source_context.ts` | `source_context.rs`: one snapshot per provider/query, page checks, cancellation, statistics and cleanup |
| `NodeSourceAccess`, `RelationshipSourceAccess` | `source_access.rs`: scan, lookup/start and stored-endpoint expansion with safe fallback/rechecks |
| Backend implementation | `polars_source.rs`: filters existing lazy plans, then collects and pages the result |
| `graph/default_graph.ts` | `default_graph.rs`: a native Polars default/named graph binding |
| Graph bindings in `graph/database.ts` | `database.rs`: caller-owned graph registry |

## The running path

Pattern -> DataResolver -> Node/Link SourceAccess -> SourceContext -> provider
-> Polars plans -> Data -> Node/Link records. Existing Pattern/Match/Path
execution now uses this route; these modules are not an alternate graph engine.

A native provider uses the existing NodeSource/LinkSource plans. No second
store or copy of memory_graph_store is introduced. Native reads apply ID/type
and eligible predicate filters before collect. Labels are checked on the
materialized records, then the result is sliced into pages. streaming is
therefore false; this does not claim incremental Polars execution.

Every access layer rechecks IDs, labels/types, predicates and requested
namespaces as applicable. Distinct IDs/anchors are split into batches at the
smaller of the provider limit and 100 (FQ's default query batch limit).
Only SourceError::Unsupported triggers a full scan fallback, including an
Unsupported raised after a partial page. Partial output is discarded before
fallback. Other errors propagate. Empty pages do not mean end-of-stream.

start can select native lookup when an equality pins a string entity ID.
Source/Target are the stored endpoint sides (FQ left/right), independently of
traversal direction. Namespace checks honor _leftGraph/_rightGraph overrides.

The typed Statement Runner can now select Node and Link providers independently
through `with_node_provider` and `with_link_provider`. It uses SourceAccess
scans and a shared SourceContext, then lowers the resulting tables through
the existing Polars join plan. Its execution is separate from the Pattern
cursor and DataResolver cache path. See `compute/FLOWQUERY-COMPUTE-PARITY.md`.

## Query lifetime

SourceContext opens read snapshots lazily and shares them across calls to the
same provider, including its Node and Link interfaces. Explicit close cancels
outstanding reads and attempts every close even when one fails; repeated close
and Drop do not close twice. Drop is best-effort; explicit close returns errors.
Page iterators check cancellation before and after reading a page. This is
cooperative cancellation, not interruption of a running Polars collect.

DataResolver honors cacheable: noncacheable providers are read on each data
request. Cache hits still check cancellation/close. Pattern initialization
shares the resolver across its elements, then closes its owned query context.
initialize_with_resolver/fetch_data_with allow a caller to own that lifetime.
Traversal currently uses the materialized Data cursors, not deferred expansion
on every graph hop.

## Conservative predicates

Predicate filtering follows FQ's actual matchesPredicate implementation,
including retaining booleans, lists/maps and null property values for source
Eq/IN checks. Missing columns fail Eq/IN; incomparable/missing/null values
survive range checks. Node/Link constraints and eventual WHERE evaluation have
the separate responsibility for final matching. This is a superset contract.

Only declared operators/properties are pushed. String range pushdown requires
an ordering declaration and a bound with no UTF-16 unit at or above D800.
Unsafe string bounds are retained conservatively instead of claiming equivalence
between TS UTF-16 and Polars code-point ordering.

## Graph objects and Frames

DefaultGraph handles both `default` and named bindings. It attaches the graph
namespace through the existing Polars plans, exposes Node/Link providers and
requires the bound graph's Link kind schema. Native graph bindings are read-only
and do not advertise transactions. The Database slice registers/replaces/removes
graph bindings; it does not mutate graph records or replace other Organon catalogs.
Registry handles and provider snapshots are runtime objects. Path persists the
resolved source plans/data and Pattern/Match definitions through its existing
Object Frames. A named graph can initialize Patterns through a resolver, close
the backend read, then execute and round-trip through Path's Frames.

FQ metadata labels/types (_labels/_label/_type) take precedence over the flat
compatibility columns labels/label/kind. The current representation still uses
string identities and flat property columns. Exact _properties separation,
reserved-name collisions and per-row absent-versus-null properties are pending.

## Remaining source work

Async providers, cursor-token pages, query row-cache/coalescing, configurable
query batching, prefetch buffers and selectivity/reversal planning; automatic
catalog pinning in query contexts; deferred catalog candidate access for Statement queries; full statement-backed request execution;
FunctionFactory/USE GRAPH frontend integration; write backends/transactions;
full JSON argument values, non-string IDs and dynamic AST source terms.

Capability flags for writes/transactions are validated but there is no write
execution API here. A native snapshot pins the immutable plan binding, not a
transactional snapshot of external files read by those plans.

The query-scoped WriteSet collector and direct in-memory Frame application
are now ported; see `FLOWQUERY-WRITE-PARITY.md`. Provider dispatch and Runner
write execution remain separate work, so these provider capability limits
still apply.

## First persistent Node CRUD slice

`node_store.rs` persists one Polars Node table to Parquet and supports inserting,
replacing and deleting whole rows by string ID. Reopened tables can be queried
through `NodeSource` and the existing MATCH/RETURN execution; see
`dataset_bf_node_gql_crud`. This is not yet the FlowQuery write backend: writes are
typed Rust calls, not GQL clauses, and query-scoped write sets,
transactions, concurrent writers and write routing remain unimplemented. The
read-only provider capability flags remain accurate for that provider.

`link_store.rs` adds the same whole-row CRUD for Links, validating unique IDs
and both endpoints against the Node snapshot provided on every write and open.
`dataset_bf_link_gql_crud` demonstrates persisted traversal. The two stores do
not form a transaction: a Node deletion does not check persisted Links, and
separate or stale handles can invalidate the graph. FlowQuery write clauses
and coordinated graph mutation are still pending.

Upstream FlowQuery is not read-only: `graph/write_set.ts` and
`parsing/operations/write.ts` define graph writes, routing and transactions;
`graph/memory_graph_store.ts` provides a memory backend. The WriteSet collector
is ported separately; the write executor and backend are not ported to the
Rust Runner.

PhysicalNode/PhysicalLink registration and an eager VirtualStatement/scan adapter
are now available; see `FLOWQUERY-VIRTUAL-PARITY.md` for that execution slice.

Upstream MIT notice: `../node/FLOWQUERY-LICENSE`.
