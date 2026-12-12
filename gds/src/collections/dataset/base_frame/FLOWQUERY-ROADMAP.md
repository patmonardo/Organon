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
| 5 | [Sources](FLOWQUERY-SOURCE-PARITY.md) | Provider requests, reads and snapshots | Which source reads can be deferred while preserving one query context? |
| 6 | [Virtual graph elements](FLOWQUERY-VIRTUAL-PARITY.md) | Explicit registration and statement-backed providers | How should the catalog select a virtual definition? |
| 7 | [Writes](FLOWQUERY-WRITE-PARITY.md) | Write sets and in-memory batch application | Which transaction guarantees can a provider supply? |

## Steps 2 through 4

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

8. [Node](../node/FLOWQUERY-PARITY.md) — compare label and identity matching in the Component and Statement paths.
9. [Link](../link/FLOWQUERY-PARITY.md) — check endpoints, property constraints and uniqueness across traversals.
10. [Path](../path/FLOWQUERY-PARITY.md) — compare graph walks, provider traversal and replay of deferred computations.
