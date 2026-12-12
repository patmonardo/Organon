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
RETURN, Boolean WHERE and grouped aggregations. See
`FLOWQUERY-EXPRESSION-PARITY.md` for expression coverage. The Statement
lowerer uses fixed hops, a single graph and a narrow OptionalLink subset. Virtual statements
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
Statement execution defaults to explicit sources. The caller can opt into
catalog resolution for Nodes and Links independently.

## One virtual Node table per Statement

`Statement::with_virtual_node(&database)` selects one registered definition
per distinct label, following the named-label case in FlowQuery
`graph/data_resolver.ts`. Every start and endpoint must name a label,
including those under EXISTS and other subqueries. An unlabeled pattern
could range over additional sources, so binding rejects it. Missing,
graph-qualified or provider-only definitions and an existing Node override
also produce binding errors.

The Statement retains each selected definition handle if the catalog entry
is later replaced. Each run executes each selected definition once with
current arguments and bindings. Repeated references share a scan. Each
statement provider supplies `_label` and the Runner keeps the inner row
provenance for each computed ID.

For multiple labels the Runner uses Path’s catalog column alignment. A
property present on only one definition retains its Polars type and has
nulls elsewhere, even when the defining result is empty. Incompatible
types for the same property fail explicitly. A projected `_labels` column
would take precedence over the registered `_label`, so the multi-definition
read rejects that reserved column.

The Statement joins and provenance index share a single ID namespace.
Duplicate IDs across the combined records fail before shared predicates
are applied, with or without capture. Graph-qualified Path traversal
remains available for separate ID namespaces.

### Token adjacency

In `virtual_tests.rs`, two occurrence records supply the entire graph.

| id | token | text | next |
| --- | --- | --- | --- |
| row1 | t1 | birds | t2 |
| row2 | t2 | sing | |

The Token definition projects `token AS id` and `text`. The NEXT definition
selects occurrences with a nonempty `next`, then projects `id`,
`token AS source` and `next AS target`. The Rust query corresponds to

```cypher
MATCH (a:Token)-[r:NEXT]->(b:Token)
RETURN a.text AS first, b.text AS second, b._label AS label
```

Both catalog bindings compose on the same Statement.

```rust
let statement = Statement::new(query, corpus)
    .with_virtual_node(&database)?
    .with_virtual_link(&database)?;
let mut runner = Runner::new(statement, None).with_provenance();
runner.run()?;
```

One Node scan and one Link scan yield `birds | sing | Token`. The first
Token traces to row1 and the second to row2. The NEXT Link traces to row1,
where the successor was recorded. The shared table preserves the distinct
evidence for each occurrence.

## A virtual Link from Token to Lemma

`Statement::with_virtual_link(&database)` selects a registered definition
for each typed hop of a MATCH chain. This follows the stored endpoint comparison in
FlowQuery `graph/data_resolver.ts` (`isRelationshipCompatible`). An omitted
pattern label accepts any declared endpoint. A named label requires that
exact declaration. Incoming traversal swaps the two pattern endpoints for
selection. Storage direction stays fixed.

Consider two occurrences of “run” with separate analysis IDs and one
shared Lemma. The Node table already contains the information needed to
compute the Links.

| id | label | analysis | lemma | frequency |
| --- | --- | --- | --- | --- |
| t1 | Token | a1 | run | 0 |
| t2 | Token | a2 | run | 0 |
| run | Lemma | | | 27 |

The Token definition projects `id` and `analysis`. A separate Lemma
definition projects `id` and `frequency`. In the combined table,
`m.frequency` is 27 and `t.frequency` is a typed null because the
Token definition omits the source column.

The registered definition for `(Token)-[:HAS_LEMMA]->(Lemma)` projects
each Token’s analysis ID and endpoints. These queries illustrate the Rust
ASTs in `virtual_tests.rs`.

```cypher
MATCH (t:Token)
RETURN t.analysis AS id, t.id AS source, t.lemma AS target
```

```cypher
MATCH (m:Lemma)<-[r:HAS_LEMMA]-(t:Token)
RETURN r.id AS id, r.source AS source, r.target AS target, r._type AS _type,
       t.analysis AS analysis, m.frequency AS frequency, t.frequency AS missing
```

