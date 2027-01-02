# Initial compute boundary

Layer: Kernel. Target: conceptual validity and empirical adequacy. The explicit
source/implementation boundary preserves reflexive consistency and dialectical
mediation.

FlowQuery's compute folder contains runner.ts, flowquery.ts and provenance.ts.
Many executable classes live under parsing/operations, so porting graph classes
and their caches does not constitute porting the whole compute system.

The native compute::Runner owns ordered binding operations, a final Statement,
an argument map, a cancellation token, the lowered Polars plan and an optional
successful BaseFrame with its result DataFrame exposed through `results()`.
Statement.run delegates to this Runner. VirtualStatement and refreshable LET
bindings therefore use the same execution path: AST -> Link -> Path -> Node.
The code previously inside Statement.run has moved here, rather than adding a
second execution pipeline.

The supported FQ constructor path is programmatic AST input (Runner(null, ast,
args) in TS). Rust requires a Statement value. GraphFrame reads external
query text in Rust. Studio's [inline GQL reader](../../../../../../model/src/sdsl/baseframe/gql.ts)
constructs a typed program on the Agent side. `run` clears earlier results,
binds arguments in the supported AST, lowers, collects and checks
cancellation before and after execution. `set_args`
invalidates previous output. A failed/cancelled run leaves no successful result.
The plan can be inspected after lowering, including when collection fails.
Cancellation is cooperative and does not interrupt an in-progress Polars collect.

This is not full runner.ts parity. It does not implement the Operation
initialize/run/finish linked chain, unrestricted programs,
full LOAD and expression references, catalog metadata, graph registry
pinning, provider write commit/rollback or the flowquery.ts facade. The current internal AST/lowerer restrictions are
listed in ../FLOWQUERY-VIRTUAL-PARITY.md.

The record-valued LoadBinding AST and pre-run binding refresh/discovery now
work through an explicit registry; see FLOWQUERY-LOAD-PARITY.md. This remains
a supported statement slice, not the full operation pipeline.

Upstream MIT notice: ../../node/FLOWQUERY-LICENSE.


## Runtime provenance

In FlowQuery, `compute/provenance.ts` snapshots the live bindings at RETURN.
The Rust lowerer carries copies of the bound columns through the same Polars
projection as the output values. After collection, it separates the evidence
from the visible columns. This preserves the pairing even when two parallel
Links yield identical output. The public BaseFrame and replayed Path expose
the authored projection. Trace construction never reruns MATCH to recover IDs.

```rust,ignore
let mut runner = Runner::new(statement, None).with_provenance();
runner.run()?;
let row = &runner.provenance()[0];
let cells = runner.trace_row(0)?;
let decision = &cells["decision"].bindings[0];
let inner = decision.trace_source()?;
```

| Question | Rust API |
| --- | --- |
| Which properties occur in the expression? | `metadata().info.returns` |
| Which records participated in row i? | `provenance()[i]` |
| Which typed values supplied each cell? | `trace_row(i)` |
| Which inner expression supplied a referenced property? | `CellBindingTrace::trace_source()` |
| How do the columns and all result rows correspond? | `lineage()` |

Each input segment contains the Nodes, Links and LOAD records in one successful
match. Each binding holds a typed one-row table including structural fields.
A Node variable repeated in a pattern contributes once. Anonymous Links have
distinct slots. A Link has its own string ID, the declared type and a path
in traversal order. Its record preserves the stored source, target and actual
type columns. An optional miss has no Link ID and an empty path.

Each cell trace joins the structural references to the row's aliases and
returns one-element Series for the output and input values. A literal has no
references. A predicate can determine row membership without becoming a
reference in the RETURN expression. A conditional expression lists structural
references from both branches.

### Conditional result paths

With provenance enabled, `runner.trace_row(i)?["usage"].case_path` lists
the WHEN outcomes along the selected path of a conditional result. Each
`Some(true)` follows THEN. `Some(false)` and `None` follow the next WHEN
or the fallback. Nested conditions in the selected arm extend the path.
A true condition can therefore be followed by another test. An empty slice
means no path was captured for that cell.

