# FlowQuery parity roadmap

**[BaseFrame GQL upgrade tracker](FLOWQUERY-TRACKER.md)** groups the files by
module and separates FlowQuery and openCypher 9 gaps. Update the tracker
for current work. Steps 1–17 below record earlier passes, including example
commands from those checkouts.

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

## 11 · Inline fixed-hop expansion

The [Pinakes example and limits](compute/FLOWQUERY-COMPUTE-PARITY.md#inline-fixed-hop-expansion)
connect Studio's typed MATCH to a Rust Statement. The former 31-Link gate
rejected the Directory before matching. The inline adapter now checks each
hop against the actual graph. A complete Directory walk agrees with the
FlowQuery reference on method paths and both Link identities.

## 12 · Target Node filters

[Target filtering before expansion](compute/FLOWQUERY-COMPUTE-PARITY.md#target-filtering-before-expansion)
connects a Directory property map to the same Node constraints in the
admission check and the Polars joins. The Studio example finds the five
Frames that declare a method named collect. The hub test shows when a
target filter allows a previously rejected walk. Parallel witnesses,
repeated Node bindings and replay remain covered.

## 13 · WHERE across bindings

[Inline WHERE comparisons](FLOWQUERY-EXPRESSION-PARITY.md#inline-where-comparisons)
connect the Studio GQL reader and BF scripts to the Kernel's existing
`where_expr` operation. The [Shared methods study](http://localhost:3000/catalog?view=gql&query=shared)
compares two Method names and preserves the four Links behind each row.
Admission still counts path prefixes before WHERE.

## 14 · DISTINCT, ORDER BY and LIMIT

[Ordered Directory results](FLOWQUERY-EXPRESSION-PARITY.md#ordered-directory-results)
connect the inline query to the Kernel's existing projection, grouping,
stable sort and limit operations. [Distinct Plugins](http://localhost:3000/catalog?view=gql&query=distinct)
returns three Plugin names and retains the two contributing paths for each.
Selecting a path shows the original method identities and predicate values.

## 15 · Grouped WITH and COUNT

[Method counts](http://localhost:3000/catalog?view=gql&query=counts)
groups the Step 13 walk by Plugin name. Select a number to inspect the
group key, each count input and the original paths. The Agent checks the
Kernel result against the Plugin declarations.
[Inline grouped WITH](FLOWQUERY-EXPRESSION-PARITY.md#inline-grouped-with)
defines the scope. [Exemplar 034](../../../../Doctrine/EXEMPLARS/dataset/034-baseframe-gql.md#in-studio-what-does-the-2-mean)
asks what counts as one observation.

## 16 · RDF into native BaseFrame GQL

The Kernel [RDF importer](rdf.rs) reads a single N-Triples or Turtle graph
through Sophia. The result is an Organon KnowledgeGraph. The existing GQL
Runner handles matching, grouping, provenance and Path replay.

| RDF input | BaseFrame representation |
| --- | --- |
| Subject or object | One Node per distinct term. The label is Iri, BlankNode or Literal. |
| IRI or blank node | The value column holds the full IRI or graph-local blank node identifier. |
| Literal | The value column keeps the lexical form. Datatype and language have separate columns. |
| Predicate | The full IRI becomes the Link kind, including for rdf:type. |
| Triple | One directed Link from subject to object. Repeating a triple adds no observation. |

Node and Link IDs are local to the import. Resolve terms by their RDF fields
when comparing graphs. Parsing is incremental and the graph is materialized
in memory. Use a bounded sample of complete records for large exports.

Run the [BIBFRAME RustScript](../../../../examples/dataset_bf_rdf.rs) from the
Organon root. The same GQL pattern runs on the small Turtle example and on
the [Library of Congress Hubs sample](https://id.loc.gov/download/#hubs).
Use `--parquet` to read the saved Node and Link tables directly.

```sh
cargo run --locked -p gds --example dataset_bf_rdf
cargo run --locked -p gds --example dataset_bf_rdf -- --parquet
```

To rebuild both fixtures, place the bounded N-Triples sample described below in
`gds/fixtures/collections/dataset/baseframe/hubs-sample.nt` (ignored by Git).
Run `cargo run --locked -p gds --example dataset_bf_rdf -- --record`.
This overwrites `hubs.nodes.parquet` and `hubs.links.parquet` in the same
folder, reloads them, checks both tables against the import and runs GQL.
Use `-- -` instead to query N-Triples from stdin without writing fixtures.

Which contributions count? Start at the IRI for bf:Hub, follow rdf:type
backwards, then follow bf:contribution and bf:agent forwards. The example
groups the resulting paths by Agent and checks each count against its
contributing bindings. In the built-in graph Astra contributes to a Hub and
a Work. Only the Hub contributes to Astra's count. Remove the type constraint
to see why that first step matters.

### Hubs sample check

The [N-Triples archive](https://id.loc.gov/download/resources/hubs.bibframe.nt.gz)
served on 2026-12-24 had ETag `7ef1efa8471927f83903846e91b07875-200`.
The saved sample uses the first 12 MiB (bytes 0 through 12582911).
For each compressed prefix, decompress incrementally and keep the text through
the last complete `# END` line. This excludes any incomplete Hub record.

| Compressed prefix | Hubs | Nodes | Distinct Links | Contribution paths | Agents |
| --- | ---: | ---: | ---: | ---: | ---: |
| 256 KiB | 453 | 10,552 | 23,629 | 329 | 319 |
| 2 MiB | 3,591 | 82,284 | 189,886 | 2,668 | 2,487 |
| 12 MiB | 21,809 | 479,847 | 1,143,853 | 15,974 | 13,755 |

All three runs agreed with a separate count by Agent from the distinct
source triples. The 12 MiB run took about 39 seconds in a local debug build
including import, GQL, witness checks, replay and output. These samples
exercise the native Runner. The Studio inline limits remain unchanged.

### Pinakes Studio

[BIBFRAME](http://localhost:3000/baseframe?study=bibframe) reads a compressed
recording of the same Runner. [The recorder](../../../../examples/support/bibframe.rs)
uses the original Node and Link IDs for every witness. The path study
retains the first matched title for display. The catalog starts from all
21,809 typed Hubs, independently of contribution matches. The recorder
preserves titles and variants, language, identifiers, MARC headings,
citations and associated resources. Studio indexes the incoming direction
of a relationship only when the linked Hub also exists in the sample.
The source tables and grouped result supply the three schema profiles.
The Studio action compares a fresh `--studio` run with the recording.

To refresh the recording after changing either Parquet fixture, run from the
repository root and review the [Studio study](../../../../../model/examples/studio/README.md#bibframe--follow-a-contribution).

```bash
set -eo pipefail
cargo run --locked -p gds --example dataset_bf_rdf -- --studio | gzip -n > target/hubs.study.json.gz
cp target/hubs.study.json.gz gds/fixtures/collections/dataset/baseframe/hubs.study.json.gz
```

## 17 · Count paths and distinct Hubs

[BaseFrame Studies](http://localhost:3000/baseframe?study=studies) compares
two projections of the same walk in [RustScript](../../../../examples/dataset_bf_rdf.rs).
The first groups by Agent and counts contributing paths. The second uses
`with_distinct` on Agent ID and Hub ID before counting Hubs per Agent.
The 12 MiB sample yields 15,974 paths and 15,659 distinct Agent–Hub pairs.
The counts differ for 234 of 13,755 Agents. The pair total counts a Hub
once per associated Agent, so it cannot serve as the graph's Hub count.

The recorder checks each group against the first Runner's original
bindings. For each BaseFrame it reads the Node schema, Link operations
and Path plan, then collects the Path and compares its fingerprint with
the result Node. Use the Step 16 recording command for both queries.

In [HOL Light](../../../../examples/dataset_bf_identity.ml), load
`#use "gds/examples/dataset_bf_identity.ml";;` from the Organon root.
`BF_IMAGE_COUNT` proves that the image of a finite set has at most as
many members as the domain, with equality exactly for an injection on
that domain. The theorem assumes a set of distinct inputs. Studio checks
path identity by the ordered triple of Link IDs within each Agent group.
The Rust and TypeScript implementations remain subject to testing.
