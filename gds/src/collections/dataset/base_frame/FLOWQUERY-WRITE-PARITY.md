# FlowQuery WriteSet

Layer: Kernel. Target: conceptual validity and empirical adequacy. Ordered
changes and explicit outcomes preserve reflexive consistency; pending batches
and reference resolution mediate between query clauses and a backend.

Source: `ref/flowquery/src/graph/write_set.ts`.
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

## Read your writes in RAM

`WriteSet::begin_on` opens a `FrameTransaction` over one in-memory
KnowledgeGraph. It follows the flush, commit and rollback lifecycle in
`ref/flowquery/src/parsing/operations/write.ts`. The caller chooses the
read boundaries explicitly. `apply_to` uses this same path for one batch.

```rust
let mut writes = WriteSet::default();
let mut tx = writes.begin_on(&mut graph)?;
let token = tx.new_ref();
tx.add(json!({"op":"createNode", "ref":token, "label":"Token",
              "properties":{"text":"ran"}}))?;
let tokens = gql_return!(matching(node("t").with_label("Token"), []); t.id as id);
let staged = tx.read(tokens, None)?;
let lemma = tx.new_ref();
let analysis = tx.new_ref();
tx.add(json!({"op":"mergeNode", "ref":lemma, "label":"Lemma",
              "key":{"text":"run"}}))?;
tx.add(json!({"op":"createRelationship", "ref":analysis,
              "type":"HAS_LEMMA", "start":token, "end":lemma}))?;
let outcome = tx.commit()?;
```

- `flush()` applies only the new changes, validates the staged graph and
  returns the cumulative provisional IDs and counters. Later batches can
  use previously issued references in properties as well as endpoints.
  The authored log keeps the original references.
- `read(ast, args)` flushes first and executes a fresh Statement over the
  latest private Frames. Earlier results and pre-transaction sources retain
  their own snapshots. Reads do not share the Runner’s LET registry or caches.
- `commit()` flushes the remaining changes, checks cancellation and publishes
  the validated graph. Only then do ID callbacks run. Callbacks should be
  infallible because their external effects cannot be rolled back.
- `rollback()` or dropping an uncommitted transaction discards the staged
  graph and restores the original pending changes and reference counter.
  A failed add, flush or read prevents commit even if its error was handled.
  `tx.signal().cancel()` requests cancellation. Checks occur between changes,
  during Statement execution and before publication.
- The transaction borrows the graph exclusively. It provides neither
  concurrent database isolation nor durable storage. The runnable example
  compares the staged and published Model–Feature query, then saves and
  reopens explicit Parquet snapshots.

## Runner scheduling

`BindingOperation::Write` takes a concrete WriteSet change. The Runner
collects adjacent changes in order and flushes them before each query LET
and the final retrieval. This follows the statement boundaries in
`ref/flowquery/src/compute/runner.ts`. A fresh transaction belongs to one
call to `run_on` or `run_on_with_bindings`.

```rust
let tokens = gql_return!(matching(node("t").with_label("Token"), []); t.text as form);
let select = Statement::new(tokens, graph.sources());
let mut runner = Runner::program([
    BindingOperation::Write(json!({"op":"createNode", "ref":"$t",
        "label":"Token", "properties":{"text":"ran"}})),
    BindingOperation::bind("first", select.clone()),
    BindingOperation::Write(json!({"op":"setProperties", "target":"$t",
        "label":"Token", "properties":{"text":"runs"}})),
], select, None).with_provenance();
runner.run_on_with_bindings(&mut graph, &mut bindings)?;
```

The first binding contains “ran”. The final result and its replayable Path
contain “runs”. The program declares temporary IDs in its `ref` fields.
A later batch can reuse a declared dollar-prefixed ID in a property.
`runner.write_result()` exposes the committed IDs, operation counts and
original changes. It returns None after failure or a run without writes.

Direct query LETs and the final Statement read the graph passed to
`run_on` in place of their local graph plans. Explicit providers keep
their own sources. A refreshable LET retains the Statement snapshot it
received at registration. Existing bindings and virtual definitions keep
their own scopes. This API does not redirect provider writes.

The Runner stages caller bindings alongside the graph. Collection,
provenance capture, context closure and cancellation checks precede commit.
Failure discards private changes and binding updates and clears the
Runner’s results, provenance, write outcome and replay plan. Ordinary
`run`, `run_with_bindings` and row sinks reject programs containing writes
before the first operation. External provider effects are outside this
in-memory transaction.

## Row-driven writes

