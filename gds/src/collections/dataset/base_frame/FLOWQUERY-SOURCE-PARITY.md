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
smaller of the provider limit and the query limit (100 by default).
Only SourceError::Unsupported triggers a full scan fallback, including an
Unsupported raised after a partial page. Partial output is discarded before
fallback. Other errors propagate. Empty pages do not mean end-of-stream.

start can select native lookup when an equality pins a string entity ID.
Source/Target are the stored endpoint sides (FQ left/right), independently of
traversal direction. Namespace checks honor _leftGraph/_rightGraph overrides.

The typed Statement Runner can now select Node and Link providers independently
through `with_node_provider` and `with_link_provider`. It uses SourceAccess
scans, Node lookup or Link expansion in a shared SourceContext, then lowers
the resulting tables through
the existing Polars join plan. Its execution is separate from the Pattern
cursor and DataResolver cache path. See `compute/FLOWQUERY-COMPUTE-PARITY.md`.

## Query lifetime

SourceContext opens read snapshots lazily and shares them across calls to the
same provider, including its Node and Link interfaces. Explicit close cancels
outstanding reads and attempts every close even when one fails; repeated close
and Drop do not close twice. Drop is best-effort; explicit close returns errors.
If cancellation arrives while a provider opens a snapshot, the context retains
the snapshot for cleanup and skips the requested operation. Page iterators
check cancellation before and after each provider poll, including the poll
that reports end of stream. This prevents a partial table from entering the
resolver cache. Cancellation remains cooperative during a Polars collect.

DataResolver honors cacheable: noncacheable providers are read on each data
request. Cache hits still check cancellation/close. Pattern initialization
shares the resolver across its elements, then closes its owned query context.
initialize_with_resolver/fetch_data_with allow a caller to own that lifetime.
Eager initialization materializes candidate tables before traversal. The
live cursor below keeps the resolver open while it visits anchors.

## Fixed-hop provider reads

`Path::matches_with_resolver` uses the capabilities advertised by an explicit
provider pair, including the native Polars pair from `DataResolver::new`.
For a fixed hop with expansion on the stored anchor side and Node lookup:

1. A literal string identity or `id` property, including a bound argument,
   selects a starting Node by lookup when the first hop qualifies.
   Starts with provider-supported property equalities use a restricted
   scan. Other starts use the original scan and local constraints.
2. Expand a window of accepted starts from stored source for outgoing traversal
   or stored target for incoming traversal. Send supported static Link
   equalities and recheck them along with each anchor namespace.
3. Prefetch opposite endpoint IDs with the destination Node's supported
   static equalities and label requirements. SourceAccess deduplicates IDs
   and respects its batch limit. An empty expansion costs no target lookup.
4. Replay the original Link records in order. Each Link selects the target by
   ID and endpoint namespace. Parallel Links retain separate witnesses even
   when they share one target. Local constraints and uniqueness still apply.

This follows the lookup, expand and prefetch roles in FlowQuery's
`graph/pattern.ts`. The initial Node scan and each batch of expanded Links
and targets are materialized. Provider pages do not stream through traversal.
A provider returning Unsupported falls back through SourceAccess, including
after an incomplete page. Other errors terminate the cursor.

The existing read paths still handle catalogs, virtual definitions, dependent
Link or target expressions and hops feeding an eager range that needs
the full intermediate Node table. A cursor with
a selective starting ID can avoid provider scan requests. Native Polars may
still scan the underlying data to execute its filtered plan.

## Endpoint planning

For a single anonymous fixed-hop pattern, the live resolver follows the
endpoint scores in FlowQuery's `graph/pattern.ts`.

| Score | Endpoint |
| ---: | --- |
| 2 | String ID pinned by a literal or a bound argument |
| 1 | At least one static property equality accepted by the Node provider |
| 0 | Scan with local checks |

On a tie the provider sees labels, caller arguments and supported property
terms for each estimate. A strictly smaller last estimate wins. Equal or
incomplete estimates retain the first endpoint. Bound Node references
(score 3 in FlowQuery) still use authored order here.