The caller binds both Node definitions and the Link definition before execution.

```rust
let statement = Statement::new(query, sources.clone())
    .with_virtual_node(&database)?
    .with_virtual_link(&database)?;
let mut runner = Runner::new(statement, None).with_provenance();
runner.run()?;
```

The Statement retains the selected definition handle. Each execution
uses its statement provider, sharing the caller’s context, arguments and
provenance capture. Each endpoint traces to its producing Node row. The Link provider adds
`_type` from the registered Link. Typed MATCH and OptionalLink filters
prefer this metadata and fall back to `kind` on untagged rows. An explicit
projection of `r.kind` still reads the original property.

The traced result has two witnesses, one for each Token. To use the
computed Links in graph algorithms, the caller explicitly supplies the
Node table and materializes a store with a snapshot identity.

```rust
let links = LinkSource::from_lazy(runner.into_results()?.lazy())?;
let computed = GraphSources::new(sources.nodes.clone(), links);
let projection = computed.collect_graph_store(identity)?;
```

This validates IDs and endpoints and builds an in-memory store with two
directed HAS_LEMMA relationships. The Runner owns query provenance. The
store is a separate projection and does not refresh the definition.

## Virtual Link chains

A single Statement can now walk from two inflected forms through their
shared lemma to a concept. The Rust regression in `virtual_tests.rs` runs
this pattern in both directions.

```cypher
MATCH (t:Token)-[a:HAS_LEMMA]->(m:Lemma)-[e:EXPRESSES]->(c:Concept)
RETURN a.form AS form, e.sense AS sense, c.id AS concept
```

| form | sense | concept |
| --- | --- | --- |
| runs | 1 | motion |
| ran | 1 | motion |

The Runner reads three Node definitions and two Link definitions once
each. The two HAS_LEMMA witnesses trace to different Token records. Both
EXPRESSES witnesses trace to the same Lemma record, `run`. The shared Link
table aligns properties by name, preserving the integer sense and the text
form. A property absent from a definition has a typed null in its rows.
Incompatible property types and duplicate Link IDs fail before shared
WHERE hints are applied. Node and Link IDs have separate namespaces.

Binding checks every hop against its stored endpoint labels. Repeated
uses of the same definition share one scan. For example,
`(t:Token)-[:HAS_LEMMA]->(m:Lemma)<-[:HAS_LEMMA]-(u:Token)` scans
HAS_LEMMA once. Polars still requires two distinct Link IDs within the
path, so each Token reaches the other occurrence.

### One Link type with different endpoints

```cypher
MATCH (t:Token)-[a:EXPRESSES]->(m:Lemma)-[b:EXPRESSES]->(c:Concept)
RETURN a.id AS analysis, b.id AS sense, b._type AS kind
```

Both Links have type EXPRESSES. The catalog selects the Token-to-Lemma
definition for the first hop and the Lemma-to-Concept definition for the
second. Incoming traversal reverses the endpoint comparison and preserves
the stored source and target. Each hop must identify one definition.

The Runner aligns columns across definition results and remembers each
definition’s contiguous range of rows. Polars lowers each hop against
its own slice before applying type and join conditions. No routing column
is added to the user’s data. The regression in `virtual_tests.rs` gives
both definitions rows for both endpoint pairs. The chain yields one path
from “runs” through “run” to “motion” in either direction. Selecting rows
by type alone would produce four combinations.

The binder still refuses ambiguous candidates, graph-qualified endpoints, an
existing Link override, untyped hops, optional Links and branching
subqueries. Path retains its broader catalog resolution. The opt-in method
does not change default graph selection.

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
unlabeled Node unions and multiple compatible Link definitions for a single hop remain pending. Physical here means a registered
backing definition; its actual execution/storage backing is Polars.

The native LET-value registry and value-refresh slice are now implemented;
see `FLOWQUERY-BINDINGS-PARITY.md`. Record-valued binding references now work
with an explicit Runner/Statement registry through nested provider scans.
Standalone data calls outside the Runner retain their existing cache and
signal-only interface.

Upstream MIT notice: `../node/FLOWQUERY-LICENSE`.