A record-valued LET can compute one analysis per Token. Project a unique
temporary reference as `analysis`, the Token and Lemma IDs as `token` and
`lemma`, and the inflected word as `form`. Follow the LET with this operation.

```rust
BindingOperation::write_each("tokens", json!({
    "op": "createRelationship",
    "type": "HAS_LEMMA",
    "ref": {"$column": "analysis"},
    "start": {"$column": "token"},
    "end": {"$column": "lemma"},
    "properties": {"form": {"$column": "form"}}
}))
```

The Runner materializes the binding once and checks column names even
for zero rows. Each singleton `{"$column": "name"}` reads a scalar from
the same row. The operation name must be a literal string. Calculate
expressions in the query projection. For JSON input, use LOAD in a LET
to produce records first. Ordinary temporary reference resolution applies
to the expanded changes, including strings in properties.

Rows stage in frame order. An empty frame contributes no changes. A bad
endpoint in any row aborts the whole program. The final query can traverse
both Links from “runs” and “ran” to “run”. Its provenance identifies those
Links, while `write_result().changes` retains the expanded changes in order.

## Write provenance

With `Runner::with_provenance()`, each committed change at index `i` has
an entry at `runner.write_provenance()[i]`. The final query can reorder
or omit Links, so its result row numbers cannot serve as change indices.
Use `write_result().ids` to look up a created Link by its change's `ref`.

For the Token example, follow the first Link's surface form into its LET.

```rust
let origin = &runner.write_provenance()[0];
let input = origin.input.as_ref().unwrap();
assert_eq!(&*input.binding, "tokens");
assert_eq!(input.row, 0);
assert_eq!(input.column("/properties/form"), Some("form"));
let cell = input.trace_field("/properties/form")?.unwrap();
let token = &cell.bindings[0].binding;
assert_eq!(token.id.as_deref(), runner.write_result().unwrap().changes[0]["start"].as_str());
```

Operation positions count from zero and include non-writing operations.
A direct Write has an operation position and no row input. For a row-driven
write, the binding name, materialized row position and projected columns
survive replacement or DROP. The referenced Series are shared across rows.
JSON pointers address the expanded change before temporary ID resolution.
A literal field has no input column. Caller records without captured query
evidence still have row and column positions, but no upstream cell trace.

These origins live on the Runner and leave the serialized WriteResult
unchanged. Capture is optional. Failed runs, cancellation during execution
and argument changes clear the origins alongside the write outcome.

## From a result to its writes

For a final MATCH such as `(t:Token)-[r:HAS_LEMMA]->(m:Lemma)`, use the
graph alias and zero-based result row. The projection can return only
the word form. The captured Link identity still identifies its writes.

```rust
for trace in runner.trace_writes(0, "r")? {
    if let Some(input) = &trace.origin.input {
        if let Some(cell) = input.trace_field("/properties/form")? {
            assert_eq!(cell.bindings[0].binding.id.as_deref(), trace.change["start"].as_str());
        }
    }
}
```

The transaction records each resolved target by kind and ID as it applies
the change. This includes temporary references across flushes and Link
updates selected by endpoints. Each trace carries the resolved ID, change
index, authored change and origin. A create or a MERGE that inserts an
element yields `Created`. A MERGE that finds an element yields `Matched`,
even when it applies no properties. Property and label operations yield
`Updated`. These actions describe execution, including idempotent requests.

A grouped row reports each relevant change once in program order. An alias
with no local witness returns an empty history. Explicit provider identities
and LOAD records stay outside the local graph index. Missing capture and
out-of-range result positions are errors. The index covers the committed
run only. Deleted elements cannot appear in the final local MATCH, and
their operations remain in the ordered write result.

## Last writer of a property

With capture enabled, ask which operation established the current
`form` of each Link contributing to a result row.

```rust
for trace in runner.trace_property_writes(0, "r", "form")? {
    if let Some(cell) = trace.trace_source()? {
        let token = &cell.bindings[0].binding;
        assert_eq!(token.id.as_deref(), trace.write.change["start"].as_str());
    }
}
```

Use the MATCH alias and graph property name even if RETURN renames the
field. Each entry identifies the element, committed change and origin
through `write`. Its `pointer` identifies the input field on that change.
For row-driven writes, `trace_source()` follows the pointer into captured
LET evidence. A literal assignment has a writer but no producing LET cell.

The index follows the branch actually executed. A newly merged element
takes its key properties and then its `onCreate` overrides. A match only
assigns `onMatch` properties. Label edits and unrelated assignments leave
the earlier writer intact. Assigning the same value counts as a write.