Inspect `cursor.traversal_plan(0)` before iteration for the authored endpoint
pins, accepted term counts (`pushed_terms`), paired estimates when available,
and selected start. A reversed walk
flips each expansion in the execution copy. Published Link bindings recover
authored start and end Nodes while the stored source and target stay intact.
The two-hop regression checks both incoming and outgoing chains with parallel
Links. Starting at the pinned end uses zero provider scans and two expansions.

Use `DataResolver::new(&sources).with_reordering(false)` to retain authored
enumeration order. Disabled or ineligible patterns have no endpoint plan.
Named Paths, repeated identifiers, correlated and comma-separated patterns,
row-dependent expressions, variable hops and providers lacking reverse
expansion or Node lookup keep authored order.

## WHERE on live MATCH rows

`Path::matches_where` takes a scalar graph expression for one execution.
Use `gql_col` for properties and `gql_arg` for caller arguments.

```rust
let condition = gql_col("t", "pos").eq(lit("NOUN"))
    .and(gql_col("r", "weight").gt(lit(1_i64)));
for row in path.matches_where(&mut resolver, None, &condition)? {
    let bindings = row?;
    // Both the Token and the Link satisfy the condition.
}
```

The Kernel validates scope and lowers the expression before opening a source.
It extracts necessary Node comparisons from top-level ANDs for ordinary MATCH.
Literal and argument equality and ordered comparisons in either orientation
can supply hints. Both `gql_in` and `gql_in_strict` accept a scalar list
literal or a static `gql_split` for this purpose. NOT IN stays local.
The provider must declare support for each term. A string ID equality can
select lookup. Eligible terms participate in endpoint planning, scans and
destination prefetch. OR, computed comparisons, Link properties, incoming
bindings and lists with null or non-scalar members stay local.

Polars evaluates the full condition on each complete candidate, including
terms the provider accepted. Only true admits a row. Missing properties and
null bindings supply null. This initial cursor implementation evaluates one
row at a time and accepts properties of Nodes and single Links. The expression
belongs to the execution copy and does not change persisted Pattern properties
or supply new virtual definition arguments.

For OPTIONAL MATCH the condition belongs to the clause. A candidate counts
as a match only after the condition passes. If every candidate fails, the
cursor emits the original input once with nulls for new names. All optional
WHERE terms stay local, including equality. FlowQuery's
`parsing/operations/match.ts` extracts equality separately and skips optional
range and IN pushdown. Its downstream Where runs after the matched flag is
set. The Rust cursor deliberately counts qualifying rows instead. The typed
Statement Runner retains its separate Polars join and filter path.

## WHERE on shared Statement scans

The Statement Runner materializes one table per overridden source. Its
`ScanPlan` visits the whole query to find Node and Link consumers. An
immediate `Where` or `ArgumentEquals` over a single MATCH can restrict a
provider request. Scalar LET values and caller arguments are resolved anew
for each run. SourceAccess negotiates supported terms and rechecks responses.
The complete WHERE remains in the Polars plan after the joins.

For example, consider `MATCH (s)-[r]->(t)`. A restriction on `t` alone
leaves the shared Node scan unrestricted because `s` can require other
rows. If the query requires `s.id = "a" AND t.id = "b"`, both roles can
use one scan with `id IN ["a", "b"]`. The join and WHERE enforce which
endpoint receives which ID. In the two-parallel-Link regression, the
native provider returns two Nodes and two Links. Both matching Link
identities survive in the captured provenance.

A literal Node identity, inline ID property, direct equality or static
`IN` list of string IDs can anchor Link expansion. Each hop must constrain
the same stored side. The Runner unions the IDs across hops and prefers
the smallest eligible set, breaking ties in favor of the first hop’s
starting side. SourceAccess rechecks the
endpoint and eligible Link predicates. Polars retains the authored joins,
Link uniqueness checks and final WHERE.

