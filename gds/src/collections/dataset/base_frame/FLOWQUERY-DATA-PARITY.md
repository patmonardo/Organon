# FlowQuery Data stack

Layer: Kernel. Target: conceptual validity and empirical adequacy. This source
map and executable cursor/cache cases make adaptations inspectable, preserving
reflexive consistency and dialectical mediation.

| FlowQuery source | Organon implementation |
| --- | --- |
| `graph/data.ts` | `data.rs`: IndexEntry, Layer and Data |
| `graph/node_data.ts` | `node/data.rs`: NodeData composes Data and NodeObject |
| `graph/relationship_data.ts` | `link/data.rs`: LinkData composes Data and LinkObject |
| `graph/data_cache.ts` | `data_cache.rs`: query-local materialized frames and bypass policy |
| Eager loading in `graph/data_resolver.ts` | `data_resolver.rs`: resolve Node/Link records from explicit sources or a Database snapshot |
| `Pattern.fetchData`, `Patterns.initialize` | Path's Pattern/Patterns use one resolver/cache per initialization |

## Data and TS inheritance

NodeData and LinkData now delegate their cursor behavior to the same Data.
Data owns a Polars frame, named indexes and a cursor Layer for each hop.
current returns a row position; the typed wrappers return NodeRecord or
LinkRecord over their Object. Records and index positions are shared when a
Data cursor is cloned, while lookup/scan positions start fresh.

IndexEntry clones share their positions and reset their cursor, as FQ does.
Arc/RwLock preserves shared additions while retaining Rust Send/Sync support.
Layer keeps index insertion order because FQ's unnamed lookup uses the first
Map entry. New hop layers clone layer zero's indexes with independent cursors.
reset rewinds all layers without rebuilding indexes.

Sequential next retains the last row after it returns false. Indexed find
moves past the end when it returns false, clearing current. This corrects the
previous duplicated cursors, which cleared current on sequential exhaustion.
Node/Link Component binding APIs still clear their value when traversal ends.

The graph subset indexes non-null strings (id/source/target). Arbitrary JS
Map keys and nullable index keys are not implemented. Data returns None before
the first row, including where TS array indexing would yield undefined.

## Cache and resolution

