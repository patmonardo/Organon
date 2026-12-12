# FlowQuery parity roadmap

The BaseFrame Kernel uses the TypeScript implementation in `ref/flowquery`
as a behavioral reference. For each step, compare the authored Rust query,
the rows and witness evidence produced by the Kernel, and the result of
replaying the Polars Path. Each linked note records the supported subset.
A working example does not establish full language parity.

## BaseFrame

| Step | Area | Current implementation | Next question |
| --- | --- | --- | --- |
| 1 | [Compute](compute/FLOWQUERY-COMPUTE-PARITY.md) | Runner, ordered programs, metadata and runtime provenance | Which remaining operation boundaries need streaming or cancellation? |
| 2 | [Expressions](FLOWQUERY-EXPRESSION-PARITY.md) | Scalar and collection expressions, grouping, correlated subqueries and local pages | Which remaining expression gaps block a concrete NLP query? |
| 3 | [Bindings](FLOWQUERY-BINDINGS-PARITY.md) and [LOAD](compute/FLOWQUERY-LOAD-PARITY.md) | Scalar and query LET, refresh, record, JSON and row-driven local file LOAD | Which further LOAD sources belong behind a provider? |
| 4 | [Data](FLOWQUERY-DATA-PARITY.md) | Eager Path catalog resolution, qualified definitions, caller arguments, query-local cache, virtual row provenance and correlated reads within and between clauses | Which dependent reads can providers batch without losing witnesses? |
| 5 | [Sources](FLOWQUERY-SOURCE-PARITY.md) | Batched fixed hops, live variable ranges, filtered prefetch, bounded caching, endpoint planning and WHERE pushdown for live MATCH and shared Statement scans, including ordered multi-ID expansion and [anchors from filtered Nodes](FLOWQUERY-SOURCE-PARITY.md#link-expansion-from-filtered-node-records) | The [empty MATCH checkpoint](FLOWQUERY-SOURCE-PARITY.md#empty-matches-and-link-schemas) closes this pass. How should nested MATCH operations share reads? |
| 6 | [Virtual graph elements](FLOWQUERY-VIRTUAL-PARITY.md) | [Virtual Nodes from multiple labels](FLOWQUERY-VIRTUAL-PARITY.md#one-virtual-node-table-per-statement) and [virtual Link chains](FLOWQUERY-VIRTUAL-PARITY.md#virtual-link-chains) through statement-backed providers | [Endpoint-specific definitions](FLOWQUERY-VIRTUAL-PARITY.md#one-link-type-with-different-endpoints) close this pass. How should a single ambiguous hop combine candidates? |
| 7 | [Writes](FLOWQUERY-WRITE-PARITY.md) | In-memory graph transactions, row-driven changes and [recursive provenance](FLOWQUERY-WRITE-PARITY.md#walking-a-cell-back-to-its-inputs) | Paused for Component review. Provider writes and durable transactions remain outside this pass. |

## Reading the Kernel at the Step 7 checkpoint

Start with one question. Which Token supplied the form on a HAS_LEMMA Link?

1. [Runner](compute/runner.rs) runs a LET over Token rows. [Row-driven writes](compute/write_rows.rs) use those rows to fill the Link's endpoints and properties.
2. [FrameTransaction](write_set/apply.rs) applies changes to private Node and Link tables. The final MATCH reads those tables before commit.
3. [Statement MATCH](gql_match.rs) builds a lazy Polars query. The Link Component holds that computation, the Path Component holds its plan, and the Node Component holds the collected result table.
4. [Provenance](compute/provenance.rs) connects the returned form to the property writer and its earlier Token row. This optional evidence belongs to the Runner and captured bindings. Replaying the Path collects the query result without rerunning the write program.

Read [the Token example and assertions](compute/program_tests.rs) starting at
`let_records_materialize_lemma_links_in_one_program`. The test
`snapshot_keeps_row_driven_writer_and_its_source_after_replacement` follows a
saved value after the live property changes.

## Steps 2 through 5

The expression pass reaches [local ordering and pagination](FLOWQUERY-EXPRESSION-PARITY.md#local-ordering-and-pagination).
The [limits](FLOWQUERY-EXPRESSION-PARITY.md#limits) remain open. Step 3 has begun with [scalar LET reads](FLOWQUERY-BINDINGS-PARITY.md#scalar-let-reads).
The [JSON LOAD example](compute/FLOWQUERY-LOAD-PARITY.md#in-memory-json-load) now traces token occurrences to the original array positions.
[Local file LOAD](compute/FLOWQUERY-LOAD-PARITY.md#local-files) extends the same trace through a query LET to a file URI.
[Parameterized file sources](compute/FLOWQUERY-LOAD-PARITY.md#parameterized-file-sources) reuse one Runner across corpora.
[Computed file paths](compute/FLOWQUERY-LOAD-PARITY.md#computed-file-paths) can use scalar LET values during refresh.
[Row-driven file LOAD](compute/FLOWQUERY-LOAD-PARITY.md#row-driven-file-load) preserves both the catalog position and the selected file row.

Step 4 now covers [Path catalog resolution](FLOWQUERY-DATA-PARITY.md#catalog-resolution-for-path), including repeated local IDs across graphs.
[Virtual arguments](FLOWQUERY-DATA-PARITY.md#pattern-properties-as-virtual-arguments) connect scalar MATCH properties to definition reads.
[Caller arguments](FLOWQUERY-DATA-PARITY.md#caller-arguments-in-path) let Path reuse a pattern across executions.
[Virtual row provenance](FLOWQUERY-DATA-PARITY.md#virtual-row-provenance) follows each matched Node or Link back to its producing row.

[Correlated MATCH clauses](FLOWQUERY-DATA-PARITY.md#correlation-between-match-clauses) pass properties from an incoming Node or Link into a later Path.

[Dependencies within one MATCH](FLOWQUERY-DATA-PARITY.md#dependencies-within-one-match) let each Node or single Link guide later reads in the same chain.

Step 5 begins with [fixed-hop provider reads](FLOWQUERY-SOURCE-PARITY.md#fixed-hop-provider-reads) on the live Path cursor.
[Anchor batching](FLOWQUERY-SOURCE-PARITY.md#anchor-batching) shares reads across starting Nodes and preserves each occurrence.
[Bounded resolver caching](FLOWQUERY-SOURCE-PARITY.md#bounded-resolver-cache) reuses completed reads across overlapping batches.

The Step 5 Statement Runner pass closes with [typed empty Link tables](FLOWQUERY-SOURCE-PARITY.md#empty-matches-and-link-schemas).
[Remaining source work](FLOWQUERY-SOURCE-PARITY.md#remaining-source-work) stays separate from the virtual graph work.

Step 6 covers explicit catalog binding for virtual Nodes and typed Link chains, including repeated types with different endpoints. Step 7 pauses after [recursive property tracing](FLOWQUERY-WRITE-PARITY.md#walking-a-cell-back-to-its-inputs) over an in-memory KnowledgeGraph.

Run these from the repository root to revisit the checkpoint.

```sh
cargo test -p gds --lib collections::
cargo run -p gds --example dataset_bf_path_gql_graphs
cargo run -p gds --example dataset_bf_path_gql_arguments
cargo run -p gds --example dataset_bf_path_gql_correlated
cargo run -p gds --example dataset_bf_path_gql_dependent
cargo run -p gds --example dataset_bf_path_gql_let
cargo run -p gds --example dataset_bf_path_gql_json
cargo run -p gds --example dataset_bf_path_gql_file
cargo run -p gds --example dataset_bf_path_gql_catalog
cargo run -p gds --example dataset_bf_path_gql_order
cargo run -p gds --example dataset_bf_path_gql_scope
cargo run -p gds --example dataset_bf_path_gql_exists
```

## Component reviews after Step 7

Step 10 closes the first ten-step review. The
[Component architecture review](FLOWQUERY-COMPONENT-REVIEW.md) compares live
Token-to-Lemma walks with Statement witnesses and replay. The Kernel keeps
the fixed-hop Statement subset and the richer live Path cursor separate.
The remaining gaps below are candidates for a later pass.

| Step | Existing behavior | Review result |
| --- | --- | --- |
| 8 · [Node](../node/FLOWQUERY-PARITY.md) | [Live matching](../node/component.rs) supports any/all labels. [Statement matching](../node/object.rs) accepts one pattern label and handles scalar or list-backed labels. | Scan, lookup and Polars agree on the [identity and property cases](../node/component.rs). A separate user property named `id` remains open. |
| 9 · [Link](../link/FLOWQUERY-PARITY.md) | [Live claims](../link/component.rs) and [fixed-hop joins](gql_match.rs) compare namespace, type and ID. | [Scoped return walks](../path/tests.rs) and [type fallback](../link/object.rs) cover this pass. Virtual unions still require unique IDs. |
| 10 · [Path](../path/FLOWQUERY-PARITY.md) | [Path](../path/component.rs) exposes live pattern traversal through `next_match` and deferred plan execution through `collect`. Variable ranges already run on the live side. | [Repeated inputs and OPTIONAL misses](FLOWQUERY-COMPONENT-REVIEW.md#10--path-owns-traversal-state-and-plan-replay) close this pass. Replay preserves the live cursor. |

The most sensitive boundary is the mapping from graph aliases to physical
Polars columns. [MATCH](gql_match.rs) assigns prefixes such as `n0` and `l0`.
[Capture](compute/provenance.rs) uses those prefixes to recover witnesses.
Changing the naming or endpoint conventions requires checking both places.
The property writer index also relies on graph kind and ID within a single
local graph. Explicit provider identities stay outside it. Keep these checks
in BaseFrame while reviewing the Components.