For example, with `t.id = "b"`, the pattern `(s)-->(t)<--(u)` needs only
Links whose stored target is `b`. One expansion supplies both hops.
In `(s)-->(t)-->(u)` the second hop needs Links whose stored source is
`b`, so the same restriction would lose matches. The Runner scans in
that case. Adding `s.id = "a"` lets both hops use stored source IDs
`["a", "b"]`. Optional Links keep the shared Link read broad.

The Runner follows FlowQuery’s distinct-anchor prefetch in
`graph/source_access.ts` with an ordering constraint for the shared
Polars table. When the chosen side starts every hop, each LeftRight join
visits the starting Nodes in order. All Links for one ID stay in one
batch, including parallel witnesses. SourceAccess splits distinct IDs at
the smaller of the query and provider batch limits.

For a far endpoint, one Node can reach several IDs. If a token links to
readings in order `c, b, c`, grouping the Links by reading would change
`LIMIT 2`. Multiple IDs therefore require a single request and a provider
that declares `expansion_preserves_scan_order()`. The native Polars provider
filters its scan in place. Other providers default to a scan for this case
unless another eligible side can supply the table.

- A shared table accepts terms common to every role. Different equalities
  on one property can supply the union of their values. A single string ID
  equality can select Node lookup when the provider advertises it.
- Anonymous Links and later occurrences of a repeated Node alias have no
  independent WHERE terms. An optional Link keeps the shared Link scan broad.
- Multiple MATCH operations, including nested graph reads, retain full scans.
  The planner skips computed pattern properties and does not cross LIMIT,
  WITH, grouping or other intervening operations. Conditions under OR stay
  in Polars.
- Local plans without a provider override keep their existing lazy lowering.
  This optimization preserves the Runner's single snapshot and replay path.

## Link expansion from filtered Node records

FlowQuery’s `graph/pattern.ts` filters a Node page before passing its IDs
to relationship prefetch. The Statement Runner can use the same idea when
both providers are present. It applies each role’s label, literal properties
and eligible WHERE terms to a view of the Node records already read for
this run. Only the ID column is collected. The original shared Node table
stays available to every alias.

For example, consider a token and its possible readings.

```cypher
MATCH (t:Token)-[r]->(m)
WHERE t.pos = 'NOUN'
RETURN r.id
```

The Runner can expand from candidate noun IDs while keeping the reading
Nodes in the shared table. A null part of speech may survive conservative
candidate filtering. Polars applies the full WHERE before the result and
its witnesses are published. Arguments are resolved again on each run.

Each hop must supply a constraint on the chosen stored side. Inferred
sets are bounded to one effective batch. When a role or the union exceeds
that limit, the Runner tries the other side or scans. Explicit starting ID
lists retain multi-batch expansion. A local lazy Node plan stays deferred
when only the Link provider is overridden.

## Empty matches and Link schemas

Within a single mandatory MATCH, an empty materialized Node table or an
empty required role discovered during anchor resolution rules out every
complete path. This also applies when a different hop already supplied
candidate IDs. An unavailable filter or a batch overflow leaves the result
unknown. Optional Links and nested MATCH operations keep their existing
shared reads.

The Oculus `LinkSourceProvider::link_schema` hook lets providers declare
an exact schema that holds across requests and snapshots. The native
Polars provider obtains it from the bound lazy Link plan. When the MATCH
is known to be empty, the Runner builds a typed empty Link table from
that schema without a Link scan, expansion or page. Providers without
stable metadata retain the ordinary read path.

The Runner still lowers and executes the query. An override can expose
`r.weight` as an empty integer column even when the authored local table
lacks it. A missing property still fails validation. Global `COUNT`
returns one row with zero and no Link witnesses. These checks distinguish
an empty MATCH from an empty final result.

## Static Node property pushdown

The live starting scan sends the supported subset of literal and argument
equalities. Nulls, lossy integers, non-finite numbers and computed expressions
stay local. SourceAccess rechecks the pushed terms even if the provider
returns every record. The Node then checks the full pattern, including
properties the provider declined. Filtered scans bypass the whole-table
cache. Pinned starting Nodes retain complete per-ID cache entries and apply
additional properties locally.

