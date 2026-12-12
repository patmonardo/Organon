# Physical and virtual definitions

Layer: Kernel. Target: conceptual validity and empirical adequacy. The source
map, cache/reference cases and explicit execution boundaries preserve reflexive
consistency and dialectical mediation.

| FlowQuery | Rust |
| --- | --- |
| `graph/physical_node.ts` | `node/physical.rs`: PhysicalNode composes Node, VirtualStatement and an optional provider |
| `graph/physical_relationship.ts` | `link/physical.rs`: PhysicalLink composes Link with the same machinery |
| `graph/virtual_statement.ts` | `virtual_statement.rs`: definition ownership, static caching, refresh and request execution |
| `graph/statement_source.ts` | `statement_source.rs`: statement-backed scan provider and materialize-scan helpers |
| Initial `Runner(null, ast, args)` execution slice | `compute/runner.rs`: statement arguments, cancellation, plan and results; `statement.rs` owns AST/sources |
| Definition registration in `graph/database.ts` | Database Node/Link maps, endpoint keys, replacement protection, remove and refresh |

## Executable AST slice

The existing gql_ir::AstNode now has Return (several aliased properties) and
ArgumentEquals (property = $args.name). The earlier Project remains compatible.
Statement owns this AST and explicit GraphSources. Statement.run delegates to
compute::Runner, which uses the existing Polars join lowerer through
Link -> Path -> Node -> result DataFrame. There is
no callback standing in for statement execution and no external parser required.

This is not FQ's complete AST or Operation Runner. Return supports property
projections and a native Polars row-expression slice, including computed
RETURN and Boolean WHERE; see `FLOWQUERY-EXPRESSION-PARITY.md`. Aggregations,
grouping and standalone scalar statements remain separate work.
The existing lowerer still has its original fixed-hop, flat label/kind,
single-graph conventions and narrow OptionalLink subset. Virtual statements
use that lowerer; the broader Path Match cursor remains a distinct supported
execution surface. General expression/tree/reference integration is pending.
Arguments are the existing SourceArguments primitive map. Missing referenced
arguments fail explicitly; unused arguments are allowed. This is narrower than
FQ's complete virtual-parameter scope, which can supply null for missing values;
nullable/default parameter expressions are not implemented here.

## Physical wrappers and cache lifetimes

PhysicalNode/PhysicalLink use their provider only when no statement is attached,
matching FQ precedence. Provider scans preserve caller-owned SourceContext; a
helper-created context closes on success or failure and reports close errors.
Statements check the supplied cancellation token before and after execution.

VirtualStatement.data caches only static, unparameterized reads. Arguments,
including an empty map, bypass that cache without replacing it. Cache freshness
uses a monotonic Instant and refreshEveryMs; zero expires immediately. Setting
statement and explicit invalidation clear the cache. Failed results are not
cached. Definition clones start with fresh caches/execution counters.

VirtualStatement.request executes afresh, as FQ does, and does not disturb the
static data cache. StatementSourceProvider currently advertises scan only,
cacheable=false and streaming=false. Lookup/expand therefore use SourceAccess's
safe scan fallback. The statement materializes before pages are sliced; no
RowChannel/quiesce or incremental production is claimed. Statement requests
forward args but do not yet inject a general $request AST value.

The standalone VirtualStatement.data API still refuses provenance. A collected
Runner with `with_provenance()` follows StatementSourceProvider scans through
the inner query by Node or Link ID. See `compute/FLOWQUERY-COMPUTE-PARITY.md`.
Eager Path traversal uses [virtual row provenance](FLOWQUERY-DATA-PARITY.md#virtual-row-provenance)
through `DataResolver::with_provenance()`. It uses the same nested execution
and recursion guard, retaining evidence by output position even for repeated IDs.
The legacy provider-only data branch has no inner statement provenance to attach.

## Registration and the running path

Database registers physical Node definitions by label and Link definitions by
type plus optional source/target labels. Existing/new static definitions reject
replacement until removed, following FQ. Refresh invalidates the selected static
cache. Registry clones share definition handles, so the definition's explicit
static cache can survive across query-local resolvers.

DataResolver.from_definitions accepts an explicitly selected Node/Link pair,
including handles retrieved from Database. It uses the existing per-query
DataCache, calls physical data and attaches FQ _label/_type metadata. Parameterized
get_node_data_with_args/get_link_data_with_args bypass the query cache too.
Provider-based construction remains available and honors provider cacheability.

For Pattern traversal, `DataResolver::from_database` selects candidates
by graph qualifier, label, type and endpoint. Registered definitions shadow
unqualified default-graph reads. See [catalog resolution](FLOWQUERY-DATA-PARITY.md#catalog-resolution-for-path).
The resolver passes [computed pattern properties](FLOWQUERY-DATA-PARITY.md#pattern-properties-as-virtual-arguments)
to matching definitions. [Path caller arguments](FLOWQUERY-DATA-PARITY.md#caller-arguments-in-path)
supply the execution scope for both property evaluation and local checks.
Direct Statement execution still uses explicit sources.

## Nested provider scans

When SourceContext calls StatementSourceProvider, the nested Runner borrows
the same read snapshots, statistics, cancellation token and LET registry.
Node and Link queries can LOAD a binding from the current program or caller.
The same provider instance can serve multiple runs with different registries. The provider
releases the definition lock before executing the query. Recursive scans of
the same virtual definition fail explicitly. Direct VirtualStatement data
calls still use their existing static cache and signal-based API.

## Persistence and remaining work

The runtime Database/Physical/Virtual definition objects and their static caches
are not serialized by this slice. Existing Path Frames retain the materialized
records, sources and Pattern/Match definitions; they do not retain the backing
virtual AST for refresh after reload. Full definition Object Frames remain work.

The external parser, full AST ownership/expression execution, multi-operation
statements, streaming provider scans, general $request dispatch and
automatic Statement catalog selection remain pending. Physical here means a registered
backing definition; its actual execution/storage backing is Polars.

The native LET-value registry and value-refresh slice are now implemented;
see `FLOWQUERY-BINDINGS-PARITY.md`. Record-valued binding references now work
with an explicit Runner/Statement registry through nested provider scans.
Standalone data calls outside the Runner retain their existing cache and
signal-only interface.

Upstream MIT notice: `../node/FLOWQUERY-LICENSE`.
