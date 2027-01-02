# BaseFrame GQL upgrade tracker

[Roadmap history](FLOWQUERY-ROADMAP.md) · [File inventory](#file-inventory) · [Missing operations](#missing-operations) · [Module reviews](#module-reviews) · [Evidence](#evidence)

**Kernel · BaseFrame only · Conceptual validity and empirical adequacy · 2027-01-01**

**Paused before CALL / YIELD · [Five sessions](#five-sessions) · [C. Expressions](#c-expressions) · [Operator audit](#operator-audit) · [Catalog audit](#catalog-audit)**

Start with the [MATCH walk](#one-walk-three-query-forms) to see which rows
reach an expression. Then [follow one WITH](#follow-one-with) to see which
names each row carries. A and B agree with FlowQuery on the tested native
MATCH boundaries. The text readers still accept a single chain. D–F await review.

## Five sessions

Use one short session per day. Each session ends with a query we can
run, its expected result and a note on any difference from FlowQuery.
These are proposed checks. The [missing operations](#missing-operations)
stay open until the corresponding behavior is verified or a difference is
documented as intentional.

| Day | Focus | One question to settle |
| --- | --- | --- |
| 1 | [CALL and YIELD](../../../../../ref/flowquery/src/parsing/operations/call.ts) | Can a call yield zero, one or many rows per input and expose just the selected names to RETURN? |
| 2 | [D. Programs](#d-programs) | Can a second query reuse a LET result and still trace a selected cell back to the first query? |
| 3 | [E. Sources](#e-sources) | Does the same walk over local and provider data keep graph identity when two sources reuse a local ID? |
| 4 | [F. Writes](#f-writes) | Can we update one of two parallel Links in a local fixture, read it back and show that the other Link is unchanged? |
| 5 | [End-to-end review](#evidence) | Can we recover the exact Link, its visits and the computation behind a returned value, then replay the read? |

For day 5, start with [two return trips](#distinct-on-graph-values).
Keep the [heavy Link](#filtered-list-comprehensions) and count both visits
and distinct Links. Link 4 occurs once in each trip. Local FlowQuery
returns two visits, one distinct ID and two distinct traversal records.
The BaseFrame check should recover one graph identity and both visits.
Record any remaining limits before moving on to BaseFrame design.

## File inventory

Of **37 top-level Rust files**, 23 implement GQL or its graph runtime.
The remaining 14 support other work or supply tests. The module reviews
also cover 17 nested implementation files. The inventory ends at BaseFrame.
The Path review follows its live counterpart for comparison.

| GQL group | Top-level files in `base_frame/` |
| --- | --- |
| [A · Query forms](#a-query-forms) | `api.rs`, `ast_node.rs`, `gql_ir.rs` |
| [B · MATCH](#b-match) | `kg.rs`, `record_judgment.rs`, `gql_match.rs` |
| [C · Expressions](#c-expressions) | `gql_expression.rs` · also uses A for query forms and B for row scope and results |
| [D · Programs](#d-programs) | `statement.rs`, `bindings.rs` and the nested [compute](compute/) modules |
| [E · Sources](#e-sources) | `graph_source.rs`, `data.rs`, `data_cache.rs`, `data_resolver.rs`, `database.rs`, `default_graph.rs`, `source_provider.rs`, `source_context.rs`, `source_access.rs`, `polars_source.rs`, `source_where.rs`, `virtual_statement.rs`, `statement_source.rs` |
| [F · Writes](#f-writes) | `write_set.rs` and the nested [write_set](write_set/) modules |

| Other roles | Files | Responsibility |
| --- | --- | --- |
| General Dataset DSL (5) | [core.rs](core.rs), [expr.rs](expr.rs), [lazy.rs](lazy.rs), [series.rs](series.rs), [streaming.rs](streaming.rs) | Frame, expression, lazy, series and batching operations shared with MetaFrame work. |
| Frame infrastructure (4) | [mod.rs](mod.rs), [base.rs](base.rs), [frames.rs](frames.rs), [optimizer.rs](optimizer.rs) | Module exports, BaseFrame results, plan persistence and preparation of MetaFrame Plans. |
| Graph input and storage (3) | [rdf.rs](rdf.rs), [node_store.rs](node_store.rs), [link_store.rs](link_store.rs) | RDF import and Parquet stores. Track separately from query clauses and transactions. |
| Dedicated tests (2) | [source_tests.rs](source_tests.rs), [virtual_tests.rs](virtual_tests.rs) | Evidence for E, alongside the [nested tests](#evidence). |

**DSL boundary.** The general [Dataset DSL](../dsl/) serves several Frames.
[graph.rs](../dsl/functions/graph.rs) and the GQL portion of [macros.rs](../dsl/macros.rs)
author BaseFrame queries. Follow those dependencies when reviewing A and C.
The [MetaFrame](../meta_frame/) Model, Feature and Plan remain outside this inventory.

## Dataset DSL and FlowQuery parity

**Aim for complete coverage of FlowQuery capabilities.** Use FlowQuery
to inventory operations and compare results. Choose the BaseFrame rule
that preserves query meaning, typed columns, row evidence and replay.
When the references disagree, record a small example and explain the
choice. A tested, deliberate difference can close a review.

Keep the current layout. See [conditional evaluation](#conditional-evaluation)
for an example of fixing one difference and leaving another open.
Track [text parsing](#a-query-forms), [programs](#d-programs),
[providers](#e-sources) and [writes](#f-writes) independently.

| Where to look | What belongs there |
| --- | --- |
| Dataset [functions/graph](../dsl/functions/graph.rs) and [macros](../dsl/macros.rs#L462) | Build graph patterns, clauses and expressions. Keep FlowQuery rules here and expose differing [openCypher rules](../dsl/functions/graph/cypher.rs) explicitly. |
| Dataset [expressions](../dsl/expressions/mod.rs) and [namespaces](../dsl/namespaces/mod.rs) | Domain operations and convenient ways to reach them. For example, [ExprNs](../dsl/namespaces/expr.rs#L26) calls a [function](../dsl/functions/expr.rs#L38) that builds a [text expression](../dsl/expressions/text.rs#L35). Graph queries can use their own builders directly. |
| DataFrame [expressions](../../dataframe/expressions/mod.rs) | Build a deferred operation. [GDSExpr](../../dataframe/mod.rs#L77) is a Polars expression. [BaseFrame](gql_expression.rs#L196) checks which operations preserve the current row and resolves graph names. |
| DataFrame [namespaces](../../dataframe/namespaces/mod.rs) | Work on an existing Series. For example, [Series Map lookup](../../dataframe/namespaces/map.rs#L49) applies the same [Map expression](../../dataframe/expressions/map.rs#L51) through the [Series adapter](../../dataframe/expr.rs#L89). |

**Namespace** groups related methods. With a Map expression the key can
vary by row. The Series helper takes a literal key and returns a Series.
Both expose `get`. Matching method names alone miss that difference.
The [Dataset](../dsl/namespaces/core.rs) and [DataFrame](../../dataframe/namespaces/core.rs)
registries reserve names. Registering a name supplies no implementation.

**FlowQuery 1.0.94 at `11d8abb`.** Running [functions()](../../../../../ref/flowquery/src/parsing/functions/functions.ts)
in the reference Runner returned 54 entries across four categories.

| FQ category | Entries | BaseFrame review |
| --- | ---: | --- |
| Scalar | 40 | [C](#scalar-functions) covers all 40 names. See the tested inputs and the remaining differences below. |
| Predicate | 5 | All four [Path predicates](#path-predicates) and the [per-Path sum](#path-weights) work inside one row. |
| Aggregate | 6 | All six [reducers](gql_ir.rs#L276) combine [Path costs](#path-costs-across-rows). See [grouping](#grouping-in-with-and-return) for nulls and empty inputs. |
| Async | 3 | Review USE GRAPH with [memorygraph](../../../../../ref/flowquery/src/parsing/functions/memorygraph.ts) in E. Review LOAD from [schema](../../../../../ref/flowquery/src/parsing/functions/schema.ts) and [source_capabilities](../../../../../ref/flowquery/src/parsing/functions/source_capabilities.ts) with D and E. |

Count by category and name. `sum` occurs twice. Keep [function discovery and extensions](../../../../../ref/flowquery/src/parsing/functions/function_factory.ts)
separate from the [built-ins](../../dataframe/row_functions.rs#L608) that
BaseFrame accepts in saved row expressions.

## Missing operations

This is a shortlist for the native Statement and its program. The module
reviews distinguish missing operations from partial support and differences
between the references.

| Group | FlowQuery and openCypher 9 | FlowQuery review | openCypher 9 review |
| --- | --- | --- | --- |
| [A](#a-query-forms) | Combining queries with UNION and UNION ALL | Multi-statement text programs | Query-part boundaries and state visibility |
| [B](#b-match) | — | — | MANDATORY MATCH |
| [C](#c-expressions) | CALL and YIELD, user-defined functions | Schema and source introspection | Heterogeneous list storage |
| [D](#d-programs) | — | UPDATE and MERGE INTO over LET tables, HTTP LOAD and async functions | — |
| [E](#e-sources) | — | USE GRAPH and virtual definition commands in a query | — |
| [F](#f-writes) | General write clauses interleaved with reads | Dispatch and commit against a provider | Full pattern MERGE and visibility across query parts |

## Module reviews

**Missing** means no corresponding operation exists. **Partial** means a
subset exists. **Check** calls for a comparison. **Decide** marks an open
choice. **Active** indicates work in progress.

Close a tested case as **Verified** when the results agree or **Intentional**
when BaseFrame deliberately differs. Link the evidence and give the reason
for each intentional difference. **Diverged** stays open until resolved.
Split the row if only one part closes.

Use the local [FlowQuery TypeScript reference](../../../../../ref/flowquery/README.md#language-reference)
(**FQ** 1.0.94) and [openCypher 9](../../../../../ref/gql/openCypher9.pdf)
(**C9**) separately. Rows describe source coverage unless a run is identified.
Each observed result applies only to the case and entry point named.

### A. Query forms

A comma continues a MATCH. A second MATCH starts a new clause with the
previous bindings. This distinction determines which Links are available.

| Module | State | Available | Next review |
| --- | --- | --- | --- |
| [api.rs](api.rs) · MATCH | Verified | [Local, deferred and bound queries](compute/provenance_tests.rs#L34-L101) agree on both forms and replay. | Track Shell and inline text separately. |
| [ast_node.rs](ast_node.rs) | Check | The `AstNode` trait serves live graph terms. The [query enum](gql_ir.rs#L498) has the same name. | Keep live reference handling separate from Statement coverage. |
| [gql_ir.rs](gql_ir.rs) · patterns | Partial | A Node or fixed chain can [bind a Path](gql_ir.rs#L707). A [segmented Path](#multiple-ranges-in-one-path) can mix fixed Links and ranges. | Compare multiple labels, alternative Link types and Link properties. |
| [gql_ir/pattern.rs](gql_ir/pattern.rs) | Partial | [Scalar pattern predicates](#scalar-pattern-predicates), match counts and [pattern comprehensions](#pattern-comprehensions) over one Path. | Text syntax remains open. |
| [gql_ir.rs](gql_ir.rs) · MATCH boundaries | Verified | [and_pattern](gql_ir.rs#L715) continues the clause. [then_match](gql_ir.rs#L729) begins a new one. | The second MATCH requires earlier ungrouped MATCH rows. |
| [UNION](../../../../../ref/flowquery/src/parsing/operations/union.ts) / [UNION ALL](../../../../../ref/flowquery/src/parsing/operations/union_all.ts) | Missing | No combined Statement. | Check both branch orders and validate columns even for an empty branch. |

**Reference difference.** Combining `[1,1]` and `[1,2,2]` under one column,
FQ returned `[1,1,2]` for UNION and all five rows for UNION ALL. Reversing
the branches gave `[1,2,2]` for UNION. FQ kept duplicates already in the left
branch. C9 specifies two distinct results for UNION in either order.
For BaseFrame, deduplicate across both inputs for UNION and preserve all
occurrences for UNION ALL. Swapping the branches should preserve multiplicities.

**Text boundary.** The [Rust reader](../../graphframe/gql/pattern.rs) accepts
outgoing and undirected fixed chains. [Shell topology](../../graphframe/plugins/gql.rs)
allows one Link and one returned property. Stage selection is separate.
[Inline GQL](../../../../../model/src/sdsl/baseframe/gql.ts)
reads bounded directed chains, comparisons, grouped counts and ordered results.
Track both readers separately from the Rust query forms.

### B. MATCH

**Which bindings survive?** Repeating a Node name requires the same Node.
Within one result, each Link can appear only once per MATCH. A new MATCH
can use it again.

| Module | State | Available | Next review |
| --- | --- | --- | --- |
| [kg.rs](kg.rs) | Decide | The inline run rejected a duplicate Node ID and a dangling Link. | Decide how to distinguish an `id` property from graph identity. |
| [record_judgment.rs](record_judgment.rs) | Check | Records retain the first mismatch. | Compare a missing property, a present null and an unequal value as match conditions. |
| [gql_match.rs](gql_match.rs) · fixed chains | Verified | [Link uniqueness](compute/provenance_tests.rs#L104) resets at MATCH. Earlier bindings survive. | Keep [graph identity](gql_match.rs#L2386) and parallel Links distinct. |
| [gql_match.rs](gql_match.rs) · direction | Intentional | [Undirected Paths](#undirected-paths) follow both orientations. Stored source and target stay fixed. | Inline text and live cursor support remain separate. |
| [gql_match.rs](gql_match.rs) · OPTIONAL miss | Intentional | [One optional Link](gql_match.rs#L2631-L2674) between bound endpoints. A miss preserves the input with a null Link. | A previous row's Link would give [false evidence](compute/provenance_tests.rs#L223). See the FQ comparison below. |
| [gql_match.rs](gql_match.rs) · OPTIONAL patterns | Partial | [OPTIONAL Paths](#optional-paths) preserve each input on a miss, including when WHERE rejects all candidates. | Check comma-separated patterns in one OPTIONAL clause. |
| [gql_match/path.rs](gql_match/path.rs) | Partial | [Named Paths](#named-paths) preserve ordered Nodes and Links on replay. | Compare optional Paths over virtual definitions. |
| [gql_match/range.rs](gql_match/range.rs) | Partial | [Multiple ranges](#multiple-ranges-in-one-path) share one Path and one Link uniqueness rule. | Check mixed ranges over virtual definitions. |
| [gql_match/unbounded.rs](gql_match/unbounded.rs) · shortest | Partial | [Shortest Paths](#shortest-paths) select one route or all ties per endpoint pair. | Compare only the Paths needed by a downstream LIMIT. |
| [gql_match/unbounded.rs](gql_match/unbounded.rs) · open | Partial | [Unbounded Paths](#unbounded-paths) stop when no unused Link can extend the walk. | Review memory use on dense graphs and early termination with LIMIT. |

#### One walk, three query forms

In the [Token–Lemma graph](../../../../tests/baseframe_tsjson.rs#L4-L27),
Links `a` and `b` join Token `t1` to Lemma `run`. Link `c` joins `t2` to
the same Lemma. Walk to the Lemma and back to **the starting Token**.

| Query form | FQ run · ordered Link pairs | BaseFrame |
| --- | --- | --- |
| One chain in one MATCH | `ab`, `ba` | Same pairs on replay. |
| Two patterns separated by a comma in one MATCH | `ab`, `ba` | Same pairs. Both patterns share Link uniqueness. |
| Two successive MATCH clauses | `aa`, `ab`, `ba`, `bb`, `cc` | Same pairs. The Token and Lemma stay bound. Each Link is eligible again. |

**Control.** Allowing the return to end at any Token gave six pairs in both
runs. This checks Node identity independently of Link reuse.
See [FQ uniqueness cases](../../../../../ref/flowquery/tests/graph/uniqueness.test.ts#L84-L116)
and C9 *Uniqueness*. The [native regression](compute/provenance_tests.rs#L34-L101)
checks the returned Link IDs, captured witnesses and reopened Paths.
[Shared providers](source_tests.rs#L1351-L1361) and [virtual definitions](virtual_tests.rs#L2004-L2029)
also have coverage across MATCH boundaries.

**OPTIONAL.** The [earlier comparison](../path/MATCH-PARITY.md#verified-departure-from-upstream)
found a stale Link after a successful FQ row followed by a miss. Keep Organon's null extension.

#### Scalar pattern predicates

```cypher
MATCH (a:Item)
WHERE (a)-[:USES]->()
RETURN a.name, size((a)-[:USES]->()) AS uses
```

The [three Item graph](gql_expression/tests.rs#L21) has two Links from alpha
to beta and one from beta to gamma. MATCH over the Links produces three
rows. Testing the pattern in WHERE keeps each qualifying input row once.

| Check | Local FQ memorygraph | BaseFrame Rust |
| --- | --- | --- |
| [Positive predicate](gql_expression/tests.rs#L5844) | alpha, beta | alpha, beta |
| NOT | gamma | gamma |
| Target named gamma OR source named gamma | beta, gamma | beta, gamma |
| [Both endpoints bound](gql_expression/tests.rs#L5921) | alpha to beta, beta to gamma | Same two pairs |
| [size(pattern)](gql_expression/tests.rs#L5874) after the positive test | Rejected the size argument | alpha 2, beta 1 |

**Reference choice.** Follow C9 pp. 89–90 and 144 for predicates and
counts. The [FQ tests](../../../../../ref/flowquery/tests/compute/runner.test.ts#L2355-L2443)
cover WHERE. Projecting the bare pattern in the local FQ run gave false
for all three Items. BaseFrame offers an explicit Boolean through
`with_pattern` and a count through `with_pattern_size`.

**Reading path.** Start with the [public example](../../../../tests/base_frame_api.rs#L414).
Build one [gql_pattern](gql_ir/pattern.rs#L31) with at least one bound Node.
Empty names mean independent anonymous positions. Use `where_pattern`
for one test or [where_patterns](gql_ir/pattern.rs#L152) to combine tests
and ordinary expressions. Use `where_exists` for a branch with new names.

- [Parallel witnesses](gql_expression/tests.rs#L5874) stay in the Runner trace. Saved-plan replay reproduces the result rows.
- [A missing OPTIONAL endpoint](gql_expression/tests.rs#L5949) gives null. A present Node with no match gives false or zero.
- [Bounded and open ranges](gql_expression/tests.rs#L5988) count Link sequences. Range Links must be anonymous.
- [Graph namespaces and Link types](gql_expression/tests.rs#L6005) distinguish equal local IDs. [Provider reads](source_tests.rs#L2504) include anonymous targets.

These helpers filter existing rows. Attaching a scalar pattern to the
candidate search inside OPTIONAL or shortest Paths remains separate work.

#### Undirected Paths

```cypher
MATCH (a)-[r:USES]-(b)
RETURN a.name AS src, b.name AS dst, r.w AS weight
```

In Shell topology, try `MATCH (a)-[r:USES]-(b) RETURN b.id` on a graph
with USES Links. The [FQ parser](../../../../../ref/flowquery/src/parsing/parser.ts#L2046-L2112)
accepts the longer query above. The local memorygraph run gave three rows.
The equivalent Rust test uses Link IDs to distinguish the same three Links.

| Walk | FQ weights | BaseFrame Link IDs |
| --- | --- | --- |
| alpha to beta | 1, 2 | `ab1`, `ab2` |
| beta to alpha | — | `ab1`, `ab2` |
| beta to beta | 3 | `bb` |

**Intentional.** Follow C9 p. 66, Table 52 for both orientations.
[Parallel Links](gql_expression/tests.rs#L5375) retain separate identities.
A self-loop matches once. The same local Node ID in [two graphs](gql_expression/tests.rs#L5497)
still gives two endpoints. On a reverse walk, the Path starts at the
stored target. The Link keeps its original source and target.

The [public API example](../../../../tests/base_frame_api.rs#L79) uses
[undirected](../dsl/functions/graph.rs#L556) in place of `outgoing` or `incoming`.
In [bounded and open ranges](gql_expression/tests.rs#L5440)
each step can change direction. Returning along a parallel Link is legal.
A [second MATCH](gql_expression/tests.rs#L5558) makes the same Link eligible
again. Check [OPTIONAL misses](gql_expression/tests.rs#L5533),
[a pinned Node](source_tests.rs#L2482) and [typed virtual Links](virtual_tests.rs#L2119).
A virtual hop still needs one unambiguous definition.

### C. Expressions

[Expression review](FLOWQUERY-EXPRESSION-PARITY.md) · [FQ functions](../../../../../ref/flowquery/src/parsing/functions/)

C has one dedicated top-level file. [gql_expression.rs](gql_expression.rs)
checks an expression and resolves its names. Polars evaluates it as part
of the plan built by [gql_match.rs](gql_match.rs). [gql_col](../dsl/functions/graph.rs#L61)
returns a [Polars Expr](../../dataframe/mod.rs#L77), so you can call a
supported method like `.str().to_uppercase()` directly on a Node property.
See the [working example](../../../../tests/base_frame_api.rs#L882).

| Change | Read first | When to follow it further |
| --- | --- | --- |
| Compute a value on each row | [DSL helpers](../dsl/functions/graph.rs) and [supported operations](gql_expression.rs#L196) | A helper built from supported operations can leave A and B alone. For a new serializable Rust function check [registered built-ins](../../dataframe/row_functions.rs#L608). |
| Change a clause or its visible names | A defines the [query forms](gql_ir.rs#L498). B [builds the row scope](gql_match.rs#L1661). C [resolves names](gql_expression.rs#L48) in that scope. | Check D for [column origins](compute/metadata.rs#L615) and [row evidence](compute/provenance.rs#L571). Check E if a [WHERE filter](source_where.rs#L535) can narrow provider reads. |

#### Pattern comprehensions

```cypher
MATCH (a:Person {name: 'Charlie Sheen'})
RETURN [(a)-[]->(b) WHERE b:Movie | b.year] AS years
```

The [public Rust example](../../../../tests/base_frame_api.rs#L462) follows
C9 pp. 19–20, Table 15. Charlie stays on one row. The local WHERE drops
the Link to another Person and the projection gives `[1979, 1984, 1987]`.
This is the typed BaseFrame DSL. Shell parsing of the brackets remains open.

| Step | Module | What to check |
| --- | --- | --- |
| A · Build | [GraphPattern::project](gql_ir/pattern.rs#L73) | Bind existing names, introduce local Nodes and Links, optionally name the Path and filter its matches. |
| B · Match | [Invocation scope](gql_match.rs#L689) | Each [outer value](gql_expression/tests.rs#L6161) applies to its own row. [Wholly local patterns](gql_expression/tests.rs#L6212) need no shared endpoint. |
| C · Project | [PatternExpressions::collect](gql_ir/pattern.rs#L131) | Use `p.collect(years)` inside `gql_return!` or `where_patterns`. Use `with_comprehension` to retain the list by name. |
| D · Inspect | [Witnesses and replay](gql_expression/tests.rs#L6095) | One element per qualifying match in traversal order, including duplicates and nulls. No matches give `[]`. Only the list escapes the local scope. |
| E · Read | [Provider scans](source_tests.rs#L2528) and [LOAD fields](gql_expression/tests.rs#L6232) | Read Nodes and Links once each in the provider fixture. A threshold can come from a record without an ID. |

[Named Paths](gql_expression/tests.rs#L6187) support fixed, bounded and open
walks, including zero hops. The [outer anchor and local WHERE](gql_expression/tests.rs#L6258)
limit which matches reach the projection. Scalar [pattern tests](#scalar-pattern-predicates)
still require existing bindings for every named position.

**FlowQuery comparison.** On the [three Items](gql_expression/tests.rs#L21-L46),
`[(a)-[r:USES]->(b) | b.name]` gave `[false, null, null]` on every row in the
local FQ memorygraph. BaseFrame gives `["beta", "beta"]`, `["gamma"]`, `[]`.
For weights of at least 3, FQ's equivalent `COLLECT { MATCH … RETURN r.weight }`
gave `[3]`, `[4]`, `[]`. Follow C9 for the bracket form.

#### Follow one WITH

Open the [three Item rows and three Links](gql_expression/tests.rs#L21-L48)
and the [query and assertions](gql_expression/tests.rs#L467-L502). Follow
Link `bc` from beta to gamma. The first WITH sets `y = 4 + 1`. The next
reads `WITH y + r.weight AS y, y AS old` with weight 4.

1. [gql_with!](../dsl/macros.rs#L462) builds one [WITH in A](gql_ir.rs#L886) with two named expressions.
2. B [keeps the incoming names visible](gql_match.rs#L1124-L1237) while [calling C](gql_match.rs#L1000-L1044) to [resolve the alias and Link property](gql_expression.rs#L48-L119).
3. Both expressions read **5**. The next clause sees **y = 9** and **old = 5**.
   For `WHERE y > 6`, only this row survives. For `y > 4`, all three survive.
   The native test and FQ agreed on the counts and the values of `y`, `old` and `delta` at 6.

| Module | State | Available | Next review |
| --- | --- | --- | --- |
| [gql_expression.rs](gql_expression.rs) | Partial | Checks row operations and resolves properties, aliases, arguments and LET values. | See [scalar functions](#scalar-functions) for all 40 names and the current limits. See [OPTIONAL Paths](#optional-paths) for null results. |
| [gql_ir/entity.rs](gql_ir/entity.rs) | Partial | [Node and Link metadata and properties](#graph-entity-functions) in row expressions. | See [entity keys](#entity-keys) for absent and reserved fields. |
| [gql_ir/entity.rs](gql_ir/entity.rs#L30) · identity | Verified | [Entity equality](#entity-equality) uses the same graph keys as MATCH. | See [Path equality](#path-equality) for ordered visits and Links. |
| [gql_match/path.rs](gql_match/path.rs#L352) · choices | Verified | [CASE and coalesce](#choose-a-node-or-link) preserve selected Nodes and Links through WITH. | Follow [branch evidence](compute/provenance.rs#L455) into [cell inputs](compute/metadata.rs#L115). See [Link endpoints](#link-endpoints) for the return hop. |
| [graph::cypher](../dsl/functions/graph/cypher.rs) | Partial | [C9 list and Map examples](#opencypher-9-lists-and-maps) run through the native Statement. | See [equality and membership](#equality-and-membership) for mixed types, precision and nulls. |
| [Function catalog](../dsl/functions/graph/catalog.rs#L49) | Verified examples | [51 entries and 101 examples](#catalog-audit) run in both engines. | See [list positions](#list-positions), [splitting text](#splitting-text) and [joining list elements](#joining-list-elements). |
| [gql_ir/list_scope.rs](gql_ir/list_scope.rs) | Verified | [Nested list scope](#nested-list-scope) covers shadowing, outer rows and three local variables. | Keep invalid captures separate from null elements. |
| [gql_ir.rs](gql_ir.rs#L895) · ordinary WITH | Intentional | [WITH scope](#with-scope) keeps earlier names by default as in [FQ](../../../../../ref/flowquery/src/parsing/operations/with.ts). Use `only` for C9 projection. | [Renamed Nodes and Links](#entity-aliases-and-nested-scopes) retain identity as values. Omitted graph names remain reserved. |
| [gql_match.rs](gql_match.rs) · grouped WITH scope | Intentional | [Grouping](gql_match.rs#L1956-L1997) exposes only keys and reducer outputs at top level. | Keep contributing inputs as evidence. An [empty group](compute/provenance_tests.rs#L815-L839) has no input row to supply an earlier alias. |
| [gql_ir.rs](gql_ir.rs#L908) · WITH DISTINCT | Intentional | [Groups equal tuples](#with-scope), including [repeated nulls](../../../../tests/gql_opencypher.rs#L552). | Only the keys survive. Each group retains its contributing rows. |
| [gql_match/path.rs](gql_match/path.rs#L295) · collected Paths | Verified | [COLLECT and UNWIND](#collected-paths) preserve the order of Paths and the Nodes and Links within each Path. | See [list projections](#project-from-a-list-of-paths) for selecting one Link per Path. |
| [gql_match/path.rs](gql_match/path.rs#L375) · list projections | Verified | [Project Nodes, Links and whole Paths](#project-from-a-list-of-paths) through nested list scopes. | See [entity fields](#entity-fields-in-comprehensions) for reading each Link directly. |
| [gql_ir/entity.rs](gql_ir/entity.rs#L123) · expression operands | Verified | [ID, type, labels and properties](#entity-fields-in-comprehensions) work inside a list projection or filter. | [Keys](#entity-keys) keep the BaseFrame property rules. See [stored endpoints](#endpoints-in-comprehensions) for Node results. |
| [gql_match/path.rs](gql_match/path.rs#L528) · nullable properties | Verified | [Path weights](#path-weights) sum per route, including routes without weights. | Choose a strict or nullable read. A missing Path still needs an explicit fallback. |
| [gql_match.rs](gql_match.rs#L1335) · DISTINCT on graph values | Intentional | [Reducers and grouping](#distinct-on-graph-values) use the same identity as equality. | Follow [collected Links](../../../../tests/base_frame_api.rs#L2568) through UNWIND. |
| [gql_match.rs](gql_match.rs) · results | Partial | RETURN, DISTINCT, [inferred grouping keys](#grouping-in-with-and-return), UNWIND, SKIP and LIMIT. | See [combined outputs](#combining-reducers) for arithmetic on groups. |
| [gql_ir/group.rs](gql_ir/group.rs) · combined reducers | Verified | [One group per key](#combining-reducers) with multiple reducers in a single WITH or RETURN expression. | Use a second clause to reduce a grouped result again. |
| [gql_match.rs](gql_match.rs#L1492) · [ORDER BY](#order-by) | Intentional | Stable sort with FlowQuery or C9 null placement. An adjacent sort can use inputs omitted from an ordinary projection. | Use projected names after grouping or DISTINCT. |
| [gql_match.rs](gql_match.rs) · subqueries | Partial | Correlated EXISTS, COUNT and COLLECT in supported scopes. | [Nested COUNT inside COLLECT](#entity-aliases-and-nested-scopes) retains outer inputs. Disconnected scans remain outside this scope. |
| [CALL / YIELD](../../../../../ref/flowquery/src/parsing/operations/call.ts) | Missing | No general procedure call in a Statement. | Distinguish FQ async functions from C9 procedures and yielded columns. |

**Empty group.** On scores 2, 4 and 7, [FQ](../../../../../ref/flowquery/src/parsing/operations/aggregated_with.ts) ran
`MATCH (a:Item) WITH a.score AS raw WHERE false WITH count(raw) AS n RETURN raw, n`
and returned **raw = 7, n = 0**. [BaseFrame rejects raw](compute/provenance_tests.rs#L815-L839)
after grouping. The count has no contributing rows. No input score belongs
to that result.

#### WITH scope

```cypher
MATCH (a:Item)-[r:USES]->(b)
WITH a.name AS name
RETURN name
```

For [two Links from alpha and one from beta](../../../../tests/base_frame_api.rs#L882),
compare these [gql_with!](../dsl/macros.rs#L462) clauses.

| After `rows;` | Names visible to RETURN | Values of name |
| --- | --- | --- |
| `name = gql_col("a", "name")` | a, r, b, name | alpha, alpha, beta |
| `only name = gql_col("a", "name")` | name | alpha, alpha, beta |
| `distinct name = gql_col("a", "name")` | name | alpha, beta |

**Why expose both scopes?** FQ accepted `RETURN name, r.w AS weight` after
the ordinary WITH and returned weights 1, 2 and 3. After WITH DISTINCT it
returned 3 for both names. Neither Link from alpha had weight 3.
BaseFrame rejects that read after `only` or `distinct`. The original Links
remain available as [row evidence](../../../../tests/base_frame_api.rs#L882).
See C9 p. 42, *Variables*.

Use `gql_with!(rows; only [b, r], walk = gql_var("p"))` to carry a Node,
a Link and a named Path into [another MATCH](../../../../tests/base_frame_api.rs#L934).
The brackets also accept LOAD records. [All expressions](gql_match.rs#L1124)
read the incoming names together. [Lineage](compute/metadata.rs#L615)
follows the same rule for [CASE and rebinding](../../../../tests/gql_opencypher.rs#L501).
Use fresh graph names for new bindings. See also [OPTIONAL Path reuse](../../../../tests/base_frame_api.rs#L990)
and [correlated COLLECT](../../../../tests/base_frame_api.rs#L1011).

#### Entity aliases and nested scopes

```cypher
MATCH (a:Item {name:'alpha'})-[r:USES]->(b)<-[s:USES]-(a)
WITH a AS item, s AS edge, r AS other
RETURN item.name, id(edge), type(edge), edge.weight, edge = other
```

**Verified.** Both engines return alpha twice. The selected Link IDs
are 4 and 3, with weights 4 and 2. Each differs from the outward Link.
[BaseFrame](../../../../tests/base_frame_api.rs#L4060) reads the stored
source as alpha on both return hops. Use [gql_entity](../dsl/functions/graph.rs#L880)
to project a matched Node or Link as a value. Keep the original graph
binding for a subsequent MATCH anchor.

[COUNT inside COLLECT](../../../../tests/base_frame_api.rs#L4142) returns
`[1,1]` for alpha and `[]` for beta. Both engines preserve the outer
`degree = 99`. The inner count uses the outer threshold, and the local
source alias expires when the subquery returns.

#### ORDER BY

```cypher
MATCH (a:Item)-[r:USES]->(b)
WITH a.name AS name ORDER BY r.weight DESC LIMIT 2
RETURN name
```

```rust
let top = gql_with!(rows; only name = gql_col("a", "name"))
    .order_by_cypher([OrderItem::desc(gql_col("r", "weight"))])
    .limit(2);
let query = gql_return!(top; name = gql_var("name"));
```

[The two rows](../../../../tests/base_frame_api.rs#L1026) are **beta, alpha**.
Their Links are **bc, ab2**, with weights **3, 2**. The sort can read the
omitted Link. RETURN can read only `name`. [Metadata](compute/metadata.rs#L413)
records the weight read, while the name still traces to the Item.

| Native method | ASC on 2, null, 1, 2 | DESC on the same input |
| --- | --- | --- |
| [order_by](gql_ir.rs#L751) · [FlowQuery](../../../../../ref/flowquery/src/parsing/operations/order_by.ts) | null, 1, 2, 2 | 2, 2, 1, null |
| [order_by_cypher](gql_ir.rs#L756) · C9 pp. 95–96 | 1, 2, 2, null | null, 2, 2, 1 |

The local FQ Runner gave the first row for RETURN. On `UNWIND [2,3,1] AS x
WITH -x AS y ORDER BY x DESC RETURN y` it kept input order. BaseFrame
applies the sort at WITH. Both methods use the [same stable Polars sort](gql_match.rs#L1501).

- C9 pp. 93–94 allow an [immediate sort](gql_ir.rs#L649) to read incoming
  and projected names. [New aliases win](../../../../tests/gql_opencypher.rs#L611).
  [DISTINCT](../../../../tests/gql_opencypher.rs#L651) and grouping expose only outputs.
- [Mixed directions](../../../../tests/gql_opencypher.rs#L574) place nulls per key.
  Ties preserve input order. A [local LIMIT](../../../../tests/base_frame_api.rs#L1063)
  takes the top Link separately for each caller.

#### Grouping in WITH and RETURN

```cypher
MATCH (a:Item)-[r:USES]->(b)
RETURN a.name AS name, count(r) AS n
```

```rust
let query = gql_return!(rows;
    name = gql_col("a", "name"),
    n = gql_count(gql_id("r"))
);
```

**Verified.** The local FQ memorygraph and the [Rust query](../../../../tests/base_frame_api.rs#L735)
give alpha **2** and beta **1**. Both Links from alpha reach beta.
Counting distinct target names gives alpha **1**. Putting the count
first preserves the requested column order. The trace for alpha's count
retains `ab1` and `ab2`, including after ordering the groups.

| Follow the result | Where to look |
| --- | --- |
| Build the columns | [WITH and RETURN](../dsl/macros.rs#L462) accept ordinary row expressions alongside [Reducer::on](gql_ir.rs#L344). A reducer makes the plain row expressions grouping keys. Without one, rows stay separate. |
| Inspect the group | [Projection](gql_ir.rs#L878) uses the same grouping as explicit `aggregate` and `with_aggregates`. [Pattern results](../../../../tests/base_frame_api.rs#L863) can also supply keys. |
| Count a missing Link | [OPTIONAL](../../../../tests/base_frame_api.rs#L811) retains gamma. `gql_count_rows()` counts its one row. `gql_count(gql_id("r"))` counts zero Links. The local FQ runner rejected `count(*)`. BaseFrame follows C9 p. 150. |
| Use the output | [Grouped WITH](../../../../tests/base_frame_api.rs#L793) exposes keys and reducer aliases. Filter those groups or calculate a new column from their values. |

The [model-building example](../../../../examples/dataset_bf_grouped.rs)
adds a Polars Feature to a deferred Link, collects once and replays the
saved Path. Group by Item ID as well as name to keep namesakes separate.
The evidence column lists the contributing Links. Use Polars
`total.true_div(count)` to retain a fractional mean from integer inputs.
The two weights 1 and 2 give alpha a mean of **1.5**.

```sh
cargo run --locked -p gds --example dataset_bf_grouped
```

#### Combining reducers

```cypher
MATCH (a:Item)-[r:USES]->(b)
RETURN a.name AS name, sum(r.weight) / count(r.weight) AS mean,
       max(r.weight) - min(r.weight) AS span
```

```rust
let w = gql_col("r", "weight");
let query = gql_return!(rows;
    name = gql_col("a", "name"),
    mean = Reducer::Sum.on(w.clone()) / gql_count(w.clone()),
    span = Reducer::Max.on(w.clone()) - Reducer::Min.on(w),
);
```

| Item | Link weights | mean | span |
| --- | --- | ---: | ---: |
| alpha | 1, 2 | 1.5 | 1 |
| beta | 3 | 3 | 0 |

The local FQ Runner and [native RETURN](../../../../tests/base_frame_api.rs#L1085)
agreed. [One grouping](gql_ir/group.rs#L121) supplies all four reducers.
Polars evaluates the arithmetic per group. Alpha's mean traces to Links
`ab1` and `ab2`. [A grouped WITH](../../../../tests/base_frame_api.rs#L1142)
can filter on `mean` or pass it to another grouping. Only the authored
columns are available to later clauses.

- On `[1, null, 2]` both engines give **1.5** for `sum(x) / count(x)`
  and **1** for FlowQuery's `avg(x)`. [The test](../../../../tests/gql_opencypher.rs#L682)
  also checks conditional results, two uses of SUM and replay.
- [Empty input](../../../../tests/base_frame_api.rs#L1175) gives a null mean
  for a global group and zero rows with a grouping key. A local global
  reduction runs once per caller.
- Both engines reject nested reducers such as `max(sum(x))` in one clause.
  [Projection::map and zip](gql_ir/group.rs#L62) apply scalar operations
  after reduction. The native forms leave the text readers unchanged.

#### Scalar functions

[FQ](../../../../../ref/flowquery/src/parsing/functions/functions.ts) lists **40** names
under `RETURN functions('scalar')`. A scalar produces one value per input
row. The [catalog audit](#catalog-audit) pairs 78 scalar examples with their
Rust expressions. `log`, `log10`, `pow`, `type`, `toFloat` and `stringify` each
have two examples. `round` and `toInteger` each have three.
`head`, `last`, `tail` and `size` each have four.
`join`, `range`, `split` and `toString` each have five.
The tables below track other inputs and remaining differences.

| Functions | Verified examples | Remaining differences or checks |
| --- | --- | --- |
| [coalesce](gql_expression.rs#L282-L285) | [Null selects the fallback](gql_expression/tests.rs#L301-L355). Empty text stays empty. Both reject [an empty argument list](gql_expression/tests.rs#L453-L463). | [Strict conversions agree. Mixed output types differ.](#conditional-evaluation) |
| [toInteger, toFloat, toString](../dsl/functions/graph.rs#L85-L126) | [Conversions](gql_expression/tests.rs#L1054-L1165) give 1 for Boolean true as an integer, 0 for blank text as a float and `"42"` for 42.0 as text. | FQ and BaseFrame reject `"true"` as a number. Use [C9 conversions](#numeric-conversions) for null on failed parsing. |
| [log, log10, pow, round](../dsl/functions/graph.rs#L134-L170) | [Numeric tests](gql_expression/tests.rs#L931-L1051) give `log(0) = −∞`, `log10(-1) = NaN`, `pow(9, 0.5) = 3`, `round(-2.5) = −2` and `round(-2.5, 0) = −3`. | See [argument types and extreme exponents](#numeric-functions). Floating-point results may differ in the last digits. |
| [trim, toLower, replace, substring](../dsl/functions/graph.rs#L226-L271) | [Text tests](gql_expression/tests.rs#L1308-L1340) cover cleanup, global digit replacement and `substring('birds', 4, -2) = 'rd'`. | See [string functions](#string-functions) for literal replacement, UTF-16 offsets and C9 bounds. |
| [string_distance](../dsl/functions/graph.rs#L213-L216) | [UTF-16 distance](gql_expression/tests.rs#L1249-L1305) gives 0.5 for 😀 versus 😃, 0 for two empty strings and null for a missing operand. | Keep [plan replay and the original Token](gql_expression/tests.rs#L1192-L1246) in the tests. |

**Follow a Token.** In the [spelling query](gql_expression/tests.rs#L1192-L1238),
`" Bird "` becomes `"bird"` through trim and lowercase. Against `"bird"`,
both runs scored it **0**, `"birds"` **0.2** and `"bard"` **0.25**.
Trim and lowercase use Polars expressions. Distance calls a
[registered operation](../../dataframe/row_functions.rs#L42-L49) with its own
[Rust implementation](../../dataframe/string_distance.rs#L8-L31). The query uses
the existing WITH and RETURN forms in A and B.

#### Numeric functions

**Verified · FlowQuery and BaseFrame.** `log`, `log10`, `pow` and `round`
require numbers. Both engines reject `pow('2', 3)`. Convert text explicitly.

```cypher
RETURN pow(toFloat('2'), 3) AS cube,
       toString(pow(10, 309)) AS large,
       toString(round(2, -324)) AS tiny
```

The results are `8`, `"Infinity"` and `"NaN"`. The [catalog examples](../../../../tests/flowquery_catalog.rs#L69)
use text to distinguish nonfinite results from missing values in JSON.
[Null evaluation](../../../../tests/gql_opencypher.rs#L3041) depends on the
operation. A missing value skips the precision expression in `round`.
`pow` evaluates both inputs before testing for null.

**Verified · precision per row.** [FQ round](../../../../../ref/flowquery/src/parsing/functions/round.ts)
and [BaseFrame](gql_expression/tests.rs#L3099-L3154) both round `-1.25`
with precisions `[0, 1, null]` to `[-1, -1.3, null]`. Use
[gql_round_to_expr](../dsl/functions/graph.rs#L168-L170) for a column,
WITH alias or argument. Use `gql_round_to` for a fixed integer and
`gql_round` to omit precision. The [registered operation](../../dataframe/row_functions/math.rs#L44)
preserves both inputs in the trace and survives plan replay.
[Tests](gql_expression/tests.rs#L3157-L3204) cover argument changes and
rejection of fractional, nonfinite, text and Boolean precision.
See the [numeric rules and tests](FLOWQUERY-EXPRESSION-PARITY.md#numeric-functions).

| Other FQ scalar names | State | Where to continue |
| --- | --- | --- |
| head, last, tail, size | Verified | See [missing and empty lists](#list-positions) and [Path selection](#select-a-path-element). |
| range | Verified | [Range endpoints](#range-endpoints) cover fractional values, missing bounds and branch selection. |
| split, join, keys | Verified | See [splitting text](#splitting-text), [joining list elements](#joining-list-elements) and [lists and property Maps](#lists-and-property-maps). See [entity keys](#entity-keys) for Nodes and Links. |
| id, elementId, labels, type | Partial | [Graph bindings](#graph-entity-functions) and [value types](#value-types) have separate helpers. |
| properties | Partial | [Entity records](#graph-entity-functions) and [Map properties](#lists-and-property-maps) are both available through [cypher::properties](../dsl/functions/graph/cypher.rs#L60). |
| length, nodes, relationships | Partial | [Named Paths](#named-paths) work for a single Node, fixed chains, bounded segments and [open ranges](#unbounded-paths). [Selection](#select-a-path-element) and [UNWIND](#unwind-a-path) preserve entity reads. [OPTIONAL misses](#optional-paths) follow C9. |
| date, datetime, localdatetime, time, localtime | Partial | [Calendar records](../dsl/functions/graph/temporal.rs#L22) accept ISO dates and datetimes, integer epoch milliseconds, Polars Date or Datetime and [component Maps](#temporal-component-maps). [Time views](#time-and-local-time) also accept clock text and Polars Time. Local views require a zone. |
| duration | Intentional | [ISO durations](../../../../tests/base_frame_api.rs#L585) keep calendar months apart from days. [Fractional hours and minutes](#fractional-hours-and-minutes) work in ISO text, Maps and records. [Signs and calendar fractions](#signed-durations-and-calendar-fractions) preserve whole calendar months. |
| timestamp, rand | Intentional | [Clock](../../../../tests/base_frame_api.rs#L503) and [random seed](../../../../tests/base_frame_api.rs#L622) are captured when authoring the expression. Path replay repeats them. |
| toJson, stringify | Partial | [Decode into a declared type](../dsl/functions/graph.rs#L340). Render records and lists. Extra record keys outside the schema are ignored. Property Maps use a physical list of entries. |
| functions | Partial | [Discover signatures](#function-catalog) for all 51 native expressions. Category is fixed at construction. Dynamic extensions and the three async providers remain outside this catalog. |

#### Function catalog

**Which functions take a Path?** Ask the catalog for a parameter named
`path`. Each answer describes a different way to read the same traversal.

```cypher
WITH functions('scalar') AS fs
UNWIND fs AS f
UNWIND f.parameters AS p
WITH f, p WHERE p.name = 'path'
RETURN f.name AS name, f.output.type AS result
```

| Function | Result in both engines | BaseFrame builder |
| --- | --- | --- |
| `length` | number | [gql_length](../dsl/functions/graph.rs#L791) |
| `nodes` | array | [gql_nodes](../dsl/functions/graph.rs#L770) |
| `relationships` | array | [gql_relationships](../dsl/functions/graph.rs#L781) |

**Verified.** The local FlowQuery runner and the [BaseFrame query](../../../../tests/gql_opencypher.rs#L2622)
returned those three rows. Follow [one walk](#named-paths) to see the actual
Nodes and Links. [Two sums](../../../../tests/gql_opencypher.rs#L2520) show
why the key includes category. A predicate projects a list in one row.
An aggregate combines values across rows.

The [51 signatures](../dsl/functions/graph/catalog/entries.rs#L57) match
the reference names, categories and result types. All 101 catalog examples
returned results in FlowQuery. [BaseFrame replay](../../../../tests/gql_opencypher.rs#L2466)
checks the nested metadata. The [field guide](FLOWQUERY-EXPRESSION-PARITY.md#function-catalog)
explains five deliberate parameter differences for `join`, `round`,
`split`, `substring` and `stringify`.

#### Catalog audit

**All 51 native entries have a working example.** The [Rust test](../../../../tests/flowquery_catalog.rs#L222)
executes every example through the DSL and replays its saved plan.
The [live comparison](../../../../tests/flowquery_catalog.rs#L269) runs the
catalog text in local FlowQuery 1.0.94 at `11d8abb`.

| Group | Entries | Examples checked in both engines |
| --- | ---: | ---: |
| [Scalar](#scalar-functions) | 40 | 78 |
| [Predicate](#list-quantifiers) | 5 | 17 |
| [Aggregate](#path-costs-across-rows) | 6 | 6 |
| **Total** | **51** | **101** |

Of 101 examples, 95 matched directly. Four compare shared fields or
identifiers and two check clock and random bounds.
See [comparison rules and reference examples](FLOWQUERY-EXPRESSION-PARITY.md#catalog-audit).

- **Verified.** The catalog covers [hexadecimal, binary and octal text](#numeric-conversions), [lists and records in `toString`](#nested-values-in-tostring) and [number formatting](#number-formatting).
- **Intentional.** Keep [typed columns](#conditional-evaluation), [explicit time zones](#time-and-local-time), replayable clocks and seeds, and [null OPTIONAL Paths](#optional-paths).
- **Separate work.** The three async entries belong to D and E. [Procedure calls and user functions](#missing-operations) remain open. This audit covers the native DSL. Text parsing and full openCypher conformance are separate questions.

#### Operator audit

[FlowQuery operators](../../../../../ref/flowquery/src/parsing/expressions/operator.ts) are
separate from the 51 function entries. The [live audit](../../../../tests/flowquery_catalog/compare.cjs)
checks the exported operator names against [26 native cases](../../../../tests/flowquery_catalog/operators.rs).
Each native case executes and replays. The comparison maps Boolean results
to FlowQuery's 1 and 0.

| Family | Count | What the examples check |
| --- | ---: | --- |
| [Arithmetic](../../../../tests/gql_opencypher/operators.rs#L132) | 7 | Addition, subtraction, multiplication, division, remainder, power and unary minus |
| [Comparisons](../../../../tests/gql_opencypher/operators.rs#L185) | 8 | Equality, inequality, four ordered tests, IS NULL and IS NOT NULL |
| [Boolean](#boolean-logic) | 3 | AND, OR and NOT. XOR is a separate Cypher check. |
| [Membership](#in-and-not-in) | 2 | IN and NOT IN |
| [String predicates](#string-predicates) | 6 | Three literal searches and their negations |

**Intentional.** BaseFrame keeps typed numeric nulls, exact integer
comparisons and homogeneous lists. The IS examples cover null tests.
JavaScript loose equality and implicit mixed-type arithmetic are outside
this audit. See [arithmetic and comparison boundaries](FLOWQUERY-EXPRESSION-PARITY.md#arithmetic-and-comparison-boundaries).

#### Boolean logic

```cypher
RETURN false AND (toInteger('bad') > 0) AS a,
       true OR (toInteger('bad') > 0) AS b
```

**Verified.** The right operand is unnecessary in both expressions.
The answers are false and true. Switching the left operands exposes
the conversion error. A null left operand can still require the right
operand under Cypher rules.

| Expression | FlowQuery helpers | Cypher helpers |
| --- | --- | --- |
| `true AND null` | false | null |
| `false OR null` | false | null |
| `NOT null` | true | null |
| `false AND null` | false | false |
| `true OR null` | true | true |

[All nine pairs](../../../../tests/gql_opencypher/operators.rs#L15) and
[conversion guards](../../../../tests/gql_opencypher/operators.rs#L78)
cover RETURN and WHERE. See [Boolean operands](FLOWQUERY-EXPRESSION-PARITY.md#boolean-operands)
for list elements and JSON decoding.

#### Nested values in toString

```cypher
RETURN toString([1, null, 3]) AS xs, toString({age: 7}) AS obj, toString(null) AS absent
```

**Verified · FlowQuery and BaseFrame.** The first two values are the
strings `[1,null,3]` and `{"age":7}`. The last cell stays null.
[Lists inside lists](../../../../tests/gql_property_maps.rs#L366) retain
their positions, including empty and missing lists. [Numeric text](../../../../tests/gql_property_maps.rs#L430)
keeps its spelling. See [Rust helpers and limits](FLOWQUERY-EXPRESSION-PARITY.md#nested-values-in-tostring).

#### Number formatting

```cypher
RETURN toString([toFloat('1e-7'), toFloat('1e-6'),
                 toFloat('1e20'), toFloat('1e21')]) AS text
```

**Verified · FlowQuery and BaseFrame.** Both return the string
`[1e-7,0.000001,100000000000000000000,1e+21]`. The same decimal rules
apply to individual numbers and [indented records](../../../../tests/flowquery_catalog.rs#L98).
Infinity and NaN have names as scalars and become null inside JSON.
See [number formatting and precision](FLOWQUERY-EXPRESSION-PARITY.md#number-formatting).

#### Expression examples

```cypher
WITH '2024-02-29T23:45:06.123Z' AS s
RETURN date(s).dayOfYear, datetime(s).epochMillis, time(s).formatted
```

The local FQ run in UTC gave day **60**, epoch **1709250306123** and
**23:45:06.123Z**. The [Rust example](../../../../tests/base_frame_api.rs#L503)
also shows March 1 in Tokyo for the same instant. BaseFrame uses UTC for
zone-free input and midnight dates. Supply `gql_timestamp()` for a clock
snapshot or a statement argument for a different instant on each run.
[Invalid dates](../../../../tests/base_frame_api.rs#L566) fail on selected rows.

- [JSON round trip](../../../../tests/gql_property_maps.rs#L266) and FQ agree on a nested record with Unicode text, null list entries, compact output and the default three-space indent. [CASE](../../../../tests/gql_property_maps.rs#L332) skips unselected malformed text.
- [rand](../dsl/functions/graph.rs#L119) draws one value in [0, 1) per row. Use `gql_rand_seeded` for a repeatable sequence in the same row order. Each new `gql_rand()` expression chooses its own seed.
- [openCypher scalar examples](../../../../tests/gql_opencypher.rs#L314) cover `toBoolean`, `abs`, `ceil` and `floor`. Unrecognized text yields null. The [typed helpers](../dsl/functions/graph/cypher.rs#L68) preserve integer magnitude and return null on signed minimum overflow. Ceiling and floor produce floats.

#### Time and local time

```cypher
RETURN time('00:15:00+01:00').formatted, time('12:30').hour
```

**Intentional.** [BaseFrame](../../../../tests/gql_opencypher.rs#L2277)
gives **23:15:00.000Z** and **12**. A WHERE comparison with hour 12
keeps `13:30+01:00` and drops `12:30+01:00`. The local
FlowQuery runner rejects bare times, including its own [documented example](../../../../../ref/flowquery/src/parsing/functions/time.ts#L13).
Both engines give **23:15:00.999Z** for `2024-02-29T00:15:00.999+01:00`.

Follow [offsets through WITH](../../../../tests/gql_opencypher.rs#L2044),
[local time in winter and summer](../../../../tests/gql_opencypher.rs#L2104)
and [Polars Time and lists](../../../../tests/gql_opencypher.rs#L2122).
[CASE and coalesce](../../../../tests/gql_opencypher.rs#L2166) skip malformed
times on unused rows. See [clock inputs and precision](FLOWQUERY-EXPRESSION-PARITY.md#time-and-local-time).

#### Signed durations and calendar fractions

```cypher
WITH duration('-P1.5Y') AS span
RETURN span.totalMonths, span.formatted
```

BaseFrame gives **−18** and **`-P1Y6M`**. [FlowQuery](../../../../../ref/flowquery/src/parsing/functions/duration.ts)
accepts signed Map fields but rejects signs in text. BaseFrame can read
its own formatted result, including mixed signs and negative subseconds.

| Input | Local FlowQuery | BaseFrame |
| --- | --- | --- |
| `duration({days:2, hours:-1}).formatted` | `P2DT-1H` | `P2DT-1H` |
| `duration({seconds:-0.25}).formatted` | `PT-1.750S` | `-PT0.250S` |
| `duration('P0.5W').formatted` | `P0.5W` | `P3DT12H` |
| `duration('P0.1Y0.8M').totalMonths` | 2 | 2 |
| `duration('P1.5M').totalMonths` | 1.5 | Error |

**Intentional.** A fractional day uses 24 hours. Years and months must
combine into whole months. [Text and record replay](../../../../tests/gql_opencypher.rs#L2309),
[Map filters](../../../../tests/gql_opencypher.rs#L2374) and [limits](../../../../tests/gql_opencypher.rs#L2400)
cover the [field rules](FLOWQUERY-EXPRESSION-PARITY.md#signed-calendar-durations).

#### Fractional hours and minutes

**Verified totals · Intentional formatting.** FlowQuery preserves decimal
hours and minutes. BaseFrame splits fractions into smaller units to keep
duration fields integral. [ISO text, Maps and records](../../../../tests/gql_opencypher.rs#L2215)
share one calculation.

| Input | Whole seconds in both engines | BaseFrame formatted |
| --- | --- | --- |
| `duration('PT1.5H')` | 5400 | `PT1H30M` |
| `duration('PT1.25M')` | 75 | `PT1M15S` |
| `duration({minutes:1.5})` | 90 | `PT1M30S` |
| `duration('PT1.25H0.5M0.125S')` | 4530 | `PT1H15M30.125S` |

[Precision and overflow checks](../../../../tests/gql_opencypher.rs#L2259)
apply before a duration reaches the result. See [duration fields](FLOWQUERY-EXPRESSION-PARITY.md#temporal-component-maps).

#### Temporal component Maps

**Verified · FlowQuery in UTC.** The [same five calendar helpers](../dsl/functions/graph/temporal.rs#L22)
accept a property Map or a fixed-schema record. [WITH and replay](../../../../tests/gql_opencypher.rs#L1718)
preserve each field's source. UTC and Tokyo show different hours for one epoch.

| Expression | Local FlowQuery | BaseFrame |
| --- | --- | --- |
| `date({year:2024, month:2, day:29}).dayOfYear` | 60 | 60 |
| `datetime({year:2024, month:12, day:25, hour:10, minute:30}).epochMillis` | 1735122600000 | 1735122600000 |
| `duration({days:14, hours:16}).formatted` | `P14DT16H` | `P14DT16H` |
| `date({year:2023, month:2, day:29}).formatted` | `2023-03-01` | Error |
| `duration({nanoseconds:3}).formatted` | `PT0S` | `PT0.000000003S` |

**Intentional.** [Missing fields](../../../../tests/gql_opencypher.rs#L1797)
use defaults, including the UTC year captured at construction. A null input
stays null. [Duration Maps](../../../../tests/gql_opencypher.rs#L1839) retain
nanoseconds. [Invalid dates and overflow](../../../../tests/gql_opencypher.rs#L1879)
fail on [reached branches](../../../../tests/gql_opencypher.rs#L1937).
See [examples and field rules](FLOWQUERY-EXPRESSION-PARITY.md#temporal-component-maps).

#### Value types

**Intentional.** [gql_type("r")](../dsl/functions/graph.rs#L682) reads the
stored type of a bound Link. [gql_value_type](../dsl/functions/graph.rs#L835)
returns `number`, `boolean`, `string`, `array`, `object` or the text `null`.
[Examples](../../../../tests/gql_opencypher.rs#L1977) include calendar and
duration records. A record stays an object even if its fields look like a
Link. An absent field in a loaded column and an explicit null both yield
`null`. [FlowQuery](../../../../../ref/flowquery/src/parsing/functions/type.ts)
can distinguish `undefined`.

#### String functions

**Verified examples.** The [12 C9 string functions](FLOWQUERY-EXPRESSION-PARITY.md#opencypher-string-functions)
have native Rust entry points. The two DSLs differ on the unit of
an offset, which bounds are legal and whether a search string is literal.

| Expression | Local FlowQuery | BaseFrame `cypher` |
| --- | --- | --- |
| `substring('hello', 2)` | `llo` | `llo` |
| `substring('birds', 4, -2)` | `rd` | Error |
| `substring('a😀b', 1, 2)` | `😀` | `😀b` |
| `replace('a.b.c', '.', 'X')` | `XXXXX` | `aXbXc` |

- [C9 substring, left and right](../../../../tests/gql_opencypher.rs#L1254)
  count Unicode scalar values. [Null text](../../../../tests/gql_opencypher.rs#L1296)
  gives null. Only substring accepts zero length.
- [FlowQuery offsets](../../../../../ref/flowquery/src/parsing/functions/substring.ts)
  count UTF-16 units. [Fixed and per-row bounds](../../../../tests/gql_opencypher.rs#L1329)
  now agree for complete characters. **Intentional.** A split surrogate is
  an error in BaseFrame. Polars strings require valid UTF-8.
- [Nested WHEN](../../../../tests/gql_opencypher.rs#L1424) and
  [coalesce](../../../../tests/gql_opencypher.rs#L1452) skip invalid bounds
  on unused branches. Check the selected path and the replayed result together.
- [Case, trim and reversal](../../../../tests/gql_opencypher.rs#L1531) use Polars.
  [Replace and split](../../../../tests/gql_opencypher.rs#L1567) accept literal
  search strings supplied by each row. Keep `gql_replace` for Polars regex.

#### String predicates

```cypher
RETURN [x IN ['abc','a.b','c.',''] WHERE x CONTAINS '.' | x] AS hits
```

**Verified · FlowQuery and BaseFrame.** The result is `['a.b','c.']`.
The dot is literal. All three tests are case-sensitive. An empty search
term matches every string, including empty text. A null operand gives null
even after negation.

| Predicate | [FlowQuery helpers](../dsl/functions/graph.rs#L238) | [Cypher helpers](../dsl/functions/graph/cypher.rs#L342) |
| --- | --- | --- |
| `CONTAINS` | `gql_contains` | `cypher::contains` |
| `STARTS WITH` | `gql_starts_with` | `cypher::starts_with` |
| `ENDS WITH` | `gql_ends_with` | `cypher::ends_with` |

Append `.not()` for the negative forms. With two present operands, a
[non-string](../../../../tests/gql_opencypher.rs#L4949) raises an error in
FlowQuery and gives null in the Cypher helpers. Follow [WHERE and list
scope](../../../../tests/gql_opencypher.rs#L5008) or [search terms and replay](FLOWQUERY-EXPRESSION-PARITY.md#string-predicates).

#### Formatted strings

**Verified examples.** [FlowQuery](../../../../../ref/flowquery/src/parsing/expressions/f_string.ts)
and [gql_format](../dsl/functions/graph.rs#L803) both return `hello 6` for
a greeting containing the sum of 1 through 3. Both preserve escaped braces.
The [native examples](../../../../tests/gql_opencypher.rs#L1638) retain empty
slots for nulls and print the List `[1, 2, null, 3]` as `1,2,,3`.

**Intentional.** [DataFrame templates](FLOWQUERY-EXPRESSION-PARITY.md#formatted-strings)
use `{word}` for a WITH alias and `{}` for an expression passed separately.
[Scope checks](../../../../tests/gql_opencypher.rs#L1682) reject dropped names,
direct aggregates and unformatted records. Text readers are unchanged.

#### Statistical aggregates

```cypher
MATCH (n:Person)
RETURN percentileCont(n.age, 0.4), percentileDisc(n.age, 0.5),
       stDev(n.age), stDevP(n.age)
```

The [C9 Tables 134–137 test](../../../../tests/gql_opencypher.rs#L401) uses
ages 44, null, 13 and 33. The results are **29.0**, **33**, **15.7162…**
(sample) and **12.8323…** (population). The trace retains all four inputs.
Use [Percentile::new](gql_ir.rs#L257) for a fixed fraction from zero to one.
The [grouped test](../../../../tests/gql_opencypher.rs#L422) checks discrete
rank without losing integer precision. Empty groups yield null percentiles
and zero deviation. The ordinary FQ average still has its own null rule.

#### Named Paths

Follow [one pattern](gql_ir.rs#L707) through [MATCH](gql_match.rs#L1779)
and the [Path record](gql_match/path.rs) to [three scalar functions](../dsl/functions/graph.rs#L770-L798).
In the Rust DSL, call `.named_path("p")` on the pattern. Use `gql_var("p")`
to return the whole record. Text readers are unchanged.

| Read | One Node | Walk from alpha to beta and back |
| --- | --- | --- |
| `gql_length("p")` | 0 | 2 |
| `gql_nodes("p")` | alpha | alpha, beta, alpha |
| `gql_relationships("p")` | Empty typed list | Links 3, 4 in one row and 4, 3 in the other |

**Verified.** FQ memorygraph and [BaseFrame](gql_expression/tests.rs#L3713)
kept both walks. [A single Node](gql_expression/tests.rs#L3787) gives one visit.
The [trace](compute/provenance.rs#L217) follows each Link occurrence, including
anonymous hops. Check [comma and MATCH scope](gql_expression/tests.rs#L3827)
and [subqueries and UNWIND](gql_expression/tests.rs#L3893) separately.

**Intentional.** For `p=(a)-[:USES]->(b)<-[:USES]-(a)`, FQ returned null
for the last Link’s `endNode`. BaseFrame keeps beta to alpha as
`startNode` and `endNode`. Stored `source` and `target` remain alpha to beta.
The Path record uses two typed lists. FQ uses an alternating array.

#### Select a Path element

```cypher
MATCH p=(a:Item {name:'alpha'})-[:USES]->(b)<-[:USES]-(a)
WITH nodes(p)[1] AS n, head(relationships(p)) AS e, last(relationships(p)) AS z
RETURN n.name AS via, id(e) AS first, id(z) AS lastid, z.weight AS weight
```

**Verified.** The local FlowQuery runner and [BaseFrame](../../../../tests/base_frame_api.rs#L1456)
keep one row per walk. Both walks visit the same Nodes. The order of the
parallel Links determines the last weight. BaseFrame IDs are strings.

| via | first | lastid | weight |
| --- | --- | --- | ---: |
| beta | 3 | 4 | 4 |
| beta | 4 | 3 | 2 |

[Empty or missing lists](../../../../tests/base_frame_api.rs#L1572) keep
the row and yield a null selection. [UNWIND](#unwind-a-path) emits no
rows for those lists. For [negative indices](../../../../tests/base_frame_api.rs#L1540),
`gql_at` gives null and `cypher::at` counts from the end.
[Text positions](#list-lookup) also preserve the selected Node or Link.

[Filtering, slicing and reversal](../../../../tests/base_frame_api.rs#L1642)
keep the original records. [ORDER BY](../../../../tests/base_frame_api.rs#L1680)
can read a selected Link through its RETURN alias. See the
[DSL and identity rules](FLOWQUERY-EXPRESSION-PARITY.md#selecting-one-path-element).

#### Choose a Node or Link

```cypher
MATCH p=(a:Item {name:'alpha'})-[:USES]->(b)<-[:USES]-(a)
WITH head(relationships(p)) AS x, last(relationships(p)) AS y
WITH CASE WHEN x.weight > 2 THEN x ELSE y END AS e
RETURN id(e) AS id, type(e) AS kind, e.weight AS weight
```

**Verified.** Both the local FlowQuery runner and [BaseFrame](../../../../tests/base_frame_api.rs#L1727)
return Link 4 twice, with type USES and weight 4. BaseFrame keeps the
decision on each returned cell even when ORDER BY moves the row.

| Link order | `x.weight > 2` | Selected Link | `case_path` for `weight` |
| --- | --- | --- | --- |
| 3, 4 | false | y | `[Some(false)]` |
| 4, 3 | true | x | `[Some(true)]` |

With `coalesce(CASE WHEN x.weight > 2 THEN x END, y)`, both walks
still select Link 4. The [nullable choice](../../../../tests/base_frame_api.rs#L1766)
also records which candidates were present. Choosing the first Node
or the middle Node by the same test gives alpha or beta respectively.
See [the DSL and trace](FLOWQUERY-EXPRESSION-PARITY.md#choosing-a-node-or-link).

#### Link endpoints

```cypher
MATCH p=(a:Item {name:'alpha'})-[:USES]->(b)<-[:USES]-(a)
WITH last(relationships(p)) AS e
WITH startNode(e) AS src, endNode(e) AS dst
RETURN src.name, dst.name
```

**Verified · openCypher 9.** Both Links are stored from alpha to beta.
The [return hop](../../../../tests/base_frame_api.rs#L1875) follows one
of them in the opposite direction. The two readings answer different questions.

| Question | Start | End |
| --- | --- | --- |
| Which Nodes does the Link connect in stored order? | `startNode(e)` → alpha | `endNode(e)` → beta |
| Which Nodes did this hop visit in order? | Path field `startNode` → beta | Path field `endNode` → alpha |

[Fixed Links](gql_match/path.rs#L71) use the Nodes joined by MATCH.
[Selected Links](gql_match/path.rs#L173) compare the graph and ID to
recover stored order. [Equal local IDs in different graphs](../../../../tests/base_frame_api.rs#L1928)
remain distinct. A [missing Link](../../../../tests/base_frame_api.rs#L1978)
gives two nulls, even if both Nodes were bound before OPTIONAL.

**Intentional · FlowQuery.** The local runner rejects both function
names. Its [Link records](../../../../../ref/flowquery/src/graph/relationship_match_collector.ts#L51)
carry traversal fields. The native [Rust DSL](FLOWQUERY-EXPRESSION-PARITY.md#reading-link-endpoints)
adds the openCypher functions while keeping the traversal fields.

#### UNWIND a Path

```cypher
MATCH p=(a:Item {name:'alpha'})-[:USES]->(b)<-[:USES]-(a)
WITH relationships(p) AS links
UNWIND links AS e
RETURN id(e) AS id, type(e) AS kind, e.weight AS weight
```

**Verified.** On the same two walks as above, the local FlowQuery runner
and BaseFrame give these results in traversal order. BaseFrame uses string IDs.

| List | First walk | Second walk |
| --- | --- | --- |
| [Node names](../../../../tests/base_frame_api.rs#L1254) | alpha, beta, alpha | alpha, beta, alpha |
| [Link (ID, weight)](../../../../tests/base_frame_api.rs#L1307) | (3, 2), (4, 4) | (4, 4), (3, 2) |

The Node at positions 0 and 2 has the same ID. Its two visits have
different [occurrence indices](compute/provenance.rs#L62). Direct WITH
aliases keep Node and Link operations available. [Range lists](../../../../tests/base_frame_api.rs#L1361)
use the same rule. Empty and missing lists emit no rows. A
[correlated UNWIND](../../../../tests/base_frame_api.rs#L1428) reads the
enclosing Path and returns the three visits in order.

**Intentional.** [Graph operations](gql_match/path.rs#L658) follow the origin
of the list. An [unrelated record](../../../../tests/base_frame_api.rs#L1403)
with a field named `id` stays a record. BaseFrame keys omit internal
fields that FlowQuery exposed. See [scope and replay](FLOWQUERY-EXPRESSION-PARITY.md#path-elements).

#### Bounded Paths

**Verified · zero through two hops.** For
`MATCH p=(a {name:'alpha'})-[r:USES*0..2]->(b)`, FQ memorygraph,
the [live cursor](../path/pattern.rs#L48-L69) and the [replayed Statement](gql_expression/tests.rs#L3930)
returned the same five walks in this order.

| Hops | Nodes in order | Link weights |
| ---: | --- | --- |
| 0 | alpha | [] |
| 1 | alpha, beta | [2] |
| 2 | alpha, beta, gamma | [2, 4] |
| 1 | alpha, beta | [3] |
| 2 | alpha, beta, gamma | [3, 4] |

Follow [matching_range](../dsl/functions/graph.rs#L575) through
[MATCH](gql_match.rs#L1764) to [range.rs](gql_match/range.rs).
Rust uses `0..=2`. Each length has a lazy plan. Source order puts
each walk before its continuations. Only traversed Links count as
[trace evidence](compute/provenance.rs#L200), including when [another
MATCH follows](gql_expression/tests.rs#L4168).

**Intentional.** Read `r` with `gql_var("r")`. It is always a list.
FQ returned null at zero hops, one record at one hop and a list at two.
The stable list type lets Polars apply one expression to every row.

**Scope.** A native Statement can start with a Path containing [several ranges](#multiple-ranges-in-one-path).
[Endpoint conditions](gql_expression/tests.rs#L4058) leave intermediate
Nodes eligible. Check [cycles](gql_expression/tests.rs#L4121),
[graph identity](gql_expression/tests.rs#L4205), [correlated COLLECT](gql_expression/tests.rs#L4241)
and [provider scans](source_tests.rs#L2350). Wide ranges build larger plans.
Virtual definitions and text readers remain separate work.

#### Fixed Links around a range

```cypher
MATCH p=(a)-[f:ENTERS]->(b)-[r:USES*0..2]->(x)-[s:EXITS]->(e)
RETURN length(p), nodes(p), relationships(p)
```

**Verified.** FQ and [BaseFrame replay](gql_expression/tests.rs#L4284)
gave the same five walks in order. The two parallel USES Links have
weights 2 and 3.

| Link weights in the whole Path `p` | Weights in `r` | Length of `p` |
| --- | --- | ---: |
| 1, 5 | [] | 2 |
| 1, 2, 6 | [2] | 3 |
| 1, 2, 4, 7 | [2, 4] | 4 |
| 1, 3, 6 | [3] | 3 |
| 1, 3, 4, 7 | [3, 4] | 4 |

Use [matching_range_between](../dsl/functions/graph.rs#L587) with
`[]` on either side that has no fixed Links. At zero hops `b` and `x`
name the same visit. The [trace](compute/metadata.rs#L551) for `p`
includes both fixed Links. The trace for `r` includes only USES Links.
Check [return walks](gql_expression/tests.rs#L4391), [parallel exits](gql_expression/tests.rs#L4475)
and [provider reads at zero hops](source_tests.rs#L2390).

#### Multiple ranges in one Path

```cypher
MATCH p=(b {name:'beta'})-[r:USES*0..2]->(x)-[s:USES*0..2]->(y)-[t:EXITS]->(e)
RETURN x.name, length(p), relationships(p)
```

**Intentional.** On the [same graph](gql_expression/tests.rs#L4269),
BaseFrame returns [11 rows on replay](gql_expression/tests.rs#L4504).
FQ returned 9. Consider the walk with Link weights 2, 4, 7.
The location of `x` changes which Links belong to each list.

| Junction `x` | Weights in `r` | Weights in `s` | Observed in |
| --- | --- | --- | --- |
| beta | [] | [2, 4] | Both |
| gamma | [2] | [4] | Both |
| delta | [2, 4] | [] | BaseFrame |

FQ also omitted the delta split for weights 3, 4, 7. BaseFrame keeps
both because zero is an allowed length for `s`. With a single `USES*0..1`
from beta, FQ skipped the empty walk. BaseFrame includes it.

**Verified.** From beta, `USES*1..2` followed by `EXITS*1..2` gave the
same [four walks](gql_expression/tests.rs#L4596) in both engines.

Start with [matching_ranges](../dsl/functions/graph.rs#L621).
Each [segment](gql_ir.rs#L133) uses `.hops(0..=2)` for a Link list
or `.fixed()` for a single Link. Check [MATCH boundaries](gql_expression/tests.rs#L4632),
[a fixed Link between ranges](gql_expression/tests.rs#L4683) and
[exact bounds](gql_expression/tests.rs#L4740). Text readers remain unchanged.

#### Unbounded Paths

```cypher
MATCH p=(b {name:'beta'})-[r:USES*1..]->(x)
RETURN x.name, length(p), [link IN relationships(p) | link.w]
```

**Verified.** FQ and [BaseFrame](gql_expression/tests.rs#L5166) returned
the Link weights `[2]`, `[2,4]`, `[3]`, `[3,4]` in order. With `*0..`
both also returned the starting Node with an empty Link list first.

Use [matching_range](../dsl/functions/graph.rs#L575) with `1..` or
use `.hops(1..)` within a longer Path. The minimum is inclusive.
A Node may recur. A Link can occur only once in the same MATCH.

| Check | Result |
| --- | --- |
| [Cycle with an exit](gql_expression/tests.rs#L5097) | Starting at a with minimum 2, [the live cursor](../path/tests.rs#L441) and replay both give a→b→a, a→b→c and a→b→c→d. |
| [Long chain](gql_expression/tests.rs#L5199) | A minimum of 256 found the destination at hop 260. |
| [Return walk](gql_expression/tests.rs#L5230) | Reversing direction still requires a different Link. A later MATCH can use either Link again. |
| [OPTIONAL](gql_expression/tests.rs#L5281) | With no eligible Link, `0..` can stay at the starting Node and `1..` misses. |
| [Graph identity](gql_expression/tests.rs#L5338) | The graph and effective type distinguish reused local Link IDs. |
| [Provider reads](source_tests.rs#L2450) | One scan per source keeps intermediate Nodes available. |

[BaseFrame](gql_match/unbounded.rs) supplies identities and permitted steps.
The [DataFrame traversal](../../dataframe/trails.rs) keeps the order of
those steps. [Replay](../../dataframe/row_functions.rs#L268) restores the
operation and the [trace](compute/provenance.rs#L217) follows each Link.

**Scope.** The Rust DSL has no preset hop ceiling. All qualifying walks
are materialized before a downstream LIMIT. Dense graphs can produce
many walks. Text readers and virtual definitions remain separate work.

#### Shortest Paths

```cypher
MATCH p = allShortestPaths(
  (a:Person {name:'Martin Sheen'})-[*]-(b:Person {name:'Michael Douglas'})
)
RETURN [n IN nodes(p) | n.name] AS route
```

**C9 p. 67, Tables 53–54.** Follow the [public Rust example](../../../../tests/base_frame_api.rs#L348).
Each film is the stored target of both Links. The second hop is a reverse walk.

| Operation | Destination from Martin Sheen | Two-hop routes through |
| --- | --- | --- |
| [shortest_path](../dsl/functions/graph.rs#L636) | Oliver Stone, at most 15 hops | Wall Street |
| [all_shortest_paths](../dsl/functions/graph.rs#L646) | Michael Douglas, open range | Wall Street and The American President |

The Rust DSL selects by Link count for each [pair of Nodes](gql_expression/tests.rs#L5692),
including their [graph namespaces](gql_expression/tests.rs#L5768).
On ties the single result follows discovery order. [Parallel Links](gql_expression/tests.rs#L5660)
can give different Paths with identical Node lists. In BaseFrame, `0..` allows
a zero-hop answer. With `1..` a return to the start needs a nonempty cycle.

**WHERE matters.** In the [predicate example](gql_expression/tests.rs#L5711)
a direct Link wins. Add `WHERE length(p) > 1` to MATCH and a two-hop
route wins instead. Move that test after WITH and no row survives.
[OPTIONAL](gql_expression/tests.rs#L5740) preserves the input if no route qualifies.

**Scope.** One Link pattern, Rust DSL only. No corresponding shortest
operation was found in the local FQ source. [Breadth-first search](../../dataframe/trails.rs#L249)
handles ordinary searches. Check it against [exhaustive traversal](../../dataframe/trails.rs#L356)
and [saved-plan replay](../../dataframe/row_functions.rs#L279).
A predicate on the Path or its Link list, or a minimum above one hop,
can require examining every eligible trail. Use a hop ceiling on dense graphs.

#### OPTIONAL Paths

```cypher
MATCH (a)
OPTIONAL MATCH p=(a)-[r:USES*0..2]->(b)
WHERE b.name = 'gamma'
RETURN a.name, b.name, length(p), nodes(p), relationships(p)
```

**Intentional.** On the [same graph](gql_expression/tests.rs#L4269),
FQ returned the three successful matches. [BaseFrame replay](gql_expression/tests.rs#L4780)
also kept one row for each of the three starting Nodes without a match.

| Start | End | Length | Nodes visited | Link weights |
| --- | --- | ---: | --- | --- |
| alpha, delta or end | null | null | null | null |
| beta | gamma | 1 | beta, gamma | [2] |
| beta | gamma | 1 | beta, gamma | [3] |
| gamma | gamma | 0 | gamma | [] |

A missing Path gives null for all three functions under
[openCypher 9](../../../../../ref/gql/openCypher9.pdf) pp. 142, 164 and 166.
FQ gave 0 and two empty lists for a null input. A zero-hop match visits
one Node and binds `r` to an empty list in BaseFrame.

Follow [optional_path](gql_ir.rs#L692) through the [whole pattern](gql_match.rs#L2174)
to the [input row](gql_match/path.rs#L672). An attached WHERE tests each
candidate. If none pass, all fresh bindings become null together.
A [WHERE after WITH](gql_expression/tests.rs#L4927) filters completed rows.

The Rust DSL supports one named Path after an ungrouped MATCH.
Check [fixed chains](gql_expression/tests.rs#L4865), [graph identity](gql_expression/tests.rs#L4977),
[multiple ranges](gql_expression/tests.rs#L5010), [single Nodes](gql_expression/tests.rs#L5059)
and [provider reads](source_tests.rs#L2420). Text readers remain unchanged.

#### Graph entity functions

**Verified · parallel Links.** In FQ [memorygraph](../../../../../ref/flowquery/tests/graph/memorygraph.test.ts),
two USES Links from
Node 1 to Node 2 returned distinct IDs 3 and 4, both with type USES.
The [native query](gql_expression/tests.rs#L3391) keeps both through
WHERE, WITH, RETURN and saved-plan replay. Node 1 has labels
`["Item", "Token"]`. A [live WHERE](source_tests.rs#L2279) can also
filter a Node by ID and label.

| [Rust DSL](../dsl/functions/graph.rs#L667-L697) | BaseFrame decision |
| --- | --- |
| `gql_id("r")`, `gql_element_id("r")` | Both return the stored string ID. FQ returned numeric 3 and text `"3"` respectively. An ID alone does not identify an entity across graphs. |
| `gql_labels("n")` | Use the first non-null label column in the order `_labels`, `_label`, `labels`, `label`. An empty list wins. An unlabeled Node returns an empty list. |
| [`gql_start_node("r")`, `gql_end_node("r")`](../dsl/functions/graph.rs#L750-L757) | [Stored source and target Nodes](#link-endpoints) of a single Link. |
| `gql_type("r")` | Read the stored Link type from `_type`, falling back to `kind`. An untyped Link returns null. |
| `gql_properties("n")`, `gql_properties("r")` | Return a typed record of user fields. Read a named field with `gql_field`. The [field rule](gql_ir/entity.rs#L52) also governs [property replacement](write_set/apply.rs#L706). |
| `gql_keys("n")`, `cypher::keys("r")` | List [present property names](#entity-keys) in schema order. |

**Follow one comparison.** Two Links each have weight 7. Their target Nodes
set thresholds of 5 and 9. Compare `edge.weight >= item.threshold` after
WITH binds `properties(r)` as edge and `properties(b)` as item.
FQ returned 1 and 0. [BaseFrame](gql_expression/tests.rs#L3675) returns
true and false. Each result traces to the two contributing records.
A [live WHERE](source_tests.rs#L2309) can compare fields across bindings too.

**Record shape.** [FQ](../../../../../ref/flowquery/src/parsing/functions/properties.ts)
and [BaseFrame](gql_expression/tests.rs#L3578) returned name, score and enabled
for the Node and weight for the Link. BaseFrame reserves ID, underscore
columns, Node labels and Link endpoints and type. A [present entity](gql_expression/tests.rs#L3642)
with no property columns returns an empty record. A missing OPTIONAL
binding returns null, as does a field on a [null input](source_where.rs#L717)
in a live WHERE. A flat Frame keeps nullable fields across rows.
FQ memorygraph can preserve the exact set of keys per entity.

##### Reserved names and sparse properties

**Intentional.** In the local FQ memorygraph, alpha had user properties
`id: "user-a"` and `labels: "user-label"` alongside graph ID 1 and label
Item. Both user fields appeared in `properties(a)`. Beta had only `name`.
A BaseFrame [flat record](gql_expression/tests.rs#L3616) reserves `id`
and label columns for the graph. A second user ID needs its own field
such as `external_id`. This keeps identity unambiguous for a Path.

In [the sparse example](gql_expression/tests.rs#L3642), beta's
`nickname` is null inside a present record. A missing OPTIONAL binding
has a null record. A flat schema alone cannot recover the difference
between a missing key and an explicitly null field.

**Follow a Token into Oculus.** In the [handoff test](../../../../tests/oculus_frames.rs#L146),
GQL reads `tag` from each Token. `Plan::from_base` carries the result into
MetaFrame. Its [Feature judgment](../feature/judgment.rs#L139) tests `is_noun`
under a taxonomy. [One-row Preview](../../../../tests/oculus_frames.rs#L177-L179)
sees only the proper noun. [Full Fit](../../../../tests/oculus_frames.rs#L181-L193)
answers all three questions and replays the resulting Path.

| Judgment | Question | Full Fit |
| --- | --- | --- |
| Universal | Are all Tokens nouns? | No. The verb is a counterexample. |
| Particular | Is any Token a noun? | Yes. The proper noun qualifies. |
| Singular | Is this Token a noun? | True for the proper noun, false for the verb, unknown for the missing tag. |

**Intentional · missing Link.** FQ [type](../../../../../ref/flowquery/src/parsing/functions/type.ts)
returns the string `"null"` for null. A [miss in OPTIONAL](gql_expression/tests.rs#L3484)
returns a null cell so that IS NULL works. A LOAD record with an `id`
field cannot stand in for a graph binding. The [DSL helpers](../dsl/functions/graph.rs#L667-L697)
take graph variable names. Text readers are unchanged.

**Reading path.** Follow the [binding check](gql_ir/entity.rs#L181)
through [MATCH](gql_match.rs#L1000) to the [column origin](compute/metadata.rs#L280).
The [scope test](gql_expression/tests.rs#L3537) distinguishes `gql_labels("n")`
from the literal property read `gql_col("n", "labels")`.

#### Entity keys

**Verified.** [Node and Link keys](../../../../tests/gql_opencypher.rs#L841)
work in projections and [live WHERE](source_tests.rs#L2309).
A score of zero keeps its key. A null score drops it. A [bare Node](../../../../tests/gql_opencypher.rs#L919)
returns `[]`. A missing OPTIONAL Link returns null.

**Intentional.** The local FQ memorygraph exposed `id`, `_graph` and other
internal fields through `keys(n)`. BaseFrame uses the same
[public fields](gql_ir/entity.rs#L216) as `keys(properties(n))`, including
[after WITH](../../../../tests/gql_opencypher.rs#L895). A [checked Map](../../dataframe/property_map.rs#L146)
retains explicitly assigned keys even if their values are null.

#### Conditional evaluation

**Verified · simple CASE.** [cypher::case](../dsl/functions/graph/cypher.rs#L220)
compares a value with each candidate. The [eye color query](../../../../tests/gql_opencypher.rs#L1003)
gives 2, 1, 3, 2, 1 as in C9 Table 21. The local FQ parser requires a
predicate after CASE and rejects the simple form. For a null age, compare
the two [age queries](../../../../tests/gql_opencypher.rs#L1047) in C9 Tables 23 and 24.

| Query for a null age | Result |
| --- | --- |
| `CASE n.age WHEN n.age IS NULL THEN -1 ELSE n.age - 10 END` | null |
| `CASE WHEN n.age IS NULL THEN -1 ELSE n.age - 10 END` | −1 |

Use [gql_case](../dsl/functions/graph.rs#L178) for the second query. The
[DSL examples](FLOWQUERY-EXPRESSION-PARITY.md#simple-case) share one branch trace format.

Run each expression separately on two rows
`[{x:7, s:'bad'}, {x:null, s:'8'}]`. The comparison used FQ UNWIND and
the [native JSON binding](gql_expression/tests.rs#L3293) with row variable `r`.

| Projection | FlowQuery | BaseFrame |
| --- | --- | --- |
| `coalesce(r.x, toInteger(r.s))` | 7, 8 | 7, 8 |
| `CASE WHEN r.x IS NOT NULL THEN r.x ELSE toInteger(r.s) END` | 7, 8 | 7, 8 |
| `toInteger(r.s)` | Conversion error | Conversion error |
| `coalesce(r.x, 'unknown')` | 7, `'unknown'` | `'7'`, `'unknown'` |
| `CASE WHEN r.x IS NULL THEN 'unknown' ELSE r.x END` | 7, `'unknown'` | `'7'`, `'unknown'` |
| `coalesce(r.x, 0) + 1` | 8, 1 | 8, 1 |

**Verified · strict conversions.** As in FQ [coalesce](../../../../../ref/flowquery/src/parsing/functions/coalesce.ts)
and [CASE](../../../../../ref/flowquery/src/parsing/logic/case.ts), the first
row keeps 7. Removing that 7 makes the bad conversion fail. The
[BaseFrame rule](gql_expression.rs#L419) protects strict casts in unused
branches. [Tests](gql_expression/tests.rs#L3293) cover later conditions,
branch traces and saved plans. [List tests](gql_expression/tests.rs#L3353)
separate the row choice from each element's choice. Other operations
that can fail still need individual checks.

**Intentional · mixed types.** [One Polars column](../../../../tests/gql_opencypher.rs#L1081)
has one result type. For text display, use `coalesce(toString(r.x), 'unknown')`.
Keep a numeric fallback or null when the next operation is arithmetic.

#### Numeric conversions

**Verified · FlowQuery and BaseFrame.** The three catalog examples give
16, 3.0 and 15. Uppercase prefixes work too.

```cypher
RETURN toInteger('0x10') AS hex, toFloat('0b11') AS binary,
       toInteger('0o17') AS octal
```

**Intentional difference.** FlowQuery returns infinity for `toInteger('1e400')`.
BaseFrame preserves infinity in `toFloat` and rejects it in `toInteger`,
which must return an Int64. A stored integer keeps all its digits.
[Numeric text](FLOWQUERY-EXPRESSION-PARITY.md#flowquery-numeric-text)
passes through Float64 and can round before conversion to Int64.

**Verified · C9 Tables 118 and 119.** [to_integer and to_float](../dsl/functions/graph/cypher.rs#L261)
accept numbers and text. [Failed parsing](../../../../tests/gql_opencypher.rs#L1129)
returns null. The existing FQ helpers still raise an error on malformed
text. [Inside a list](../../../../tests/gql_opencypher.rs#L1191), the inputs
`['2', '2.9', 'foo']` yield `[2, 2, null]` for integer conversion.
See the [conversion rules](FLOWQUERY-EXPRESSION-PARITY.md#opencypher-numeric-conversions)
for precision and input types.

#### Nested list scope

[Two nested lists](gql_expression/tests.rs#L1791) distinguish an inner
variable from a reference to the enclosing one. The local FQ Runner and
BaseFrame agreed on both results.

```cypher
RETURN [x IN [1,2] | [x IN [1,2] | x]] AS shadowed,
       [x IN [1,2] | [y IN [1,2] | x]] AS repeated
```

`shadowed` gives `[[1,2],[1,2]]` and `repeated` gives `[[1,1],[2,2]]`.
Both also agreed for three levels with `100*x + 10*y + z` and for
[a sum reading the outer row](gql_expression/tests.rs#L1851). For score 2,
the sums change from `[29,25]` to `[31,26]` when the offset goes from 0 to 1.
[An escaped element](gql_expression/tests.rs#L1880) fails even on an empty list.

#### Splitting text

```cypher
RETURN split('oak') AS letters, split('a..b.', '.') AS fields,
       split('a🌱b🌱', '🌱') AS plants
```

**Verified · FlowQuery and BaseFrame.** The results are `["o","a","k"]`,
`["a","","b",""]` and `["a","b",""]`. The separator is literal.
Use [gql_split(text, None)](../dsl/functions/graph.rs#L333) to omit it.
With present text, a null separator raises an error in FlowQuery and
returns null in [openCypher](../dsl/functions/graph/cypher.rs#L337).

**Intentional difference.** With an empty or omitted separator, BaseFrame
keeps `🌱` as one Unicode scalar. FlowQuery splits it into two UTF-16
units. [Split and join](../../../../tests/gql_opencypher.rs#L3290) recover
the original UTF-8 text. See [separator rules](FLOWQUERY-EXPRESSION-PARITY.md#splitting-text).

**Source filters.** For `WHERE n.id IN split('a,b,a', ',')`, the
[planner](source_where.rs#L362) can ask the source for just `a` and `b`.
A row-dependent separator keeps the test local. Polars checks the result
in both cases.

#### Joining list elements

```cypher
RETURN join([1, null, 2], '|') AS numbers,
       join([true, false]) AS flags,
       join([[1, 2], [], [3]], '|') AS nested
```

**Verified · FlowQuery and BaseFrame.** The results are `"1||2"`,
`"truefalse"` and `"1,2||3"`. Null elements keep their positions.
The supplied separator applies only to the outer list.

Use [gql_join(items, None)](../dsl/functions/graph.rs#L482) to omit the
separator. A null separator fails for a present list. A missing list
returns null. The [tests](../../../../tests/gql_opencypher.rs#L3145)
trace the list and separator and replay the saved plan.
See [nested values and records](FLOWQUERY-EXPRESSION-PARITY.md#joining-list-elements).

#### List positions

```cypher
UNWIND [null, [], [null], [null, 2, null], [1, null, 3]] AS xs
RETURN head(xs) AS first, last(xs) AS ending, tail(xs) AS rest, size(xs) AS n
```

**Verified · FlowQuery and BaseFrame.** Each function reads positions,
including those occupied by nulls.

| `xs` | `first` | `ending` | `rest` | `n` |
| --- | --- | --- | --- | ---: |
| `null` | null | null | `null` | null |
| `[]` | null | null | `[]` | 0 |
| `[null]` | null | null | `[]` | 1 |
| `[null, 2, null]` | null | null | `[2, null]` | 3 |
| `[1, null, 3]` | 1 | 3 | `[null, 3]` | 3 |

The [four Rust helpers](../dsl/functions/graph.rs#L504-L519) also accept
a null literal or a column containing only nulls. [Path selections](../../../../tests/base_frame_api.rs#L1456)
retain their Node or Link identity. See [nested lists and replay](FLOWQUERY-EXPRESSION-PARITY.md#list-positions).

#### Range endpoints

**Verified · FlowQuery and BaseFrame.** [Range](../dsl/functions/graph.rs#L274)
advances by one. The upper bound appears only if a step lands on it.

| Expression | Result |
| --- | --- |
| `range(1.5, 3.7)` | `[1.5, 2.5, 3.5]` |
| `range(3, 1)` | `[]` |
| `range(null, '3')` | `null` |
| `range('1', 3)` | Endpoint type error |
| `range(null, toInteger('bad'))` | Conversion error |
| `CASE WHEN true THEN [1] ELSE range('1', 3) END` | `[1]` |

Both endpoint expressions run before the null check. [Branch selection](../../../../tests/gql_opencypher.rs#L3763)
can skip the whole call. See [range evaluation and replay](FLOWQUERY-EXPRESSION-PARITY.md#range-endpoints)
and [openCypher integer steps](#opencypher-9-lists-and-maps).

#### List lookup

```cypher
WITH [10, 20] AS xs
RETURN xs['1'] AS hit, coalesce(xs['01'], 99) AS miss, coalesce(xs[true], 99) AS flag
```

**Verified · FlowQuery and BaseFrame.** The row is `20, 99, 99`.
[gql_at](../dsl/functions/graph.rs#L301) accepts a whole numeric position
or its decimal spelling. Position 1 can be written as `1.0` or `'1'`.
The text `'1.0'` misses. A missing list skips the index expression.
An empty list evaluates it, so `xs[toInteger('bad')]` still fails for `[]`.

On the [two walks](#select-a-path-element), [text indices](../../../../tests/base_frame_api.rs#L1510)
select Node `b` at `'1'` and the two different Links at `'0'`.
See [positions, missing keys and JavaScript properties](FLOWQUERY-EXPRESSION-PARITY.md#list-lookup).

#### List slices

```cypher
WITH [10,20,30,40] AS xs
RETURN xs[1:0] AS numeric, xs[1:'0'] AS text, xs[-2.8:4.9] AS tail
```

**Verified · FlowQuery and BaseFrame.** The three lists are
`[20,30,40]`, `[]` and `[30,40]`. Numeric zero omits the end. Text
`'0'` supplies an exclusive end of zero. Fractional bounds truncate
toward zero before negative positions count back from the end.

[Fixed and per-row slices](../dsl/functions/graph.rs#L308-L326) share
the same rules. [Path slices](../../../../tests/base_frame_api.rs#L1613)
retain the selected Nodes and Links. BaseFrame keeps a missing list null.
FlowQuery raises an error there. See [bound conversions and exceptions](FLOWQUERY-EXPRESSION-PARITY.md#list-slices).

#### Lists and property Maps

**Follow one lookup.** Start at [gql_map_get](../dsl/functions/graph.rs#L385)
and follow it to [ExprMap](../../dataframe/expressions/map.rs) and the
[Series methods](../../dataframe/namespaces/map.rs). Both read the same
[checked entries](../../dataframe/property_map.rs). A key with a null value
and an absent key both return null. Only the first passes `contains_key`.
A missing Map returns null for both operations.

| Operation | Verified examples | Boundary |
| --- | --- | --- |
| [List functions](gql_expression/tests.rs#L301-L392) | After splitting, `[one, two, three]` has size 3, head `one` and last `three`. Joining its tail with `/` gives `two/three`. | FQ and BaseFrame reject `size('birds')`. Empty text, empty lists and null lists have different results. |
| [Range](gql_expression/tests.rs#L1343-L1420) and [slice](gql_expression/tests.rs#L3207-L3290) | `range(1.5, 3.7)` gives `[1.5, 2.5, 3.5]`. On `[1,2,3,4]`, `xs[1:i]` gives `[2]` at −2 and `[2,3,4]` at zero or null. | [gql_slice_expr](../dsl/functions/graph.rs#L314) translates FQ's exclusive end into a [DataFrame length](../../dataframe/expressions/list.rs#L220). |
| [Map keys](../../../../tests/gql_property_maps.rs#L103-L156) | A null value retains its key. An empty Map has no keys. A missing Map has a null key list. | [to_map](../../dataframe/expressions/list.rs#L243) requires unique, non-null string keys and a common value type. Polars 0.55.2 stores a list of entries. |

#### openCypher 9 lists and Maps

Use [graph::cypher](../dsl/functions/graph/cypher.rs) in the Rust DSL for
the openCypher 9 rules below. Use `string_size` to count characters and
`list_size` to count elements. Existing FlowQuery helpers keep their behavior.
Both use the same query forms and row bindings. The text readers are unchanged.

| Case | openCypher 9 | Existing FlowQuery helper |
| --- | --- | --- |
| [Negative index](../../../../tests/gql_opencypher.rs#L122) on `range(0, 10)` | `cypher::at` at −3 returns 8. | `gql_at` returns null. |
| [Exclusive slice end](../../../../tests/gql_opencypher.rs#L168) | `cypher::slice` ending at 0 gives an empty list. A null bound gives null. | [FlowQuery slices](#list-slices) treat numeric zero and null as omitted ends. |
| [Membership](../../../../tests/gql_opencypher.rs#L48) | `cypher::in_list` passes all eight cases on C9 p. 23. `2 IN [1, null, 3]` returns null. `2 IN [1, 2, null]` returns true. | `gql_in` treats null as equal to null. |
| [Range](../../../../tests/gql_opencypher.rs#L219) | `cypher::range` takes integer bounds and an optional signed integer step. C9 table 142 gives `[2,5,8,11,14,17]` for `range(2,18,3)`. | `gql_range` accepts floating endpoints and advances by one. |

**Reading path.** Follow [IN](../dsl/functions/graph/cypher.rs#L181) from
element equality through [three-valued any](../../dataframe/expressions/list.rs#L41)
to [WHERE](../../../../tests/gql_opencypher.rs#L76). Only true passes.
[Predicates](../../../../tests/gql_opencypher.rs#L85) and list reversal
operate inside each row. Follow [Map keys](../../../../tests/gql_opencypher.rs#L257)
or [entity keys](#entity-keys) for the input rules and saved-plan checks.

#### Equality and membership

**Verified.** [Mixed comparisons](../../../../tests/gql_opencypher.rs#L751)
keep the original operand types. Use [in_list](../dsl/functions/graph/cypher.rs#L181)
for a list column and [in_values](../dsl/functions/graph/cypher.rs#L187)
for alternatives with different types. A Polars list column still has one element type.

| Predicate | Local FlowQuery | BaseFrame `cypher` |
| --- | --- | --- |
| `1 IN ['1']` | 0 | false |
| `true IN [1]` | 0 | false |
| `1 IN [1.0]` | 1 | true |
| `'1' IN [1, null]` | 0 | null |

[Equality](../../dataframe/row_functions/equality.rs#L62) preserves integer
precision beyond 2⁵³. [Lists](../../../../tests/gql_opencypher.rs#L804)
compare by position, [Maps](../../../../tests/gql_opencypher.rs#L950) by key
and [records](../../../../tests/gql_opencypher.rs#L980) by field. See
[DSL examples and reference cases](FLOWQUERY-EXPRESSION-PARITY.md#equality-and-membership).

#### Entity equality

```cypher
MATCH p=(a:Item {name:'alpha'})-[r:USES]->(b)
MATCH q=(b)<-[s:USES]-(a)
RETURN id(r) AS x, id(s) AS y, r = s AS same
```

The second MATCH can use the same Link again. Two parallel Links
give four pairs. Each return hop runs opposite to the first hop.

| x | y | Local FlowQuery | BaseFrame |
| --- | --- | --- | --- |
| 3 | 3 | 0 | true |
| 3 | 4 | 0 | false |
| 4 | 3 | 0 | false |
| 4 | 4 | 0 | true |

**Intentional.** FlowQuery [compares the record fields](../../../../../ref/flowquery/src/parsing/expressions/operator.ts#L3).
Reversing the walk changes the traversal fields. BaseFrame [recognizes the Link](../../../../tests/base_frame_api.rs#L2085)
and retains both directions in the trace. The same local ID can still
denote [different entities](../../../../tests/base_frame_api.rs#L2213)
in different graphs or under different Link types.

Use [`gql_same_entity("r", "s")`](../dsl/functions/graph.rs#L742) for
aliases. [Selected entities, IN and CASE](FLOWQUERY-EXPRESSION-PARITY.md#entity-equality)
use the same identity rule. Ordinary records still compare by field.

#### Path equality

```cypher
MATCH p=(a:Item {name:'alpha'})-[r:USES]->(b)
MATCH q=(b)<-[s:USES]-(a)
RETURN p = q AS path, nodes(p) = nodes(q) AS visits,
       relationships(p) = relationships(q) AS links
```

**Verified · BaseFrame.** Compare [both ordered lists](gql_match/path.rs#L221).
One Link can belong to two different Paths. On a return trip to alpha,
the same Node visits can also occur with the parallel Links in either order.

| Compare | Same visits | Same Links in order | Same Path |
| --- | --- | --- | --- |
| Repeat alpha → beta on Link 3 | true | true | true |
| Traverse Link 3 from beta to alpha | false | true | false |
| Use Link 4 instead of Link 3 from alpha to beta | true | false | false |
| Walk alpha → beta → alpha on 3, 4 and on 4, 3 | true | false | false |

**Intentional · FlowQuery.** With the same aliases `a` and `b`, the
local runner gave false for Link-list equality even when both hops used
Link 3. It also gave false for a repeated forward Path. The second
Link record had a null `endNode`. With fresh Node aliases the forward
comparison agreed. BaseFrame keeps [the two traversals](../../../../tests/base_frame_api.rs#L2328)
in the trace and uses graph identity for each comparison.

A [zero-hop Path](../../../../tests/base_frame_api.rs#L2411) still has a
Node. A [missing Path](../../../../tests/base_frame_api.rs#L2445) gives
null even when compared to itself. See [Rust examples and limits](FLOWQUERY-EXPRESSION-PARITY.md#path-equality).

#### DISTINCT on graph values

Two parallel USES Links connect alpha to beta. The return trip can
take Link 3 out and 4 back, or 4 out and 3 back.

```cypher
MATCH p=(a:Item {name:'alpha'})-[:USES]->(b)<-[:USES]-(a)
UNWIND relationships(p) AS e
RETURN count(e) AS visits, count(DISTINCT e) AS links,
       collect(DISTINCT e) AS edges
```

| Result | BaseFrame | Local FlowQuery |
| --- | --- | --- |
| Visits | 4 | 4 |
| Distinct Links | 2 | 4 |
| Collected records, shown by ID | 3, 4 | 3, 4, 4, 3 |
| Group by e and count visits | 2 per Link | 1 per traversal record |

**Intentional.** FlowQuery compares serialized records. A reverse visit
changes the endpoints in the record. BaseFrame uses [graph identity](#entity-equality)
and keeps the first full record per Link. The [trace](../../../../tests/base_frame_api.rs#L2521)
retains all four visits. [WITH and RETURN DISTINCT](../../../../tests/base_frame_api.rs#L2709)
agree with the reducers on the two Links.

[Whole Paths and their lists](../../../../tests/base_frame_api.rs#L2628)
also use the ordering rules from [Path equality](#path-equality).
See [Rust examples and nulls](FLOWQUERY-EXPRESSION-PARITY.md#distinct-on-graph-values).

#### Collected Paths

The first UNWIND repeats each Path once per Link. The second unfolds the
collection so we can read each route again.

```cypher
MATCH p=(a:Item {name:'alpha'})-[:USES]->(b)<-[:USES]-(a)
UNWIND relationships(p) AS e
WITH collect(DISTINCT p) AS paths
UNWIND paths AS route
RETURN length(route) AS hops, id(head(nodes(route))) AS src,
       id(head(relationships(route))) AS first,
       id(last(relationships(route))) AS last
```

**Verified · FlowQuery and BaseFrame.** Every route starts at alpha and
has two hops. The parallel Links distinguish the two return trips.

| Collection | Routes | Link IDs in traversal order |
| --- | ---: | --- |
| `collect(p)` | 4 | (3, 4), (3, 4), (4, 3), (4, 3) |
| `collect(DISTINCT p)` | 2 | (3, 4), (4, 3) |

[UNWIND the Links again](../../../../tests/base_frame_api.rs#L2865)
to read weights 2, 4, 4, 2. The trace keeps both positions and all four
original inputs. See [Rust examples, grouping and local Paths](FLOWQUERY-EXPRESSION-PARITY.md#collected-paths).

**Intentional · Local Paths.** [Pattern comprehensions](#pattern-comprehensions)
and correlated COLLECT can both [project whole Paths](../../../../tests/base_frame_api.rs#L3053)
for use in the next clause. The local FQ run returned the Paths with
`RETURN COLLECT { … }` but lost them with `WITH COLLECT { … }`.

#### Project from a list of Paths

Continue the [two return trips](#collected-paths) at
`WITH collect(DISTINCT p) AS paths`.

```cypher
WITH [route IN paths | head(relationships(route))] AS edges
UNWIND edges AS e
RETURN id(e) AS id, e.weight AS weight
```

**Verified · FlowQuery and BaseFrame.** The projection selects one Link
per route. [UNWIND](../../../../tests/base_frame_api.rs#L3114) gives Link 3
with weight 2, then Link 4 with weight 4. Selecting both Links on each
route gives IDs 3, 4, 4, 3.

A [nested projection](../../../../tests/base_frame_api.rs#L3188) can read the
outer Path while visiting its Nodes. Taking the first Link at each visit
gives 3, 3, 3, 4, 4, 4. See [Rust helpers and identity checks](FLOWQUERY-EXPRESSION-PARITY.md#project-from-a-list-of-paths).

#### Entity fields in comprehensions

Keep the [two return trips](#collected-paths) in one row and read the
first Link of each Path.

```cypher
RETURN [p IN paths | id(head(relationships(p)))] AS ids,
       [p IN paths | type(head(relationships(p)))] AS kinds,
       [p IN paths | head(relationships(p)).weight] AS weights
```

| Result | Local FlowQuery | [BaseFrame](../../../../tests/base_frame_api.rs#L3273) |
| --- | --- | --- |
| ids | `[3, 4]` | `["3", "4"]` |
| kinds | `["USES", "USES"]` | `["USES", "USES"]` |
| weights | `[2, 4]` | `[2, 4]` |

**Intentional.** BaseFrame keeps string IDs. Both engines give string
IDs for `elementId`. BaseFrame [keys](#entity-keys) expose only `weight`
on each Link. FlowQuery also returned metadata and traversal fields.

[Filter inside each route](../../../../tests/base_frame_api.rs#L3338)
for weights above 2. Both routes keep Link 4. See [Rust helpers and nulls](FLOWQUERY-EXPRESSION-PARITY.md#entity-fields-in-comprehensions).

#### Endpoints in comprehensions

Take the last Link of each [return trip](#collected-paths). Both trips
come back from beta to alpha.

```cypher
RETURN [p IN paths | startNode(last(relationships(p))).name] AS sources,
       [p IN paths | endNode(last(relationships(p))).name] AS targets
```

**Verified · openCypher 9.** The [stored endpoints](#link-endpoints)
are alpha and beta on both Links. The [first hop](../../../../tests/base_frame_api.rs#L3547)
starts at the stored source. The return hop starts at the stored target.
The local FlowQuery runner rejects both function names.

[Projected Nodes](../../../../tests/base_frame_api.rs#L3499) retain their
identity through UNWIND and grouping. Four source visits give one distinct
Node. See [Rust expressions and nulls](FLOWQUERY-EXPRESSION-PARITY.md#endpoints-in-comprehensions).

#### Filtered list comprehensions

```cypher
RETURN [x IN ['1','bad','3'] WHERE x <> 'bad' | toInteger(x)] AS values
```

**Verified · FlowQuery and BaseFrame.** The result is **[1, 3]**.
[WHERE runs before projection](../../../../tests/gql_opencypher.rs#L4730).
Let `'bad'` through and the conversion fails. Reject every element and
the result is an empty list, even with a failing constant projection.

| Source | `gql_comprehension` | `gql_filter` then `gql_map` |
| --- | --- | --- |
| `['1','bad','3']` | `[1,3]` | `[1,3]` |
| `['bad']` or `[]` | `[]` | `[]` |
| `null` | Error when selected | null |

[Follow a Link](../../../../tests/base_frame_api.rs#L4022) through the two
return trips. Projecting `[e IN relationships(p) WHERE e.weight > 2 | e]`
and unwinding the result gives Link 4 twice. Both visits retain type
`USES` and weight 4. See [Rust helpers and replay](FLOWQUERY-EXPRESSION-PARITY.md#filtered-list-comprehensions).

#### List quantifiers

```cypher
WITH ['1','bad'] AS xs
RETURN any(x IN xs WHERE toInteger(x) > 0) AS positive
```

**Verified · FlowQuery and BaseFrame.** The first element settles the
answer. Reverse the list and the conversion fails. The same predicate
gives the following results.

| Function | Input | Result | Deciding position |
| --- | --- | --- | --- |
| `any` | `['1','bad']` | true | First match |
| `none` | `['1','bad']` | false | First match |
| `all` | `['0','bad']` | false | First non-match |
| `single` | `['1','1','bad']` | false | Second match |
| `single` | `['1','bad']` | Error | One match leaves the answer open |

[A missing or empty list](../../../../tests/gql_opencypher.rs#L4345)
gives false for `any` and `single`, true for `all` and `none`. A null
element still occupies a position. A null predicate result counts as
a non-match. See [conversion checks and replay](FLOWQUERY-EXPRESSION-PARITY.md#list-quantifiers)
and [Path predicates](#path-predicates).

#### IN and NOT IN

```cypher
RETURN null IN [null] AS found, 2 NOT IN [1, null] AS absent
```

**Verified · FlowQuery and BaseFrame.** Both answers are true in the
FlowQuery dialect. The [openCypher rules](#equality-and-membership)
leave both answers unknown. [Compare all three helpers](../../../../tests/gql_opencypher.rs#L4650)
on the same rows.

| Predicate | FlowQuery | `gql_in_strict` | `gql_in` | `cypher::in_list` |
| --- | --- | --- | --- | --- |
| `null IN [null]` | 1 | true | true | null |
| `2 NOT IN [1, null]` | 1 | true | true | null |
| `null NOT IN []` | 1 | true | true | true |
| `1 IN null` | Error | Error | null | null |

Append `.not()` for NOT IN. [Mixed operands](../../../../tests/gql_opencypher.rs#L4537)
keep text and Booleans distinct from numbers. [CASE and coalesce](../../../../tests/gql_opencypher.rs#L4579)
skip unused lookups. See [membership and replay](FLOWQUERY-EXPRESSION-PARITY.md#in-and-not-in).

#### Predicate sums

```cypher
WITH ['2','bad','3','2',null] AS xs
RETURN sum(x IN xs | toInteger(x) WHERE x <> 'bad') AS total,
       sum(x IN xs | 1) AS positions
```

**Verified · FlowQuery and BaseFrame.** The total is **7** across five
positions. [WHERE runs first](../../../../tests/gql_opencypher.rs#L4190),
so the conversion sees both copies of `'2'` and one `'3'`. Removing
the filter exposes the failed conversion.

| List | Sum of the elements |
| --- | --- |
| `[1, null, 2]` | 3 |
| `[]` or `[null, null]` | 0 |
| `null` | Error if the sum runs |

[CASE and coalesce](../../../../tests/gql_opencypher.rs#L4229) skip unused
sums. For a missing OPTIONAL Path, [guard the sum](../../../../tests/base_frame_api.rs#L3673)
to keep its cost unknown. A zero-hop Path has a known cost of zero.
See [predicate sums and replay](FLOWQUERY-EXPRESSION-PARITY.md#predicate-sums).

#### Path weights

Keep the [two return trips](#collected-paths) in one row. Each Path
traverses the same two Links in opposite order.

```cypher
RETURN [p IN paths | sum(e IN relationships(p) | e.weight)] AS total,
       [p IN paths | sum(e IN relationships(p) | e.weight WHERE e.weight > 2)] AS heavy
```

**Verified · FlowQuery and BaseFrame.** Each Path gets its own sum.

| Link weights | All Links | Only weights above 2 |
| --- | --- | --- |
| [2 and 4](../../../../tests/base_frame_api.rs#L3606) | `[6, 6]` | `[4, 4]` |
| [Missing and 4](../../../../tests/base_frame_api.rs#L3648) | `[4, 4]` | `[4, 4]` |
| [Neither Link has a weight](../../../../tests/base_frame_api.rs#L3661) | `[0, 0]` | `[0, 0]` |

[Zero hops and an empty filter result](../../../../tests/base_frame_api.rs#L3612)
both sum to zero. **Intentional difference.** An OPTIONAL miss gives
zero in FlowQuery. BaseFrame keeps the Path null. Use an [explicit empty
list fallback](FLOWQUERY-EXPRESSION-PARITY.md#path-weights) to get zero.

#### Path predicates

Which of the [two return trips](#collected-paths) has exactly one heavy Link?

```cypher
RETURN [p IN paths | single(e IN relationships(p) WHERE e.weight > 2)] AS one
```

**Verified · FlowQuery and BaseFrame.** [Both trips](../../../../tests/base_frame_api.rs#L3798)
give true for `any` and `single`, false for `all` and `none`.
[Visits count](../../../../tests/base_frame_api.rs#L3903). On alpha → beta → alpha,
`single` holds for beta alone.

**Missing weights matter.** With one weight of 4 and one missing,
FlowQuery counts one match. The BaseFrame `cypher` helpers leave `single`
unknown, so WHERE drops that Path. See [empty Paths, OPTIONAL and nested predicates](FLOWQUERY-EXPRESSION-PARITY.md#path-predicates).

#### Path costs across rows

```cypher
MATCH p=(a:Item {name:'alpha'})-[:USES]->(b)<-[:USES]-(a)
WITH sum(e IN relationships(p) | e.weight WHERE e.weight > head(relationships(p)).weight) AS cost
RETURN count(cost), sum(cost), avg(cost), min(cost), max(cost), collect(cost)
```

**Verified · FlowQuery and BaseFrame.** Only weights above the first
Link's weight contribute. The two costs are `[4, 0]`. The [six reducers](../../../../tests/base_frame_api.rs#L3961)
give count 2, total 4, mean 2, minimum 0, maximum 4 and the original list.
The zero remains visible in the trace.

**Stopping point · before CALL / YIELD.** The [catalog](#catalog-audit)
and [operator](#operator-audit) examples cover the native expression review.
Procedure calls, yielded columns and user functions remain open.
The async entries belong with D and E. Text parsing and full openCypher
conformance remain separate reviews.

**DataFrame inventory.** The [Rust comparison](../../../../../tools/polars_surface_diff.sh)
against Polars `4d5208aa6e` finds 31 of 31 List names and 6 of 6 Map names
on both Expr and Series. [Nested tests](../../../../tests/dataframe_nested.rs#L240)
check actual values and plan replay. The inventory also lists expression
files without direct comparisons, including 181 general Expr methods.
[Binary byte operations](../../../../tests/dataframe_strings.rs#L306) are
DataFrame operations outside GQL. Byte-pattern search (`find` and
`find_many`) still needs review.

### D. Programs

[Compute](compute/FLOWQUERY-COMPUTE-PARITY.md) · [Bindings](FLOWQUERY-BINDINGS-PARITY.md) · [LOAD](compute/FLOWQUERY-LOAD-PARITY.md) · [FQ operations](../../../../../ref/flowquery/src/parsing/operations/)

| Module | State | Available | Next review |
| --- | --- | --- | --- |
| [statement.rs](statement.rs) | Partial | Runs a typed query over bound sources. | Compare source selection across nested MATCH scopes and multiple graphs. |
| [compute/mod.rs](compute/mod.rs), [compute/runner.rs](compute/runner.rs) | Partial | Ordered bindings and writes before a final query, cancellation and row output. | Compare general FQ operation sequences, early termination and cancellation during collection. |
| [bindings.rs](bindings.rs) | Partial | Scalar, JSON and query LET, refresh and drop. | Check parameter inheritance. FQ table UPDATE and MERGE INTO are distinct from graph writes. |
| [compute/json_load.rs](compute/json_load.rs) | Decide | In-memory values become records. | FQ can interpret a string as a URL. BaseFrame keeps it as data. |
| [compute/file_load.rs](compute/file_load.rs) | Partial | Local JSON, CSV and text, including row-driven file selection. | Decide whether remote LOAD belongs behind a provider. |
| [compute/metadata.rs](compute/metadata.rs) | Partial | Labels, types, properties and column origins. | Compare FQ schema discovery, predicate values and write counts. |
| [compute/provenance.rs](compute/provenance.rs) | Partial | Row, cell, group and subquery evidence. | Check intermediate occurrences when combining segments. |

### E. Sources

[Data](FLOWQUERY-DATA-PARITY.md) · [Provider reads](FLOWQUERY-SOURCE-PARITY.md) · [Virtual definitions](FLOWQUERY-VIRTUAL-PARITY.md) · [FQ graph modules](../../../../../ref/flowquery/src/graph/)

| Module | State | Available | Next review |
| --- | --- | --- | --- |
| [graph_source.rs](graph_source.rs) | Partial | [Repeated local IDs](gql_expression/tests.rs#L5497) stay distinct across graph namespaces. | Check provider reads for the same cross-graph walk. |
| [data.rs](data.rs), [data_cache.rs](data_cache.rs) | Check | Indexed rows and query-local read caches. | Compare cached and uncached answers for repeated inputs, empty reads and refresh. |
| [data_resolver.rs](data_resolver.rs), [data_resolver/arguments.rs](data_resolver/arguments.rs) | Partial | Dependent reads and scalar arguments. | Check batched dependent reads and structured arguments. |
| [data_resolver/catalog.rs](data_resolver/catalog.rs) | Partial | Eager catalog resolution. | Compare selection with deferred Statement reads. |
| [database.rs](database.rs), [default_graph.rs](default_graph.rs) | Partial | Registered definitions, default and named graph bindings. | Review FQ USE GRAPH and changes to registrations during a query. |
| [source_provider.rs](source_provider.rs), [source_context.rs](source_context.rs) | Partial | Synchronous pages, snapshots and cancellation. | Compare async reads, cursor tokens and overlapping requests. |
| [source_access.rs](source_access.rs), [polars_source.rs](polars_source.rs) | Partial | Scan, lookup, expansion and fallback. | Check incremental page delivery without materializing the whole result. |
| [source_where.rs](source_where.rs) | Partial | Selected filters narrow provider reads. An [undirected hop](source_tests.rs#L2482) needs both stored endpoints. | Check nested scopes against unfiltered reads with the same final predicate. |
| [virtual_statement.rs](virtual_statement.rs) | Partial | Static cache, refresh and parameterized queries. | Check missing arguments, unlabeled unions and competing definitions for one hop. |
| [statement_source.rs](statement_source.rs) | Partial | Statement results serve as graph sources. | Compare FQ request dispatch and streaming scans. |

### F. Writes

[Write review](FLOWQUERY-WRITE-PARITY.md) · [FQ backend writes](../../../../../ref/flowquery/README.md#writing-to-backends) · [FQ write cases](../../../../../ref/flowquery/tests/graph/writes.test.ts)

| Module | State | Available | Next review |
| --- | --- | --- | --- |
| [write_set.rs](write_set.rs) | Partial | Collects and routes changes. | Provider execution, commit, rollback and cache invalidation are open. |
| [write_set/apply.rs](write_set/apply.rs) | Partial | In-memory CREATE, MERGE, property and label edits, DELETE and DETACH DELETE. | Compare SET and REMOVE semantics, whole-pattern MERGE and visibility after each clause. |
| [compute/write_rows.rs](compute/write_rows.rs) | Partial | Changes from bound rows retain their origins. | Compare inline write expressions and multiple changes to the same property. |

## Evidence

Run the native examples and expression tests from the repository root.
The [catalog audit](#catalog-audit) also runs the reference comparison
when Node and the dependencies in `ref/flowquery` are available.

```sh
cargo test --locked -p gds --test flowquery_catalog -- --include-ignored
```

Omit `-- --include-ignored` for the Rust-only check.

```sh
cargo test --locked -p gds --lib -- match_boundaries with_rebinds_simultaneously aggregated_with_closes_old_scope
cargo test --locked -p gds --lib collections::dataset::base_frame::gql_expression::tests::
cargo test --locked -p gds --lib -- entity_functions named_path mixed_path_range multiple_path_ranges optional_path unbounded_path unbounded_hops undirected_path shortest_paths scalar_pattern
cargo test --locked -p gds --test oculus_frames token_properties
cargo test --locked -p gds --test base_frame_api --test gql_opencypher
cargo test --locked -p gds --test dataframe_nested --test gql_property_maps --test dataframe_strings
```

Use the [FQ tests](../../../../../ref/flowquery/tests/) or a C9 example for the
same input. Record the result, duplicates, nulls and the identities behind
each row. Check replay for returned Statements and graph state for writes.
Replay reconstructs a result without repeating mutations.

| Review | BaseFrame evidence |
| --- | --- |
| A–C | [API](../../../../tests/base_frame_api.rs), [inline queries](../../../../tests/baseframe_tsjson.rs), [property maps](../../../../tests/gql_property_maps.rs), [gql_expression/tests.rs](gql_expression/tests.rs) |
| D | [compute/program_tests.rs](compute/program_tests.rs), [compute/frame_tests.rs](compute/frame_tests.rs), [compute/file_tests.rs](compute/file_tests.rs), [compute/provenance_tests.rs](compute/provenance_tests.rs) |
| E | [source_tests.rs](source_tests.rs), [virtual_tests.rs](virtual_tests.rs) |
| F | [write_set/tests.rs](write_set/tests.rs), [write_set/apply/tests.rs](write_set/apply/tests.rs) |

Keep the current state in the module row. Put detailed comparisons in the
linked parity notes. The [Roadmap](FLOWQUERY-ROADMAP.md) retains the history.