The plan carries the Boolean columns alongside the result through sorting
and pagination. Equal result values can have different paths. This evidence
describes selection, not physical short-circuit evaluation. The structural
property references still cover every branch. For a captured path,
[`trace_cell_writes(row, column)`](../FLOWQUERY-WRITE-PARITY.md#from-a-return-cell-to-its-writers)
selects the tested predicates and chosen arm when pairing inputs with
their last local writers. Direct scalar WITH aliases retain their original
decision tree across later rebinding.

For `coalesce`, each candidate contributes its own decisions followed
by a presence check. A true check ends the search. A false check moves
to the next candidate. If all candidates are absent, the result is null.
[Selected Nodes and Links](../FLOWQUERY-EXPRESSION-PARITY.md#choosing-a-node-or-link)
carry the same decisions into direct property and entity reads.

This applies to top-level conditional RETURN expressions, including
ordinary Polars ternaries and direct aliases passed through scalar WITH.
For a LOAD property, `trace_source()` exposes the producing cell's path.
A calculation consuming a conditional, a predicate inside a list body
and an aggregate reducing conditional inputs do not inherit a single path.

With a traced Runner, StatementSourceProvider scans retain inner provenance
by graph identity. Ambiguous duplicate virtual IDs are refused. Query-valued
LET and timed refresh retain their producing rows even on ordinary runs, as
in FlowQuery. LOAD preserves the original row index before filtering and
records `let://name`. Records supplied directly through Bindings have no
producer to follow. Shared inner rows and their column maps remain in memory
while a trace or binding refers to them.

A plain Runner exposes structural lineage with empty runtime bindings.
Argument changes, failed runs and cancellation clear the previous trace.
The row sink and collected provenance modes are mutually exclusive. Tracing
retains full input records and can substantially increase memory use. Trace
data belongs to the Runner and binding registry. Path replay does not restore
it. Variable-length hops and persisted traces remain pending.

### UNWIND occurrences

With provenance enabled, each `RowSegment.occurrences` entry records the
UNWIND alias, original zero-based index and typed one-element Series before
downstream rebinding. Nested expansions append entries in clause order.
The source binding retains its original record. In a word count, iterate
`group.rows()` to distinguish repeated words in the same sentence. For
example, `birds sing sing` contributes two occurrences of `sing` at indices
1 and 2 even though the Node summary contains only one sentence.

An expansion after aggregated WITH records its position on the group result.
The group's `rows()` still describes the inputs to the reduction. A position
in a collected list is not necessarily an original input index because
collect drops nulls and may remove duplicates.

### Sorting and selecting rows

ORDER BY sorts the complete rows before exposing the final columns. SKIP and
LIMIT slice values and evidence together. An ORDER BY property is recorded
as a read in statement metadata. It enters a result cell's lineage only if
that cell's expression reads it. The original LOAD index travels with the
record during sorting. At a group boundary each selected group carries its
own ordered input segments. A later sort of groups preserves the order
within each group.

### Ordered evidence for aggregate RETURN and WITH

Following FQ `compute/provenance.ts`, each result exposes a summary and
ordered input segments. `provenance()[i].rows()` yields one segment for an
ordinary projection, every matching row for a group, and zero segments for
an empty global reduction. The summary deduplicates Nodes by alias and ID.
Oculus also uses Link IDs alongside alias and traversal path so parallel
Links remain distinguishable. LOAD occurrences remain separate. For a
multi-row group, look up aliases on each segment with `segment.binding("r")`.

`ColumnKind::Aggregate` identifies the reducer. `trace_row(i)?["total"].inputs`
contains the actual Series fed to that reducer when captured. Each
`CellBindingTrace::input_index` selects the corresponding position. This
works for computed inputs as well as simple properties. Count of a literal
still has an input Series even though it reads no property. Collect skips
nulls in its result, so use the non-null positions in the input Series when
matching output items to segments. The trace records all rows examined by
min and max, including ties and rows that did not supply the extremum.

Hidden binding columns and reducer inputs travel through the same Polars
grouping operation as the results. They are removed from the public Path.
For aggregated WITH, `row.values` keeps the original key and reducer values,
and `row.inputs` keeps the Series for each named reducer. A later scalar
projection may rename a reducer and still expose its inputs. A new computation
over that reducer has its own expression lineage.

After regrouping, `row.groups[i]` is the intermediate group at position `i`
in the outer input Series. Its own `values`, `inputs` and `rows()` identify
the intermediate values and the records they came from. The outer `rows()`
iterates all original segments in group order. Multiple bindings may share
an `input_index`. For example the group counts `[1, 2]` sum to three sentences.
The corresponding source rows have input indices `[0, 1, 1]`. Empty global
reductions preserve the distinction between no intermediate groups and one
intermediate group containing zero source records.

For RETURN DISTINCT and WITH DISTINCT, each unique tuple retains the input
segments of every occurrence. Only the projected values form the key.
Hidden evidence columns never participate in duplicate detection. The
group's `inputs` map contains the repeated key values. With a later reduction,
`groups` distinguishes the unique tuples and `rows()` still identifies all
original matches. For CountDistinct and CollectDistinct, the cell's `inputs`
Series retains duplicates and nulls in their original positions. Its indices
refer to occurrences, so they need not equal positions in a shorter output list.

A downstream LOAD can use `trace_source()` to reach the grouped producer
and continue from each of its contributing records. This adds memory cost
proportional to the number of captured inputs and the width of the records.

The example `dataset_mf_feature_gql_trace` follows an outer decision cell
through the virtual Feature provider and `let://features` to its original
status column. It follows the Link through `let://dependencies` to its
original ID. These are runtime
grounds for the query result. A future HOL proof would additionally need
the premises, inference rule, theory and side conditions licensing a conclusion.

Run `cargo test -p gds --lib collections::dataset::base_frame::compute::provenance_tests`.

## Inspecting RETURN rows as Polars tables

FlowQuery's `compute/runner.ts` attaches a sink to the last RETURN for one run.
In `parsing/operations/return.ts`, each projected row goes to that sink and
bypasses the result buffer. The Rust callback receives a borrowed, one-row
`GDSDataFrame` retaining the projected aliases, types and null values.

```rust,ignore
let count = runner.run_with_row_sink(|row| {
    println!("{}", row.dataframe());
    Ok(())
})?;
```

`run_with_bindings_and_row_sink` accepts a caller-owned registry. Both entry
points use the same lowerer, SourceContext and cleanup as `run`. A successful
sink run returns the number of delivered rows. The Runner retains its plan
for inspection and replay. Its `base()` and `results()` are empty. A later
ordinary run collects a BaseFrame as usual.

The final Path drives a Polars callback sink. A bounded channel holds at most
one pending batch. The calling thread visits rows serially in the order
Polars supplies them. Queries without ordering have no guaranteed sort order.
A callback error or cancellation stops delivery and releases the producer.
Rows already delivered cannot be recalled if execution or cleanup later fails.
LET values and provider scans still materialize, and upstream Polars operators
may buffer data. The channel bound applies only to the output handoff.

Run `cargo run -p gds --example dataset_mf_feature_gql_trace` to inspect a
realized MetaFrame and its character-count Series. Two inner queries over
the Feature dependency graph supply Nodes and Links. The outer query asks
which Features read `chars`, prints one table per dependency and replays the
Path over the captured provider tables. The example uses explicit graph
views and provider adapters. No automatic Component registration is required.

## Query lifetime and provider reads

FlowQuery's `compute/runner.ts` opens a SourceContext per top-level run.
Nested queries borrow it through the resolver or the owner of a provider
read. See `graph/source_context.ts` and `graph/virtual_statement.ts`.
The Rust Runner passes a mutable context explicitly. The same provider
instance opens one read snapshot across LET queries, binding refreshes,
nested StatementSourceProvider scans and the final retrieval.

```rust,ignore
let statement = Statement::new(query, graph.graph_sources().clone())
    .with_node_provider(graph.node_provider())
    .with_link_provider(graph.link_provider());
let mut runner = Runner::new(statement, None);
runner.run()?;
let stats = runner.source_stats();
let base = runner.into_base()?;
```

Here `graph` is a DefaultGraph. Either provider can be specified independently.
Without an override the corresponding local Polars plan stays lazy. A MATCH
with no hops or optional links skips the Link provider. A LOAD reads its
binding and skips both graph providers. Provider reads materialize pages
through SourceAccess before Link lowers the AST. Replaying the result Path
uses those records. Rerunning the Runner opens a fresh context.

The counters describe the most recent attempt, including failed runs. Scans,
pages and rows count provider interactions, so a virtual provider and its
backing provider can each contribute rows for the same logical result.
Sharing a snapshot does not cache scan results. The Runner can use
[shared scan predicates](../FLOWQUERY-SOURCE-PARITY.md#where-on-shared-statement-scans)
and pinned Node lookup. A single MATCH can batch Link expansion when
every hop starts on the same stored side with known IDs. Multiple far
endpoint IDs require one scan-ordered expansion. With both providers,
the Runner can also [derive IDs from filtered Node records](../FLOWQUERY-SOURCE-PARITY.md#link-expansion-from-filtered-node-records)
within one batch, reusing the current snapshot. When a required role is
empty, a [stable Link schema](../FLOWQUERY-SOURCE-PARITY.md#empty-matches-and-link-schemas)
can replace the Link read. Polars still checks the complete expression. Query-wide data caching, automatic graph selection
and incremental provider reads remain pending on this path.

The outer run closes all reads before publishing its BaseFrame. A close
failure fails the run. If execution also failed, its error takes precedence.
Closing cancels outstanding reads while leaving the caller's token available
for reruns. Caller cancellation propagates down to active page iterators.

## Repeated runs and nested LET reads

FlowQuery's `compute/runner.ts` obtains the same Bindings singleton when a
virtual query runs. Oculus gives the current SourceContext the caller's
registry for the duration of one execution. A scope guard returns the
registry on exit, including after a failed query. A subsequent `run()` starts
fresh. A subsequent `run_with_bindings` sees the registry supplied to that
invocation.

A StatementSourceProvider can LOAD tables produced earlier in the same
program. This applies to both Node and Link scans. The nested query resolves
its own dependencies when it runs. A refresh reached through a virtual scan
shares the current cache and cycle guard. The outer statement's metadata
still describes its authored operations. Provider definitions are resolved
at run time and traced through the contributing rows.

The Feature example runs one GQL program over a realized MetaFrame. Its LET
operations read the Feature and dependency tables. A virtual Link scan filters
the dependencies using the current exclusion argument. Excluding short
returns long → chars. Excluding long returns short → chars. The example
checks both the traversal and the original Link identity after each rerun.
It reuses the realized MetaFrame and executes the GQL program afresh.
Replaying a captured Path alone uses the tables from its original execution.

Run the lifecycle tests with
`cargo test -p gds --lib collections::dataset::base_frame::source_tests::runner_lifetime`.

## Ordered binding operations and a final query

[Runner scheduling](../FLOWQUERY-WRITE-PARITY.md#runner-scheduling) adds
concrete changes to this program. Pass an explicit mutable KnowledgeGraph
to `run_on` for in-memory transactions. A failed transactional run discards
the staged plan as well as the result.

FlowQuery permits LET before a final retrieval and rejects intermediate
retrievals. The Rust constructor encodes this subset directly. Each LET runs
a Statement through the same Link, Path and Node machinery as the final query.
Its collected records become available by name to subsequent statements.

```rust,ignore
use gds::collections::dataset::base_frame::compute::{BindingOperation, Runner};

let mut runner = Runner::program(
    [
        BindingOperation::bind("items", select_items),
        BindingOperation::bind("high", filter_items),
    ],
    read_high,
    Some(args),
);
runner.run_with_bindings(&mut bindings)?;
let base = runner.into_base()?;
```

In `compute/program_tests.rs`, the first query returns Item scores 1, 2 and 3.
The second loads items and keeps scores above the minimum argument. The last
loads high and returns its score as answer. A minimum of 1 gives 2 and 3.
Rerunning with 2 gives only 3. Replaying the first BaseFrame's Path still
returns 2 and 3 because LOAD captured a snapshot.

| Rust operation | Effect in execution order |
| --- | --- |
| `BindingOperation::Write(change)` | Stage one graph change in a transactional Runner. |
| `BindingOperation::write_each(name, template)` | Stage [one change per record](../FLOWQUERY-WRITE-PARITY.md#row-driven-writes) from a materialized binding. |
| `BindingOperation::json(name, value)` | Store in-memory JSON for `gql_load`. |
| `BindingOperation::scalar(name, value)` | Store a scalar for `gql_binding(name)`. |
| `BindingOperation::bind(name, query)` | Evaluate eagerly and replace a plain binding. |
| `BindingOperation::refreshable(name, query, ms)` | Evaluate eagerly and register a new timed binding. |
| `BindingOperation::Refresh(name)` | Invalidate a timed value. The next LOAD or row-driven write recomputes it. |
| `BindingOperation::Drop(name)` | Remove the entry if present. |

The Runner refreshes dependencies immediately before each query. A later LET
may depend on an earlier one or replace a value after reading it. Each query
gets a fresh alias scope. Rust metadata combines graph reads and LOAD names
across the program and retains only the final projection. Rust includes labels
inside LET queries even when the TS crawler reports only their property reads.

`run()` creates a fresh registry for the program. `run_with_bindings` uses the
caller's registry. As in FlowQuery, completed binding changes survive a later
failure. An error stops execution and clears the successful result. Only the
final query can publish a plan. Explicit LET evaluations receive the current
arguments. Later timed refresh uses the stored Statement with no arguments,
as in FlowQuery's `graph/bindings.ts`.

The reference operations live in `ref/flowquery/src/parsing/operations` under
`let.ts`, `refresh_binding.ts` and `drop_binding.ts`. Rust requires a final
retrieval. Terminal binding operations, computed scalar LET assignments, textual program
parsing and graph mutation remain outside this implementation.

## Inspecting a statement before execution

`Runner::new` walks the typed query once, following FlowQuery's
`compute/runner.ts` and `parsing/statement_info_crawler.ts`.
`runner.metadata().info` describes the authored query. It remains available
after argument changes, cancellation and failed runs. Lowering still checks
scope, schema and expression validity. Inspecting metadata never executes a
provider or refreshes a LET binding.

For example, the test `runner_metadata_matches_flowquery_before_execution_and_survives_reruns`
compares the Rust result with the structural fields observed in the local
TypeScript Runner for this query.

```cypher
MATCH (a:Item)-[r:USES]->(b:Item)
WHERE a.enabled = true
RETURN b.name AS target, b.score * r.weight + a.score AS weighted, 1 AS k
```

| Output | Kind | Property reads |
| --- | --- | --- |
| target | Property | b.name |
| weighted | Expression | a.score, b.score, r.weight |
| k | Literal | none |

The label-level map records `enabled`, `name` and `score` for Item. The filter
reads `enabled` without contributing it to any output expression. The type-level
map records `weight` for USES. References use sorted sets, so repeated reads of
the same property on one alias appear once. Unlabelled bindings retain their
aliases without inventing a label. As in the reference crawler, Literal means
no property lookup, including an expression over arguments alone.

Rust also tracks LOAD rows as `BindingKind::Record`. The Runner reports
scalar LET, LOAD and row-driven write dependencies through `metadata().binding_names` and keeps a separate
refresh list per statement.
Structural metadata covers the supported row expressions and projections.
Literal values supplied to predicates, virtual source
and schema discovery, and static write counts remain pending.
For executed changes, [write provenance](../FLOWQUERY-WRITE-PARITY.md#write-provenance)
connects each projected field to its producing LET cell when capture is enabled.
Use [`trace_writes(row, alias)`](../FLOWQUERY-WRITE-PARITY.md#from-a-result-to-its-writes)
to follow a final MATCH witness back to the committed operations on that element.
[`trace_property_writes(row, alias, property)`](../FLOWQUERY-WRITE-PARITY.md#last-writer-of-a-property)
selects the last assignment or clear per contributing element.
On a LOAD input, [`trace_source_writes()`](../FLOWQUERY-WRITE-PARITY.md#historical-let-writers)
follows the projection into the writer snapshot of the producing LET.

## BaseFrame handoff to MetaFrame and LogicFrame

Runner now retains the successful BaseFrame, with `base()` / `into_base()`;
`results()` / `into_results()` remain the record-only convenience API. The Node
holds the result, Link holds the query computation, and Path holds its lowered
plan. Argument changes and unsuccessful reruns clear the successful BaseFrame.

`Plan::from_base(base)` continues from the BaseFrame's output Path. MetaFrame
still controls Feature admission and Plan lowering, and LogicFrame::open still
checks that the source appearance matches its Corpus. Subsequent Features and
Plan operations remain above the graph query in the combined Polars plan,
rather than starting from a scan of the collected result. Preview limits the
query output before Feature execution, matching existing Dataset semantics.

This handoff is an executed query snapshot. Replaying the Path does not refresh
LET bindings or re-enter providers; rerun Runner to obtain a fresh query BaseFrame.
The source graph-query AST is not newly persisted as an authored MetaFrame Plan;
existing BaseFrame Path persistence carries the lowered Polars computation.
No GQL Logic registration or full FQ Operation-chain support is implied.

Run the parser-free integration example:

```sh
cargo run -p gds --example dataset_bf_path_query
```

The example follows `REFERENCES` links between Corpus documents, binds the
matched documents back to their source evidence, then uses Features to filter
the notes. It opens a LogicFrame and replays the combined Path.
`compute/frame_tests.rs` checks the full handoff, replay, source identity
refusal, and Preview behavior.


## Small authoring helpers

`dsl::functions::graph::{node, outgoing, incoming, matching}` construct the
existing NodePattern, LinkPattern and AstNode values. `with_label`, `with_type`
and existing property constraints refine them. `gql_return!` only expands into
`Property::new(...).alias(...)` and `AstNode::returning(...)`:

```rust,ignore
let query = matching(node("a"), [outgoing("r", node("b"))]);
let query = gql_return!(query; b.fileid as fileid, b.text as text);
let base = Statement::new(query, sources).run_base(None, None)?;
```

Use the typed methods directly for dynamic property names and aliases.
`Statement::run_base` delegates to the same Runner as `Statement::run`; both
preserve argument and cancellation handling. The explicit binding-registry
path remains `Runner::run_with_bindings` followed by `into_base`.

Computed RETURN and Boolean WHERE now use graph-qualified native Polars row
expressions through this same Runner. See `../FLOWQUERY-EXPRESSION-PARITY.md`.

## Inline fixed-hop expansion

The [Studio Directory](http://localhost:3000/catalog?view=gql)
provides a reproducible question. Which methods belong to each installed
Plugin? Choose **Try two hops**, then **Collect**.

```gql
MATCH (s:Application)-[a:CONTAINS]->(p:Plugin)-[b:CONTAINS]->(m:Method)
RETURN p.name AS plugin, m.key AS method, m.id AS path
```

The [inline adapter](../../../../applications/collections/direct/baseframe.rs)
accepts a validated KnowledgeGraph with up to 1,000 Nodes and 1,000 Links,
eight fixed directed hops, 32 projected fields and 1,000 result rows. These
are local execution limits. They do not apply to the general Statement API
or FlowQuery's live traversal.

**Why the old bound failed.** At the Pinakes checkpoint, 53 Links connected
one application to 13 Plugins and those Plugins to 40 methods. The old
two-hop gate treated every pair of Links as a candidate. The actual counts
were 13 and 40. The first Link must end where the second begins.

**How admission works.** [KnowledgeGraph::check_match_expansion](../gql_match.rs)
uses the existing Node constraints, effective Link type and stored endpoint
direction. Start each matching Node with multiplicity one. For every eligible
Link whose next endpoint matches its Node pattern, add the count at its
anchor to the count at that endpoint. Carry these totals into the next step. Parallel
Links contribute separately. A step above 1,000 candidates fails before the
Statement joins. The error identifies the first offending hop. No rows are
silently dropped. Zero or one hop already fits by unique Node identity and
the input table bounds.

This is a conservative bound on logical path prefixes. Namespace agreement,
repeated Node equality and Link uniqueness can discard
candidates. For example, a walk out and back over 40 Links into one hub
produces 1,600 candidates. Pinning the starting leaf leaves 40 candidates
and 39 distinct-Link matches. Admission neither changes traversal order nor
predicts physical memory use. The Runner still builds the Polars plan,
collects the table and captures its witnesses.

**Reference and checks.** [FlowQuery Pattern](../../../../../../ref/flowquery/src/graph/pattern.ts)
and [Relationship](../../../../../../ref/flowquery/src/graph/relationship.ts)
supply the traversal and uniqueness semantics. For the local comparison,
register each Directory label as an in-memory Node source and each CONTAINS
endpoint pair as a relationship source. Map source and target to left_id
and right_id, retaining each Link id. Project a.id and b.id alongside the
three fields above. With the declarations from `22bd209` and the new
expansion check, all 40 tuples agreed with the Studio rows and Rust bindings
as multisets. This comparison used the checkout of FlowQuery directly.
The budget policy belongs to Organon.

The Rust test `directory_prefixes_preserve_parallel_witnesses_and_replay`
uses two parallel Links a and b to the same Plugin and a shared final Link c.
The reference returned (a, c) and (b, c) for pageRank. A Link of type OTHER
must stay out of the result. The test checks the witnesses and replays the
Polars Path. [Transport tests](../../../../../tests/baseframe_tsjson.rs)
exercise sparse, dense, reversed and empty walks. An eight-hop walk over
a chain of 999 Links returns one row from its pinned start. Three layers
of ten parallel Links produce 1,000 distinct binding tuples. Adding just
one Link to the last layer raises that count to 1,100 and fails at hop three.

```sh
cargo test -p gds --lib directory_prefixes_preserve_parallel_witnesses_and_replay
cargo test -p gds --test baseframe_tsjson
```

## Target filtering before expansion

In [Directory Entries](http://localhost:3000/catalog?view=gql),
choose **Find collect** and **Collect**.

```gql
MATCH (s:Application)-[a:CONTAINS]->(p:Plugin)-[b:CONTAINS]->(m:Method {name: "collect"})
RETURN p.name AS plugin, m.key AS method, m.id AS path
```

The inline [BF reader](../../../../../../model/src/sdsl/baseframe/gql.ts)
translates each field into a typed equality on the Node. The equivalent
BF call is `node("m").with_label("Method").with_property("name", "collect")`.
Rust checks each literal against the source column and passes it to
[NodePattern](../gql_ir.rs). All constraints must hold on the same row.
Strings, safe i64 integers, f64 numbers, booleans and null are supported.
The inline adapter rejects missing columns, duplicate constraints and
incompatible types. Its existing `id` syntax still selects graph identity.
[FlowQuery Node](../../../../../../ref/flowquery/src/graph/node.ts) distinguishes
identity from a stored property named id. Its record matcher treats a
missing property as a miss. The inline adapter checks its schema earlier.

**Joining the target first.** In [lower_pattern](../gql_match.rs), a
constrained second or later hop joins the Links to the filtered target
Nodes before attaching that pair to the incoming rows. Both joins preserve
left then right order, so results still follow prefix, Link and target order.
The first hop already fits the inline Link bound. The admission check uses
the same Node matcher and counts only Links with eligible destinations.
Unique Node ids in the validated inline graph make membership sufficient.
The check keeps every parallel Link. A later hop cannot rescue an earlier
step that already exceeded the budget.

**Check the boundary.** In `target_constraints_narrow_a_hub_before_expansion_in_either_direction`,
40 leaves share a hub. Selecting one leaf by id, label or Boolean property
on the return hop gives 40 candidate pairs and 39 distinct-Link results.
Selecting the other 39 leaves gives 1,560 pairs and fails. The Directory
replay test limits two parallel prefixes to pageRank, excludes wcc and
checks the ordered witnesses and the replayed Path fingerprint.

Using the in-memory providers from the [FlowQuery uniqueness tests](../../../../../../ref/flowquery/tests/graph/uniqueness.test.ts)
on the same 40-method Directory, the reference Runner and `tsjson_cli`
agreed on all five collect paths, all five compile paths and zero paths
for noSuchMethod. The comparison included both Link ids and checked each
against the Rust bindings. These counts describe this installation.
