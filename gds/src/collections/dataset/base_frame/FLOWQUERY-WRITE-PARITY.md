# FlowQuery WriteSet

Layer: Kernel. Target: conceptual validity and empirical adequacy. Ordered
changes and explicit outcomes preserve reflexive consistency; pending batches
and reference resolution mediate between query clauses and a backend.

Source: `ref/FlowQuery/src/graph/write_set.ts`.
Implementation: `write_set.rs`, `write_set/apply.rs` and their tests.

| FlowQuery | Rust |
| --- | --- |
| WriteRequest / TransactionRequest / WriteResult | Versioned, serializable write, commit/rollback envelopes and result values |
| WriteBackend / sameBackend | Shared backend function identity plus graph mode and canonical argument values; graph names can share a backend |
| WriteRoute | Backend, transaction capability, graph name and definition endpoint namespaces |
| route | Reject a second backend; accumulate transaction capability across routes |
| ref / refs | Query-local temporary IDs `$1`, `$2`, … |
| add / changes / pending / takePending | Full ordered history and a separate unsent batch; resolve IDs from earlier responses without rewriting history |
| markDeleted | Deduplicate entity deletions within an explicit kind/namespace |
| bind / absorb | Rebind IDs once, merge backend IDs and sum counters |
| replaceRefs | Recursively resolve issued refs in nested arrays/maps and scalar values, leaving keys and unknown strings unchanged |

Backend identity is an explicit shared Rust token, corresponding to TS
functionClass identity. It does not execute a function. Values use JSON;
undefined, bigint, Date, callable values and host-object identity are outside
this slice. Numeric canonicalization follows JS double identity, including
1 versus 1.0 and negative zero. Large JSON integers outside JS's exact range
therefore must not be treated as distinct numeric identifiers; use strings.
Rust validates a change's object/string `op` envelope at insertion; individual
operation fields remain the clause executor/backend's responsibility. Frame
persistence remains Polars-based; JSON here represents the runtime request
contract, not a new persisted Frame format.

Tests cover the create-Node/create-Link sequence with IDs from an earlier
batch, backend routing refusal, transaction capability accumulation, delete
deduplication, single rebinding, accumulated counters, nested result replacement
and request envelopes. Corresponding scenarios were also executed directly
against the local TypeScript reference.

## Application to Dataset graph Frames

`WriteSet::apply_to(&mut KnowledgeGraph)` now applies one complete batch in RAM.
Node and Link DataFrames are the authority; there is no second row store. A
staged batch shares the starting Polars column buffers. Column expressions,
appends and filters produce changed Frames; this is not a promise of zero-copy
mutation. `KnowledgeGraph::new` validates the final identity/endpoint relation
and rebuilds ID/adjacency indexes before publication. If any operation fails,
the published graph, pending batch, IDs, statistics and rebind callbacks are
unchanged. Snapshots and sources taken before publication retain their old
Frames; a new query should obtain fresh sources from the updated graph.

The application supports create/merge Nodes and Links, set/replace properties,
add/remove labels, plain/detach Node deletion and Link deletion. New IDs are
UUID strings to match the existing graph Frame schema. Labels may be lists;
the existing GQL matcher now recognizes list labels as well as scalar metadata.
Flat properties support strings, booleans, integers, floats and null (removal
is represented by a null cell). Reserved metadata properties and nested values
are refused. This does not solve the existing absent-versus-null distinction
or per-record heterogeneous property types. Merge keys must be non-null scalars.
Existing column types are preserved; incompatible casts/fractional truncation
are refused. The current slice serves one default graph and refuses cross-graph
endpoints and routed backends rather than silently applying them locally.

This entry point takes a fresh, undrained WriteSet and completes it in one call.
On success, `sent` and `committed` mean publication in RAM; they do not claim
disk durability. Saving the resulting Dataset Frames is still explicit and can
be done separately through the existing Polars/Parquet IO. No file is written
per graph record. Use a new WriteSet for the next application batch.

## Provider execution boundary

The collector does not dispatch backend requests.
`sent`, `committed`, `transactional`, `per_row` and `routes` retain upstream's
executor-facing state. A collected `result()` does not assert successful commit.
The Runner/SourceContext integration and `parsing/operations/write.ts` machinery
(write routing, flush, commit, rollback, cancellation and read-cache invalidation)
remain unported. In particular, `take_pending` drains a batch just as upstream
does; an executor must abort/rollback on a failed send rather than silently
continuing. No provider's writable/transactional flags were changed.

The direct Frame application does not wire the experimental Parquet
NodeStore/LinkStore into WriteSet. The adopted direction keeps Dataset Frames
in memory, applies batches there, and persists snapshots as a separate step.
No SQLite or other storage engine was introduced.

Run:

```sh
cargo test -p gds --lib collections::dataset::base_frame::write_set
cargo run -p gds --example dataset_bf_path_gql_write_set
```

Upstream MIT notice: `FLOWQUERY-LICENSE`.