For `(x)-[r:KNOWS]->(y {name: $name})` with `name = "Ben"`, the native
regression starts at Ben and receives four provider rows across the reads.
One Node scan result, two parallel Links and one distinct predecessor
produce two matches. These counts measure returned records, not physical
storage reads.

## Static Link property pushdown

Each provider-backed fixed hop uses the same equality extraction as the
starting Node. The resolver sends supported Link terms on the stored anchor
side, including when the cursor reverses its walk. SourceAccess rechecks the
returned Links before the resolver caches them and prefetches endpoint IDs.
The Link component checks the full property map during replay. A provider
that accepts only `id` can therefore supply one cached candidate set for
several different local `target` constraints.

On two parallel KNOWS Links with weights 1 and 2, the regression uses one
resolver to request numeric 1 twice, string "1" twice, all Links, numeric 2
and all Links again. Both stored directions give four provider expansions
for seven traversals. The empty string-typed result and the complete pair
each survive as separate cache entries.

## Variable-length provider reads

A live range uses one expansion cursor per active hop when the provider
supports expansion on that side and Node lookup. It keeps the suspended
Link index and intermediate Node table at each level. Backtracking restores
the parent table before trying the next sibling. Ranges interrupt batching
between fixed hops. A zero-hop alternative checks the starting identity
against the destination constraints before opening the first expansion.

The minimum controls Link property checks. For `*2..2 {weight: 3}` the
first Link may have any weight. At hop two the resolver pushes supported
equalities and the Link checks the complete property map. This follows
FlowQuery's `graph/relationship.ts` and its source regression for minimum
hops. Eager and provider cursors use the same rule. Both retain every Link
in the returned evidence, including those below the minimum. Graph, type,
endpoint namespace and Link uniqueness still constrain the whole traversal.

The maximum controls destination prefetch. While a walk can continue,
the resolver fetches complete intermediate Nodes and applies destination
constraints locally at eligible endpoints. A Lemma can therefore lead from
a Token to a Meaning even when the query requires a Meaning as its endpoint.
At a finite final hop, ordinary destination filtering is safe again.
An open-ended range stops descending at a repeated Node identity in the
same namespace. The cycle endpoint can still be a match.

## Destination Node prefetch

For each fixed hop, Path passes the Link and the Node reached in execution
order to the resolver. This follows `graph/relationship.ts` on forward walks
and `graph/pattern.ts` on reversed walks. A pinned destination ID removes
unrelated IDs from the lookup batch. If none remain, the provider receives
no lookup. The resolver keeps the original Link sequence for replay.

The request carries supported static property equalities and either a single
label or a requirement that all listed labels match. Alternative labels stay
local. SourceAccess rechecks the response. During Link replay the Node still
checks its complete constraints and the stored endpoint namespace.

In the two-hop regression, the cursor walks back from Cy through Ben to Ada.
A `speaker` argument filters the authored first Node at the second lookup
after expansion. Asking for Ben there returns zero matches and five provider
rows overall. Asking for Ada returns both parallel matches and six provider
rows overall. Only one copy of Ada crosses the provider boundary.

## Anchor batching

```rust
let mut resolver = DataResolver::new(&sources).with_max_batch_size(4)?;
for result in path.matches_with_resolver(&mut resolver, None)? {
    let row = result?;
    // Consume each complete MATCH row.
}
```

The first eligible hop at the start of a pattern buffers up to the query
limit of accepted Node occurrences. The limit must be positive. The default
is 100, following FlowQuery's `graph/source_context.ts`. Both expansion
and endpoint lookup split distinct IDs again at smaller provider limits.

The cursor replays each start in input order against the shared Link and
Node indexes. Two occurrences with the same ID retain their own source rows.
For a window spanning graphs, each Link's stored anchor ID and namespace
must match a buffered start before its destination is prefetched. Dropping
the cursor early stops subsequent windows.

