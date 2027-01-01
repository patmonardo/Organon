# BaseFrame GQL upgrade tracker

[Roadmap history](FLOWQUERY-ROADMAP.md) · [File inventory](#file-inventory) · [Missing operations](#missing-operations) · [Module reviews](#module-reviews) · [Evidence](#evidence)

**Kernel · BaseFrame only · Conceptual validity and empirical adequacy · 2027-01-01**

**Current review · [B. MATCH](#b-match) and [C. Expressions](#c-expressions) · [Pattern comprehensions](#pattern-comprehensions)**

Start with the [MATCH walk](#one-walk-three-query-forms) to see which rows
reach an expression. Then [follow one WITH](#follow-one-with) to see which
names each row carries. A and B agree with FlowQuery on the tested native
MATCH boundaries. The text readers still accept a single chain. D–F await review.

## File inventory

Of **37 top-level Rust files**, 23 implement GQL or its graph runtime.
The remaining 14 support other work or supply tests. The module reviews
also cover 16 nested implementation files. The inventory ends at BaseFrame.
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
| Dataset [functions/graph](../dsl/functions/graph.rs) and [macros](../dsl/macros.rs#L458) | Build graph patterns, clauses and expressions. Keep FlowQuery rules here and expose differing [openCypher rules](../dsl/functions/graph/cypher.rs) explicitly. |
| Dataset [expressions](../dsl/expressions/mod.rs) and [namespaces](../dsl/namespaces/mod.rs) | Domain operations and convenient ways to reach them. For example, [ExprNs](../dsl/namespaces/expr.rs#L26) calls a [function](../dsl/functions/expr.rs#L38) that builds a [text expression](../dsl/expressions/text.rs#L35). Graph queries can use their own builders directly. |
| DataFrame [expressions](../../dataframe/expressions/mod.rs) | Build a deferred operation. [GDSExpr](../../dataframe/mod.rs#L76) is a Polars expression. [BaseFrame](gql_expression.rs#L190) checks which operations preserve the current row and resolves graph names. |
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
| Scalar | 40 | [C](#scalar-functions) has paired examples for 29. Check result types, errors and replay for each. |
| Predicate | 5 | [List predicates](../dsl/functions/graph.rs#L405) and [sum](../dsl/functions/graph.rs#L253) work inside one row. |
| Aggregate | 6 | [Reducers](gql_ir.rs#L249) combine rows. Compare grouping, nulls and empty inputs separately. |
| Async | 3 | Review USE GRAPH with [memorygraph](../../../../../ref/flowquery/src/parsing/functions/memorygraph.ts) in E. Review LOAD from [schema](../../../../../ref/flowquery/src/parsing/functions/schema.ts) and [source_capabilities](../../../../../ref/flowquery/src/parsing/functions/source_capabilities.ts) with D and E. |

Count by category and name. `sum` occurs twice. Keep [function discovery and extensions](../../../../../ref/flowquery/src/parsing/functions/function_factory.ts)
separate from the [built-ins](../../dataframe/row_functions.rs#L273) that
BaseFrame accepts in saved row expressions.

## Missing operations

This is a shortlist for the native Statement and its program. The module
reviews distinguish missing operations from partial support and differences
between the references.

| Group | FlowQuery and openCypher 9 | FlowQuery review | openCypher 9 review |
| --- | --- | --- | --- |
| [A](#a-query-forms) | Combining queries with UNION and UNION ALL | Multi-statement text programs | Query-part boundaries and state visibility |
| [B](#b-match) | — | — | MANDATORY MATCH |
| [C](#c-expressions) | CALL and YIELD, user-defined functions, rand | [Scalar gaps](#scalar-functions), formatted strings, schema and source introspection | toBoolean, abs, ceil, floor, percentile and standard deviation aggregates |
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
| [ast_node.rs](ast_node.rs) | Check | The `AstNode` trait serves live graph terms. The [query enum](gql_ir.rs#L416) has the same name. | Keep live reference handling separate from Statement coverage. |
| [gql_ir.rs](gql_ir.rs) · patterns | Partial | A Node or fixed chain can [bind a Path](gql_ir.rs#L596). A [segmented Path](#multiple-ranges-in-one-path) can mix fixed Links and ranges. | Compare multiple labels, alternative Link types and Link properties. |
| [gql_ir/pattern.rs](gql_ir/pattern.rs) | Partial | [Scalar pattern predicates](#scalar-pattern-predicates), match counts and [pattern comprehensions](#pattern-comprehensions) over one Path. | Text syntax remains open. |
| [gql_ir.rs](gql_ir.rs) · MATCH boundaries | Verified | [and_pattern](gql_ir.rs#L604) continues the clause. [then_match](gql_ir.rs#L618) begins a new one. | The second MATCH requires earlier ungrouped MATCH rows. |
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
| [gql_match.rs](gql_match.rs) · fixed chains | Verified | [Link uniqueness](compute/provenance_tests.rs#L104) resets at MATCH. Earlier bindings survive. | Keep [graph identity](gql_match.rs#L2061) and parallel Links distinct. |
| [gql_match.rs](gql_match.rs) · direction | Intentional | [Undirected Paths](#undirected-paths) follow both orientations. Stored source and target stay fixed. | Inline text and live cursor support remain separate. |
| [gql_match.rs](gql_match.rs) · OPTIONAL miss | Intentional | [One optional Link](gql_match.rs#L2306-L2349) between bound endpoints. A miss preserves the input with a null Link. | A previous row's Link would give [false evidence](compute/provenance_tests.rs#L223). See the FQ comparison below. |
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
- [Graph namespaces and Link types](gql_expression/tests.rs#L6005) distinguish equal local IDs. [Provider reads](source_tests.rs#L2499) include anonymous targets.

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
[undirected](../dsl/functions/graph.rs#L484) in place of `outgoing` or `incoming`.
In [bounded and open ranges](gql_expression/tests.rs#L5440)
each step can change direction. Returning along a parallel Link is legal.
A [second MATCH](gql_expression/tests.rs#L5558) makes the same Link eligible
again. Check [OPTIONAL misses](gql_expression/tests.rs#L5533),
[a pinned Node](source_tests.rs#L2477) and [typed virtual Links](virtual_tests.rs#L2119).
A virtual hop still needs one unambiguous definition.

### C. Expressions

[Expression review](FLOWQUERY-EXPRESSION-PARITY.md) · [FQ functions](../../../../../ref/flowquery/src/parsing/functions/)

C has one dedicated top-level file. [gql_expression.rs](gql_expression.rs)
checks an expression and resolves its names. Polars evaluates it as part
of the plan built by [gql_match.rs](gql_match.rs).

| Change | Read first | When to follow it further |
| --- | --- | --- |
| Compute a value on each row | [DSL helpers](../dsl/functions/graph.rs) and [supported operations](gql_expression.rs#L190) | A helper built from supported operations can leave A and B alone. For a new serializable Rust function check [registered built-ins](../../dataframe/row_functions.rs#L273). |
| Change a clause or its visible names | A defines the [query forms](gql_ir.rs#L416). B [builds the row scope](gql_match.rs#L1367). C [resolves names](gql_expression.rs#L42) in that scope. | Check D for [column origins](compute/metadata.rs#L551) and [row evidence](compute/provenance.rs#L506). Check E if a [WHERE filter](source_where.rs#L434) can narrow provider reads. |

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
| B · Match | [Invocation scope](gql_match.rs#L641) | Each [outer value](gql_expression/tests.rs#L6161) applies to its own row. [Wholly local patterns](gql_expression/tests.rs#L6212) need no shared endpoint. |
| C · Project | [PatternExpressions::collect](gql_ir/pattern.rs#L131) | Use `p.collect(years)` inside `gql_return!` or `where_patterns`. Use `with_comprehension` to retain the list by name. |
| D · Inspect | [Witnesses and replay](gql_expression/tests.rs#L6095) | One element per qualifying match in traversal order, including duplicates and nulls. No matches give `[]`. Only the list escapes the local scope. |
| E · Read | [Provider scans](source_tests.rs#L2523) and [LOAD fields](gql_expression/tests.rs#L6232) | Read Nodes and Links once each in the provider fixture. A threshold can come from a record without an ID. |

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

1. [gql_with!](../dsl/macros.rs#L458) builds one [WITH in A](gql_ir.rs#L753) with two named expressions.
2. B [keeps the incoming names visible](gql_match.rs#L1038-L1076) while [calling C](gql_match.rs#L940-L966) to [resolve the alias and Link property](gql_expression.rs#L42-L113).
3. Both expressions read **5**. The next clause sees **y = 9** and **old = 5**.
   For `WHERE y > 6`, only this row survives. For `y > 4`, all three survive.
   The native test and FQ agreed on the counts and the values of `y`, `old` and `delta` at 6.

| Module | State | Available | Next review |
| --- | --- | --- | --- |
| [gql_expression.rs](gql_expression.rs) | Partial | Checks row operations and resolves properties, aliases, arguments and LET values. | See [scalar functions](#scalar-functions) for 29 comparisons. See [OPTIONAL Paths](#optional-paths) for null results. |
| [gql_ir/entity.rs](gql_ir/entity.rs) | Partial | [Node and Link metadata and properties](#graph-entity-functions) in row expressions. | Review sparse records and keys when a user property shares a reserved name. |
| [graph::cypher](../dsl/functions/graph/cypher.rs) | Partial | [C9 list and Map examples](#opencypher-9-lists-and-maps) run through the native Statement. | Check mixed-type equality and property functions on whole entities. |
| [gql_ir/list_scope.rs](gql_ir/list_scope.rs) | Partial | Local list variables and nested collection expressions. | Check shadowing and references to outer rows. |
| [gql_ir.rs](gql_ir.rs) · ordinary WITH | Decide | Both BaseFrame and [FQ](../../../../../ref/flowquery/src/parsing/operations/with.ts) still allow `a.name` after WITH omits `a`. | C9 *Variables* requires projecting names to keep them. Decide which rule to expose. |
| [gql_match.rs](gql_match.rs) · grouped WITH scope | Intentional | [Grouping](gql_match.rs#L1649-L1691) exposes only keys and reducer outputs at top level. | Keep contributing inputs as evidence. An [empty group](compute/provenance_tests.rs#L815-L839) has no input row to supply an earlier alias. |
| [gql_ir.rs](gql_ir.rs#L761) · WITH DISTINCT | Check | Groups by the projected tuple. | Compare duplicates, nulls and which names survive. |
| [gql_match.rs](gql_match.rs) · results | Partial | RETURN, DISTINCT, explicit grouping, UNWIND, ORDER BY, SKIP and LIMIT. | Check implicit grouping, mixed aggregates and null ordering. |
| [gql_match.rs](gql_match.rs) · subqueries | Partial | Correlated EXISTS, COUNT and COLLECT in supported scopes. | See [pattern predicates](#scalar-pattern-predicates). Compare FQ nested pipelines separately. |
| [CALL / YIELD](../../../../../ref/flowquery/src/parsing/operations/call.ts) | Missing | No general procedure call in a Statement. | Distinguish FQ async functions from C9 procedures and yielded columns. |

**Empty group.** On scores 2, 4 and 7, [FQ](../../../../../ref/flowquery/src/parsing/operations/aggregated_with.ts) ran
`MATCH (a:Item) WITH a.score AS raw WHERE false WITH count(raw) AS n RETURN raw, n`
and returned **raw = 7, n = 0**. [BaseFrame rejects raw](compute/provenance_tests.rs#L815-L839)
after grouping. The count has no contributing rows. No input score belongs
to that result.

#### Scalar functions

[FQ](../../../../../ref/flowquery/src/parsing/functions/functions.ts) lists **40** names
under `RETURN functions('scalar')`. A scalar produces one value per input
row. **29** have paired examples in FQ and BaseFrame. These include the
**13** names below, **8** [list and Map functions](#lists-and-property-maps),
**5** [graph entity functions](#graph-entity-functions) and **3** [Path functions](#named-paths).
The remaining **11** cover time, JSON, randomness and discovery.

| Functions | Verified examples | Remaining differences or checks |
| --- | --- | --- |
| [coalesce](gql_expression.rs#L273-L276) | [Null selects the fallback](gql_expression/tests.rs#L301-L355). Empty text stays empty. Both reject [an empty argument list](gql_expression/tests.rs#L453-L463). | [Strict conversions agree. Mixed output types differ.](#conditional-evaluation) |
| [toInteger, toFloat, toString](../dsl/functions/graph.rs#L85-L120) | [Conversions](gql_expression/tests.rs#L1054-L1165) give 1 for Boolean true as an integer, 0 for blank text as a float and `"42"` for 42.0 as text. | FQ and BaseFrame reject `"true"` as a number. C9 specifies null for failed numeric parsing. |
| [log, log10, pow, round](../dsl/functions/graph.rs#L122-L163) | [Numeric tests](gql_expression/tests.rs#L931-L1051) give `log(0) = −∞`, `log10(-1) = NaN`, `pow(9, 0.5) = 3`, `round(-2.5) = −2` and `round(-2.5, 0) = −3`. | Fixed and per-row precision are available. Compare extreme exponents separately. |
| [trim, toLower, replace, substring](../dsl/functions/graph.rs#L219-L245) | [Text tests](gql_expression/tests.rs#L1308-L1340) cover cleanup, global digit replacement and `substring('birds', 4, -2) = 'rd'`. | C9 rejects negative lengths. FQ uses JavaScript regex and UTF-16 offsets. BaseFrame uses Polars regex and counts Unicode scalar values at fixed offsets. |
| [string_distance](../dsl/functions/graph.rs#L206-L209) | [UTF-16 distance](gql_expression/tests.rs#L1249-L1305) gives 0.5 for 😀 versus 😃, 0 for two empty strings and null for a missing operand. | Keep [plan replay and the original Token](gql_expression/tests.rs#L1192-L1246) in the tests. |

**Follow a Token.** In the [spelling query](gql_expression/tests.rs#L1192-L1238),
`" Bird "` becomes `"bird"` through trim and lowercase. Against `"bird"`,
both runs scored it **0**, `"birds"` **0.2** and `"bard"` **0.25**.
Trim and lowercase use Polars expressions. Distance calls a
[registered operation](../../dataframe/row_functions.rs#L42-L49) with its own
[Rust implementation](../../dataframe/string_distance.rs#L8-L31). The query uses
the existing WITH and RETURN forms in A and B.

**Verified · precision per row.** [FQ round](../../../../../ref/flowquery/src/parsing/functions/round.ts)
and [BaseFrame](gql_expression/tests.rs#L3099-L3154) both round `-1.25`
with precisions `[0, 1, null]` to `[-1, -1.3, null]`. Use
[gql_round_to_expr](../dsl/functions/graph.rs#L161-L163) for a column,
WITH alias or argument. Use `gql_round_to` for a fixed integer and
`gql_round` to omit precision. The [registered operation](../../dataframe/row_functions.rs#L333-L372)
preserves both inputs in the trace and survives plan replay.
[Tests](gql_expression/tests.rs#L3157-L3204) cover argument changes and
rejection of fractional, nonfinite, text and Boolean precision.
This extends the [earlier fixed-precision review](FLOWQUERY-EXPRESSION-PARITY.md#numeric-functions).

| Other FQ scalar names | State | Where to continue |
| --- | --- | --- |
| head, last, tail, split, join, size, range, keys | Verified | See [paired examples](#lists-and-property-maps) for the exact inputs and the string-key restriction. |
| id, elementId, labels, type | Partial | [Graph bindings](#graph-entity-functions) are covered. FQ also overloads type for arbitrary values. |
| properties | Partial | [Entity records](#graph-entity-functions) and [Map properties](#lists-and-property-maps) have separate typed helpers. |
| length, nodes, relationships | Partial | [Named Paths](#named-paths) work for a single Node, fixed chains, bounded segments and [open ranges](#unbounded-paths). [OPTIONAL misses](#optional-paths) follow C9. |
| date, datetime, localdatetime, time, localtime, duration, timestamp | Missing | Define temporal values and how replay treats the current time. |
| toJson, stringify, rand, functions | Missing | Review JSON conversion separately from LOAD, randomness on replay and function discovery. |

#### Named Paths

Follow [one pattern](gql_ir.rs#L596) through [MATCH](gql_match.rs#L1481)
and the [Path record](gql_match/path.rs) to [three scalar functions](../dsl/functions/graph.rs#L615-L628).
In the Rust DSL, call `.named_path("p")` on the pattern. Use `gql_var("p")`
to return the whole record. Text readers are unchanged.

| Read | One Node | Walk from alpha to beta and back |
| --- | --- | --- |
| `gql_length("p")` | 0 | 2 |
| `gql_nodes("p")` | alpha | alpha, beta, alpha |
| `gql_relationships("p")` | Empty typed list | Links 3, 4 in one row and 4, 3 in the other |

**Verified.** FQ memorygraph and [BaseFrame](gql_expression/tests.rs#L3713)
kept both walks. [A single Node](gql_expression/tests.rs#L3787) gives one visit.
The [trace](compute/provenance.rs#L212) follows each Link occurrence, including
anonymous hops. Check [comma and MATCH scope](gql_expression/tests.rs#L3827)
and [subqueries and UNWIND](gql_expression/tests.rs#L3893) separately.

**Intentional.** For `p=(a)-[:USES]->(b)<-[:USES]-(a)`, FQ returned null
for the last Link’s `endNode`. BaseFrame keeps beta to alpha as
`startNode` and `endNode`. Stored `source` and `target` remain alpha to beta.
The Path record uses two typed lists. FQ uses an alternating array.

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

Follow [matching_range](../dsl/functions/graph.rs#L503) through
[MATCH](gql_match.rs#L1466) to [range.rs](gql_match/range.rs).
Rust uses `0..=2`. Each length has a lazy plan. Source order puts
each walk before its continuations. Only traversed Links count as
[trace evidence](compute/provenance.rs#L195), including when [another
MATCH follows](gql_expression/tests.rs#L4168).

**Intentional.** Read `r` with `gql_var("r")`. It is always a list.
FQ returned null at zero hops, one record at one hop and a list at two.
The stable list type lets Polars apply one expression to every row.

**Scope.** A native Statement can start with a Path containing [several ranges](#multiple-ranges-in-one-path).
[Endpoint conditions](gql_expression/tests.rs#L4058) leave intermediate
Nodes eligible. Check [cycles](gql_expression/tests.rs#L4121),
[graph identity](gql_expression/tests.rs#L4205), [correlated COLLECT](gql_expression/tests.rs#L4241)
and [provider scans](source_tests.rs#L2345). Wide ranges build larger plans.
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

Use [matching_range_between](../dsl/functions/graph.rs#L515) with
`[]` on either side that has no fixed Links. At zero hops `b` and `x`
name the same visit. The [trace](compute/metadata.rs#L487) for `p`
includes both fixed Links. The trace for `r` includes only USES Links.
Check [return walks](gql_expression/tests.rs#L4391), [parallel exits](gql_expression/tests.rs#L4475)
and [provider reads at zero hops](source_tests.rs#L2385).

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

Start with [matching_ranges](../dsl/functions/graph.rs#L549).
Each [segment](gql_ir.rs#L131) uses `.hops(0..=2)` for a Link list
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

Use [matching_range](../dsl/functions/graph.rs#L503) with `1..` or
use `.hops(1..)` within a longer Path. The minimum is inclusive.
A Node may recur. A Link can occur only once in the same MATCH.

| Check | Result |
| --- | --- |
| [Cycle with an exit](gql_expression/tests.rs#L5097) | Starting at a with minimum 2, [the live cursor](../path/tests.rs#L441) and replay both give a→b→a, a→b→c and a→b→c→d. |
| [Long chain](gql_expression/tests.rs#L5199) | A minimum of 256 found the destination at hop 260. |
| [Return walk](gql_expression/tests.rs#L5230) | Reversing direction still requires a different Link. A later MATCH can use either Link again. |
| [OPTIONAL](gql_expression/tests.rs#L5281) | With no eligible Link, `0..` can stay at the starting Node and `1..` misses. |
| [Graph identity](gql_expression/tests.rs#L5338) | The graph and effective type distinguish reused local Link IDs. |
| [Provider reads](source_tests.rs#L2445) | One scan per source keeps intermediate Nodes available. |

[BaseFrame](gql_match/unbounded.rs) supplies identities and permitted steps.
The [DataFrame traversal](../../dataframe/trails.rs) keeps the order of
those steps. [Replay](../../dataframe/row_functions.rs#L253) restores the
operation and the [trace](compute/provenance.rs#L212) follows each Link.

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
| [shortest_path](../dsl/functions/graph.rs#L564) | Oliver Stone, at most 15 hops | Wall Street |
| [all_shortest_paths](../dsl/functions/graph.rs#L574) | Michael Douglas, open range | Wall Street and The American President |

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
and [saved-plan replay](../../dataframe/row_functions.rs#L264).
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

Follow [optional_path](gql_ir.rs#L581) through the [whole pattern](gql_match.rs#L1859)
to the [input row](gql_match/path.rs#L10). An attached WHERE tests each
candidate. If none pass, all fresh bindings become null together.
A [WHERE after WITH](gql_expression/tests.rs#L4927) filters completed rows.

The Rust DSL supports one named Path after an ungrouped MATCH.
Check [fixed chains](gql_expression/tests.rs#L4865), [graph identity](gql_expression/tests.rs#L4977),
[multiple ranges](gql_expression/tests.rs#L5010), [single Nodes](gql_expression/tests.rs#L5059)
and [provider reads](source_tests.rs#L2415). Text readers remain unchanged.

#### Graph entity functions

**Verified · parallel Links.** In FQ [memorygraph](../../../../../ref/flowquery/tests/graph/memorygraph.test.ts),
two USES Links from
Node 1 to Node 2 returned distinct IDs 3 and 4, both with type USES.
The [native query](gql_expression/tests.rs#L3391) keeps both through
WHERE, WITH, RETURN and saved-plan replay. Node 1 has labels
`["Item", "Token"]`. A [live WHERE](source_tests.rs#L2279) can also
filter a Node by ID and label.

| [Rust DSL](../dsl/functions/graph.rs#L588-L612) | BaseFrame decision |
| --- | --- |
| `gql_id("r")`, `gql_element_id("r")` | Both return the stored string ID. FQ returned numeric 3 and text `"3"` respectively. An ID alone does not identify an entity across graphs. |
| `gql_labels("n")` | Use the first non-null label column in the order `_labels`, `_label`, `labels`, `label`. An empty list wins. An unlabeled Node returns an empty list. |
| `gql_type("r")` | Read the stored Link type from `_type`, falling back to `kind`. An untyped Link returns null. |
| `gql_properties("n")`, `gql_properties("r")` | Return a typed record of user fields. Read a named field with `gql_field`. The [field rule](gql_ir/entity.rs#L22) also governs [property replacement](write_set/apply.rs#L706). |

**Follow one comparison.** Two Links each have weight 7. Their target Nodes
set thresholds of 5 and 9. Compare `edge.weight >= item.threshold` after
WITH binds `properties(r)` as edge and `properties(b)` as item.
FQ returned 1 and 0. [BaseFrame](gql_expression/tests.rs#L3675) returns
true and false. Each result traces to the two contributing records.
A [live WHERE](source_tests.rs#L2308) can compare fields across bindings too.

**Record shape.** [FQ](../../../../../ref/flowquery/src/parsing/functions/properties.ts)
and [BaseFrame](gql_expression/tests.rs#L3578) returned name, score and enabled
for the Node and weight for the Link. BaseFrame reserves ID, underscore
columns, Node labels and Link endpoints and type. A [present entity](gql_expression/tests.rs#L3642)
with no property columns returns an empty record. A missing OPTIONAL
binding returns null, as does a field on a [null input](source_where.rs#L614)
in a live WHERE. A flat Frame keeps nullable fields across rows.
FQ memorygraph can preserve the exact set of keys per entity.

**Follow a Token into Oculus.** In the [handoff test](../../../../tests/oculus_frames.rs#L146),
GQL reads `tag` from each Token. `Plan::from_base` carries the result into
MetaFrame. Its [Feature judgment](../feature/judgment.rs#L139) tests `is_noun`
under a taxonomy. A proper noun qualifies, a verb fails and an unobserved
tag stays open. The one-row Preview and full Fit give different answers
to “Are all these Tokens nouns?”

**Intentional · missing Link.** FQ [type](../../../../../ref/flowquery/src/parsing/functions/type.ts)
returns the string `"null"` for null. A [miss in OPTIONAL](gql_expression/tests.rs#L3484)
returns a null cell so that IS NULL works. A LOAD record with an `id`
field cannot stand in for a graph binding. The [DSL helpers](../dsl/functions/graph.rs#L588-L612)
take graph variable names. Text readers are unchanged.

**Reading path.** Follow the [binding check](gql_ir/entity.rs#L69)
through [MATCH](gql_match.rs#L940) to the [column origin](compute/metadata.rs#L239).
The [scope test](gql_expression/tests.rs#L3537) distinguishes `gql_labels("n")`
from the literal property read `gql_col("n", "labels")`.

#### Conditional evaluation

Run each expression separately on two rows
`[{x:7, s:'bad'}, {x:null, s:'8'}]`. The comparison used FQ UNWIND and
the [native JSON binding](gql_expression/tests.rs#L3293) with row variable `r`.

| Projection | FlowQuery | BaseFrame |
| --- | --- | --- |
| `coalesce(r.x, toInteger(r.s))` | 7, 8 | 7, 8 |
| `CASE WHEN r.x IS NOT NULL THEN r.x ELSE toInteger(r.s) END` | 7, 8 | 7, 8 |
| `toInteger(r.s)` | Conversion error | Conversion error |
| `coalesce(r.x, 'unknown')` | 7, `'unknown'` | `'7'`, `'unknown'` |

**Verified · strict conversions.** As in FQ [coalesce](../../../../../ref/flowquery/src/parsing/functions/coalesce.ts)
and [CASE](../../../../../ref/flowquery/src/parsing/logic/case.ts), the first
row keeps 7. Removing that 7 makes the bad conversion fail. The
[BaseFrame rule](gql_expression.rs#L372) protects strict casts in unused
branches. [Tests](gql_expression/tests.rs#L3293) cover later conditions,
branch traces and saved plans. [List tests](gql_expression/tests.rs#L3353)
separate the row choice from each element's choice. Other operations
that can fail still need individual checks.

**Diverged · mixed types.** A numeric result must remain usable for arithmetic.
For a text display column, prefer `coalesce(toString(r.x), 'unknown')`.
For a numeric column, use a numeric fallback or retain null. Review implicit
conversion to text separately before closing the mixed-type case.

#### Lists and property Maps

**Follow one lookup.** Start at [gql_map_get](../dsl/functions/graph.rs#L356)
and follow it to [ExprMap](../../dataframe/expressions/map.rs) and the
[Series methods](../../dataframe/namespaces/map.rs). Both read the same
[checked entries](../../dataframe/property_map.rs). A key with a null value
and an absent key both return null. Only the first passes `contains_key`.
A missing Map returns null for both operations.

| Operation | Verified examples | Boundary |
| --- | --- | --- |
| [List functions](gql_expression/tests.rs#L301-L392) | After splitting, `[one, two, three]` has size 3, head `one` and last `three`. Joining its tail with `/` gives `two/three`. | FQ and BaseFrame reject `size('birds')`. Empty text, empty lists and null lists have different results. |
| [Range](gql_expression/tests.rs#L1343-L1420) and [slice](gql_expression/tests.rs#L3207-L3290) | `range(1.5, 3.7)` gives `[1.5, 2.5, 3.5]`. On `[1,2,3,4]`, `xs[1:i]` gives `[2]` at −2 and `[2,3,4]` at zero or null. | [gql_slice_expr](../dsl/functions/graph.rs#L302) translates FQ's exclusive end into a [DataFrame length](../../dataframe/expressions/list.rs#L220). |
| [Map keys](../../../../tests/gql_property_maps.rs#L103-L156) | A null value retains its key. An empty Map has no keys. A missing Map has a null key list. | [to_map](../../dataframe/expressions/list.rs#L243) requires unique, non-null string keys and a common value type. Polars 0.55.2 stores a list of entries. |

#### openCypher 9 lists and Maps

Use [graph::cypher](../dsl/functions/graph/cypher.rs) in the Rust DSL for
the openCypher 9 rules below. Use `string_size` to count characters and
`list_size` to count elements. Existing FlowQuery helpers keep their behavior.
Both use the same query forms and row bindings. The text readers are unchanged.

| Case | openCypher 9 | Existing FlowQuery helper |
| --- | --- | --- |
| [Negative index](../../../../tests/gql_opencypher.rs#L122) on `range(0, 10)` | `cypher::at` at −3 returns 8. | `gql_at` returns null. |
| [Exclusive slice end](../../../../tests/gql_opencypher.rs#L168) | `cypher::slice` ending at 0 gives an empty list. A null bound gives null. | `gql_slice_expr` treats either end as omitted. |
| [Membership](../../../../tests/gql_opencypher.rs#L48) | `cypher::in_list` passes all eight cases on C9 p. 23. `2 IN [1, null, 3]` returns null. `2 IN [1, 2, null]` returns true. | `gql_in` treats null as equal to null. |
| [Range](../../../../tests/gql_opencypher.rs#L219) | `cypher::range` takes integer bounds and an optional signed integer step. C9 table 142 gives `[2,5,8,11,14,17]` for `range(2,18,3)`. | `gql_range` accepts floating endpoints and advances by one. |

**Reading path.** Follow [IN](../dsl/functions/graph/cypher.rs#L96) from
element equality through [three-valued any](../../dataframe/expressions/list.rs#L41)
to [WHERE](../../../../tests/gql_opencypher.rs#L76). Only true passes.
[Predicates](../../../../tests/gql_opencypher.rs#L85) and list reversal
operate inside each row. [Properties and keys](../../../../tests/gql_opencypher.rs#L257)
currently take checked string-keyed Maps. The examples verify native results
and serialized plan replay. Heterogeneous lists remain open.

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
| [source_where.rs](source_where.rs) | Partial | Selected filters narrow provider reads. An [undirected hop](source_tests.rs#L2477) needs both stored endpoints. | Check nested scopes against unfiltered reads with the same final predicate. |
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