For whole tables, DataCache stores successful, unparameterized reads per query,
including empty frames. Arguments and provenance bypass whole-table reuse.
Errors are never cached. A loader closure calls a registered definition or provider. It receives the
provenance flag and captures the arguments and source context. has_args means args is
present, including an empty map, rather than whether the map has any entries.
The nested Runner produces the evidence for traced definition reads.
The [bounded resolver cache](FLOWQUERY-SOURCE-PARITY.md#bounded-resolver-cache)
also stores completed provider lookups and expansions by ID. These use typed
argument keys and distinguish the actual predicate sent for each read.
Node lookups also distinguish label requirements. Traced execution bypasses
both kinds of entry.

DataResolver accepts an explicit GraphSources pair, two providers, a pair of
definitions, or a caller-owned Database. Patterns share one resolver for an
initialization. Each element receives an independent typed cursor. Node-only
patterns do not request Link records.

## Catalog resolution for Path

```rust
let mut resolver = DataResolver::from_database(&database);
patterns.initialize_with_resolver(&mut resolver)?;
resolver.close()?;
```

The resolver clones the registry at construction. Rebinding a graph or
replacing a definition affects the next resolver. Existing definition handles
and their static caches are shared. Reading the catalog performs no scans.
The first read of a bound graph materializes the requested element kind.
Subsequent label or type selections use that query's cached frame. Cache keys
distinguish Node and Link reads, graph names and registered definition keys.
Closing the resolver prevents further reads, including cache hits. Already
initialized patterns retain their records and can traverse after close.

The selection rules in `data_resolver/catalog.rs` follow FlowQuery's
`graph/data_resolver.ts` and `graph/namespaces.ts`.

| Pattern | Candidate selection |
| --- | --- |
| Explicit `set_graph` | Read the named graph, including an explicit default. An unknown name is an error. |
| Unqualified label or type | Use registered definitions first. Fall back to the default graph when no definition exists for that name. |
| Multiple alternatives | Collect each alternative, preserving occurrences. |
| All required labels | Check every label on the selected graph. An unqualified request requires a default graph and no shadowing definition. |
| No label or type | Read all registered definitions and bound graphs. |

The Pattern's adjacent Nodes supply the Link endpoint labels. Incoming traversal
reverses their stored roles. Link definition keys include qualified endpoint
labels such as `one.Person`. An explicitly named endpoint uses that namespace.
An unqualified endpoint with a registered Node definition uses virtual
identity. Other labelled endpoints use the default graph when present.
Existing Path traversal checks both namespace and ID at each endpoint.

Polars aligns candidate columns by name and fills missing properties with typed
nulls. Incompatible non-null types fail explicitly. Catalog enumeration follows
Rust's ordered maps. FlowQuery maps use insertion order.

Run `cargo run -p gds --example dataset_bf_path_gql_graphs` to traverse
two token graphs with the same Node and Link IDs. The local patterns find
*birds sing* and *birds fly*. A path from the default graph through its local
NEXT link to the other graph finds no match.

## Pattern properties as virtual arguments

FlowQuery's `graph/data_resolver.ts` evaluates MATCH property expressions
before reading a virtual definition. Its Node and Relationship components
then check the properties again on each returned record. The eager Rust
resolver follows both steps for registered and explicitly paired definitions.

```rust
requested.set_property("corpus", gql_to_lower(gql_arg("corpus")));
requested.set_property("word", gql_trim(gql_arg("word")));
```

The definition can use `gql_arg("corpus")` in a trusted file template and
`gql_arg("word")` in its WHERE clause. It must expose both properties for
the Component check. A definition that ignores its arguments cannot make
an unrelated row satisfy the pattern.

The resolver evaluates a nonempty map in one Polars projection before
reading the matching definitions. Labelled Nodes and Links pass their
properties. Unlabelled Nodes retain local checks only. Graph scans keep
their existing argument and cache behavior. Identity constraints are
separate from the property map.

Derived arguments bypass both the query cache and the static definition
cache. Parameterized reads do not replace the ordinary cache entry.
Direct calls to `resolve_node` and `resolve_link` can supply explicit
arguments to the property expressions. The computed property wins a
same-name conflict in the outgoing argument map for that definition only.

## Caller arguments in Path

A caller can author a pattern once and supply a new `SourceArguments` map
for each execution. For example, after adding the Occurrence pattern to Path,

```rust
let args = SourceArguments::from([
    ("corpus".into(), SourceValue::String("QUESTIONS".into())),
    ("word".into(), SourceValue::String(" birds ".into())),
]);
path.initialize_patterns_with_args(&mut resolver, Some(&args))?;
```

The same scope passes through `Match::initialize_with_args`,
`Patterns::initialize_with_args` and `Pattern::fetch_data_with_args`.
Omitting arguments preserves the ordinary cache path. An explicit empty map
counts as a parameterized read.

Before reading sources, Patterns checks argument references in all Node and
Link properties and Node identity constraints. The local checks use bound
expressions while the authored expressions remain available for the next run.
For example, the definition receives `questions` and `birds`. Other elements
still see the caller's original values. A Node identity stays local.

Reset replays the current execution. Reinitializing Path stages a new Match,
so a failed rebind leaves the previous Match in place. Lower-level Pattern
and Patterns cursors require successful initialization after an error.

Virtual property values use SourceValue's strings, booleans and floating-point numbers.
Null, structured values, integers that lose precision and references to
unavailable rows fail before the definition executes. Inheritance of an enclosing Runner's LET registry remains open.

Run `cargo run -p gds --example dataset_bf_path_gql_arguments`. A static
Occurrence definition and one reusable pattern visit sentences, questions and sentences again.
The expected counts for *birds* are 3, 1 and 3. The two occurrences in
sentence s3 have different token offsets. The example checks the original
zero-based JSON row and UNWIND position for each Path match.

## Correlation between MATCH clauses

Run `cargo run -p gds --example dataset_bf_path_gql_correlated`.
The two Paths in this example express the following query.

```cypher
MATCH (s:Sentence)
OPTIONAL MATCH (t:Token {sentence: s.id, word: $word})
RETURN s.id, t.id
```

The first Path supplies a MatchRow. The second uses its property expressions
to select a virtual Token definition's inputs before that definition runs.

```rust
while first.next_match()? {
    let input = first.match_value().unwrap().clone();
    for result in second.matches_for_input(input, &mut resolver, Some(&args))? {
        let row = result?;
        // Both s and t are available. A miss binds t to MatchBinding::Null.
    }
}
```

For *birds*, s1 has no match, s2 has token 0, and s3 has tokens 0 and 2.
The example checks each token's LOAD row against the sentence witness.
This exercises the same property pass-down as FlowQuery's
`graph/data_resolver.ts` and successive `MATCH` execution in
`parsing/operations/match.ts`.

`Match::run_for_input` specializes a private copy of the clause. Qualified
references such as `gql_col("s", "id")` can read an incoming Node or single Link
in a Node property, Link property or local Node identity. Caller arguments
remain separate. The cursor owns its candidates and relationship scope.
It can outlive the resolver and coexist with other inputs' cursors.

A missing alias or field, Path, or multi-Link binding as a scalar is an error.
A referenced null binding or null field short-circuits this clause before
source access. OPTIONAL preserves the input and adds nulls for new names.
This rule applies even inside expressions. General null-aware expression
evaluation over incoming rows remains open. This API consumes one explicit
upstream row at a time. It does not schedule dependencies within a single
clause or batch the reads across rows.

## Dependencies within one MATCH

The opt-in `Path::matches_with_resolver` cursor runs one clause from left to
right. The authored Path stays reusable. The cursor borrows the resolver
until dropped, so every dependent read shares its context and cancellation
signal. The eager initialization methods still allow closing before traversal.

```cypher
MATCH (s:Sentence)-[r:CONTAINS {source: s.id, word: $word}]->(t:Token {id: r.target})
RETURN s.id, t.id
```

Run `cargo run -p gds --example dataset_bf_path_gql_dependent`. Independent
elements load once. The Sentence determines the Link read. Each candidate
Link then supplies its target ID to the Token definition. The example checks
the JSON row across all three witnesses and the token offset across Link and
Token. It reuses the Path for *birds* and *flies*.

The cursor checks references before opening sources. Node properties and
identity constraints and Link properties can use earlier Nodes in the clause
or earlier single Links in the same chain. A Node can also come from an
earlier comma-separated pattern. Missing or forward aliases and references
to a variable-length Link as a scalar are errors. A null dependency skips
that candidate. OPTIONAL applies to the complete clause. The caller supplies
only scalar arguments through this API. For graph properties from a separate
clause use `matches_for_input`.

This is an Oculus extension. In the local FlowQuery reference, a probe with
virtual Sentence, CONTAINS and Token definitions returned the expected row
for literal Link and Token properties. Replacing either literal with an
earlier binding in the same clause returned zero rows. FlowQuery's
`graph/pattern.ts` also supports deferred provider access. The Oculus cursor
currently materializes each dependent read through DataResolver. It does
not batch lookups or reverse the traversal.

## Virtual row provenance

Use `DataResolver::from_database(&db).with_provenance()` with
`Pattern::fetch_data_with` or `Patterns::initialize_with_resolver`.
An explicitly selected definition pair supports the same option.
Each traced statement runs afresh in the resolver's SourceContext, bypassing
both the query cache and the static snapshot without replacing either.
The resolver checks that the nested Runner produced one evidence entry per
output row before attaching the results.

`NodeValue::provenance()` and `LinkValue::provenance()` borrow the producing
`RowProvenance`. For a Path link use `PatternItem::Link(edge)` and
`edge.record.provenance()`. The column shares evidence by row position.
Catalog concatenation preserves that order and leaves empty entries for
ordinary graph rows. Equal IDs can therefore retain different input rows.
Untraced reads and provider-only inputs return `None`.

Cloned values keep the evidence after the resolver closes. Evidence stays
outside the property schema and is omitted from persisted Frames.

## Persistence

DataCache, layers and indexes are runtime state. Path's Object Frames persist
source plans, appearances and pattern definitions; reading them reconstructs
fresh query data/cursors. The persisted layout is unchanged by this step.

## Still to study and port

This integration covers eager Pattern/Patterns reads. Statement and Runner
still receive explicit graph sources or providers. Provider-level deferred access,
batched dependent reads and general schema coercion remain open. The catalog snapshot
pins registrations, with no transactional guarantee for external files.
See `FLOWQUERY-VIRTUAL-PARITY.md` and `FLOWQUERY-SOURCE-PARITY.md`.

Upstream MIT notice: `../node/FLOWQUERY-LICENSE`.