An explicit null on an existing column sets `cleared` and retains its
pointer. An omitted property cleared by `replaceProperties` has no pointer.
The replacement covers the columns present at execution time. Creating
a property on another row later cannot retroactively introduce a clear.

Grouped results return one last writer per affected element in change
order. Properties inherited untouched from the original graph have no
entry. Use `trace_writes` for the full element history. Both indexes are
query-scoped and share the transaction's commit and rollback boundary.

## From a RETURN cell to its writers

Call `trace_cell_writes(row, column)` with the projected column name.
For example, given `RETURN r.form AS word`, a row-driven Link write can
lead from the word in the result to the Token in the producing LET.

```rust
for contribution in runner.trace_cell_writes(0, "word")? {
    if let Some(writer) = contribution.writer {
        if let Some(cell) = writer.trace_source()? {
            let token = &cell.bindings[0].binding;
            assert_eq!(token.id.as_deref(), writer.write.change["start"].as_str());
        }
    }
}
```

Each entry pairs a `CellBindingTrace` with its optional last writer by
graph kind, identity and property. Inherited properties, LOAD inputs and
provider bindings remain visible with no local writer. A literal projection
has no property inputs. Capture must be enabled and the row and column
must exist.

The order follows the contributing rows and the structural references
within each row. When two Tokens point to one Lemma with weight 4,
`sum(m.weight)` gives 8. Both input positions lead to the same write.
The element-level property lookup reports that writer once. Repeating a
reference within one scalar expression still gives one entry per witness.

For [captured conditional paths](compute/FLOWQUERY-COMPUTE-PARITY.md#conditional-result-paths),
only the tested predicates and selected arm contribute references.
Other expressions retain structural references, including all branches
when a conditional has no captured path. The lookup covers final query
bindings. Nested query evidence is available separately via `trace_source()`.

## Historical LET writers

A traced transactional LET reads the graph after all preceding changes
have flushed. Its rows share an in-memory snapshot of the last writers
of local properties referenced by the projection. Each captured change
retains its original operation, including the producing row of a row-driven
write. Multiple properties of the same change share that evidence.

Suppose an operation sets a Lemma's form to “run”, a LET projects that
form, and another operation sets it to “running”. A later LOAD of the LET
with `RETURN r.form AS word` can still explain “run”.

```rust
let inputs = runner.trace_cell_writes(0, "word")?;
let earlier = inputs[0].input.trace_source_writes()?.unwrap();
let writer = earlier[0].writer.as_ref().unwrap();
assert_eq!(writer.write.change["properties"]["form"], "run");
```

Use `row.trace_snapshot_writes("form")` directly on a captured LET
`RowProvenance`. Use `trace_source_writes()` on a cell input to follow
one projection boundary. A missing producing projection returns None.
An inherited graph property has an input with no local writer. An
unselected CASE arm contributes no writer when the path was captured.

A refreshable LET retains its registered graph and writer snapshot while
its binding dependencies may refresh. Published bindings can carry this
evidence into another Runner. Change and operation indices belong to the
producing execution. Read the returned change directly, since a newer
execution can reuse the same indices. Rollback discards staged bindings
and their evidence. The snapshot is held in memory with the binding.

## Walking a cell back to its inputs

This is the stopping point for Step 7. With capture enabled, start from
the RETURN alias and visit its property inputs in depth-first order.

```rust
for (depth, trace) in runner.walk_cell_writes(0, "word", 64)? {
    let reference = trace.input.reference;
    println!("{depth} {}.{}", reference.alias, reference.property);
}
```

For a LOAD of a saved Token form, depth zero is the LOAD property.
Depth one is the saved Token property with its writer. If that writer
copied an earlier LET cell, depth two reaches the original Token input.
Each step uses captured evidence. The walk executes no query or write.

The third argument limits total visits. Exceeding it returns an error.
Repeated contributions are retained, including two paths to the same
property in a sum. Direct assignments and inputs without a captured
producer end their branch. A literal RETURN has no property inputs.
This covers the property dependencies recorded by the cell trace.
It does not reconstruct every filter or the entire execution plan.

## Provider execution boundary

The collector does not dispatch backend requests.
`sent`, `committed`, `transactional`, `per_row` and `routes` retain upstream's
executor-facing state. A collected `result()` does not assert successful commit.
Inline write expressions, provider dispatch,
backend commit and rollback, and shared read-cache invalidation remain open. In particular, `take_pending` drains a batch just as upstream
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