The `anchor_windows_preserve_occurrences_order_and_graph_local_ids` regression
checks six sentence occurrences across two corpora. All three limits yield
the same seven ordered matches, including two parallel Links and a repeated
sentence. These are provider request counts with caching disabled to isolate batching.

| Query limit | Expansions | Target lookups |
| --- | ---: | ---: |
| 1 | 6 | 5 |
| 4 | 2 | 2 |
| 100 | 1 | 1 |

## Batching deeper hops

Between consecutive provider-backed fixed hops, the Path cursor buffers up
to the query limit of accepted (Link, destination Node) pairs from one parent
anchor. The next hop expands their destinations together. This extends the
prefetch strategy in FlowQuery's `graph/relationship.ts`. Each active depth
has its own window. A limit of one uses the original single-anchor traversal.
Dependent and variable-length reads interrupt batching.

The cursor checks ancestor claims during lookahead and claims a sibling Link
only when entering its branch. It retains that claim across yields and
releases it on backtracking. The window can split occurrences of the same
Node ID on a single Link. Replay restores each occurrence in depth-first
order even when several siblings share a provider lookup.

The three-hop `deeper_windows_batch_siblings_without_sharing_link_claims`
regression walks from a sentence to a token, back through another MENTIONS
Link and out again. With caching disabled, all limits give the same six
ordered matches. Dropping the cursor after the first result at limit two
uses three expansions.

| Query limit | Provider expansions |
| --- | ---: |
| 1 | 14 |
| 2 | 11 |
| 100 | 8 |

## Bounded resolver cache

```rust
let mut resolver = DataResolver::new(&sources).with_cache_capacity(10_000);
// Reuse the resolver across traversals belonging to this query.
let stats = resolver.cache_stats();
```

The resolver shares a least-recently-used row budget across whole tables,
Node lookups and Link expansions. The default matches FlowQuery's
`graph/source_context.ts` RowCache. Each empty result costs one unit.
Results larger than capacity are returned without displacing existing entries.
Zero disables resolver reuse. Static virtual definition snapshots have their
own policy. `clear_cache()` releases resolver entries and retains cumulative
hit, miss and eviction counts. Closing a resolver also clears its entries.

For fixed and variable hops, each lookup ID and each expansion anchor has
its own entry. A partially cached batch sends only the missing IDs through
SourceAccess. Keys include the operation, namespace, typed caller arguments
and pushed predicate. Node keys also include the requested labels. Link keys
include the stored endpoint side and relationship kind. A filtered miss only
serves another lookup under the same restrictions. The resolver pins its
provider pair for the query. Cache entries never move
between resolvers. The cursor still visits every Link occurrence in order.

Only completed reads from cacheable providers enter the cache. Provenance
mode bypasses reuse, including for provider reads. Whole-table reads still
bypass caching when supplied an argument map. Lower-level SourceAccess calls
outside DataResolver and the Statement Runner retain their own read behavior.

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

Async providers, cursor-token pages, coalescing in-flight requests,
batching across independent range branches, scoped pushdown across nested MATCH operations, automatic
catalog pinning in query contexts; deferred catalog candidate access for Statement queries; full statement-backed request execution;
FunctionFactory/USE GRAPH frontend integration; write backends/transactions;
full JSON argument values, non-string IDs and dynamic AST source terms.

Capability flags for writes/transactions are validated but there is no write
execution API here. A native snapshot pins the immutable plan binding, not a
transactional snapshot of external files read by those plans.

The query-scoped WriteSet collector and direct in-memory Frame application
are now ported; see `FLOWQUERY-WRITE-PARITY.md`. The Runner can schedule writes against an explicit in-memory graph.
Provider dispatch remains separate and the capability limits still apply.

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
and [Runner scheduling](FLOWQUERY-WRITE-PARITY.md#runner-scheduling)
cover local Frame transactions. External backend execution remains open.

PhysicalNode/PhysicalLink registration and an eager VirtualStatement/scan adapter
are now available; see `FLOWQUERY-VIRTUAL-PARITY.md` for that execution slice.

Upstream MIT notice: `../node/FLOWQUERY-LICENSE`.
