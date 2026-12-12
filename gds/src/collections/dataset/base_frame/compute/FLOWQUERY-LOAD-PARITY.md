# BaseFrame LOAD of LET bindings and local files

Layer: Kernel. Target: conceptual validity and empirical adequacy. The source
map, real dependency/cycle cases and explicit restrictions preserve reflexive
consistency and dialectical mediation.

FQ sources: compute/runner.ts (collectBindingNames and pre-run materialize),
parsing/expressions/binding_reference.ts, parsing/operations/load.ts and
graph/bindings.ts. Rust extends the existing gql_ir::AstNode with LoadBinding, LoadFile and LoadEach;
no text parser or alternate operation pipeline is introduced.

## Running path

Construct LoadBinding { name, variable } beneath Return/Project, then use
Runner.run_with_bindings or Statement.run_with_bindings with a caller-owned
Bindings. Runner discovers the referenced names, materializes stale entries,
snapshots their record frames and lowers the existing AST through Link/Path.
A normal run has an empty registry, so unresolved names fail explicitly.

The loaded frame is a DataFrameScan in the Polars plan. Return projects its
columns through the named row variable; ArgumentEquals can filter a property
using the current argument map. Every rerun resolves current binding values,
so replacing a plain binding does not leave an earlier plan/result in use.
Loaded records are a distinct lowerer BindingKind from Nodes and Links. Having
an id column alone does not make an arbitrary loaded row a graph Node; optional
endpoints and the existing entity-identity IsNull operation refuse record rows.

Refreshable binding statements execute through the same Runner and the same
explicit registry. Dependencies can therefore be loaded recursively. The
ported refresh-in-progress guard now detects real AST cycles, removes its
markers on failure and allows execution after a dependency is corrected.
Cancellation is checked before refreshing/reading and shared through nested
refresh execution. A failed/cancelled run exposes no successful result.

## In-memory JSON LOAD

`gql_load("corpus", "s")` constructs the same LoadBinding AST for a JSON
value or a native frame. Supply the value with `BindingOperation::json`
or `Bindings::set`. The Runner snapshots it once per statement.
`compute/json_load.rs` builds a Polars frame. Existing frames bypass conversion.

| Input | Rows and properties |
| --- | --- |
| Object | One row with named fields |
| Array | One row per element in input order, including null elements |
| Empty array or top-level null | Zero rows, with requested properties available for projection |
| Number, Boolean or local string | One row with the property `value` |
| Array of primitives or lists | One `value` per row |

Objects use the union of fields across rows. Missing properties become null,
including requested properties absent from every row. Nested arrays become
List columns and objects become Struct columns. A nested array stays in its
row until an explicit UNWIND. Mixed integer and fractional values promote
to Float64 under Polars precision limits. Loading rejects incompatible
types within a column, mixed object and primitive rows, and field nesting
beyond 64 levels. Native frames retain their declared schemas.

With provenance enabled, `RuntimeBinding.data_source` names the LET and
`source_index` preserves its zero-based position before filtering or expansion.
For query-valued LET the existing `source` also leads back to the producing row.
JSON input has no earlier query witness.

Run `cargo run -p gds --example dataset_bf_path_gql_json` to trace three
occurrences of *birds* to two sentences. The TypeScript Runner gives the
same sentence IDs (s2, s3, s3) for this retrieval after binding the example corpus.

```cypher
LOAD JSON FROM corpus AS s
UNWIND s.tokens AS word
WITH s.id AS sentence, word AS token
WHERE token = 'birds'
RETURN sentence, token
```

## Local files

Use `gql_load_file(uri, FileFormat::Json, "s")` to start a statement from a
local file. Import `FileFormat` from `base_frame::gql_ir`. The DSL accepts
a literal `file://` URI or a string constructed by the caller. For example,
`format!("file://{}", path.display())` uses the same literal path convention
as FlowQuery's `loadFromFile`. The suffix is a filesystem path, with no
percent decoding or host resolution. Relative paths use the process working
directory. Only provide trusted paths. The reader uses the process's file
permissions and follows symlinks.

| Format | Emission |
| --- | --- |
| `Json` | Expand the outer array, emit a single object or string once, emit no rows for top-level null, Boolean or number. |
| `Text` | Emit the entire UTF-8 document as one `value`, including newlines or an empty string. |
| `Csv` | Same whole-document behavior as FlowQuery's local CSV branch. No header or field splitting. |

`Runner::metadata().files` lists file URIs and formats across the authored
program before execution. The Runner reads the regular file when its statement
runs. `compute/file_load.rs` passes the decoded value to the same Polars
conversion as JSON LET. A direct rerun reads the file again. A refreshable
query LET keeps its snapshot until expiry or explicit refresh. Serializing
the Path preserves the scanned data so replay works after file removal.
File errors include the URI. Cancellation is checked around synchronous
read and decode operations and during column construction.

## Parameterized file sources

FlowQuery accepts `LOAD JSON FROM $corpus AS s`. The typed Rust equivalent
takes the argument name without the dollar sign.

```rust
let source = gql_load_file_arg("corpus", FileFormat::Json, "s");
let query = gql_return!(source; id = gql_col("s", "id"));
let mut runner = Runner::new(Statement::new(query, sources), None).with_provenance();
for uri in corpus_uris {
    runner.set_args(Some([("corpus".into(), SourceValue::String(uri))].into()));
    runner.run()?;
    println!("{}", runner.results().unwrap().dataframe());
}
```

Supply a complete, trusted `file://` URI. The same argument mechanism works
for Text and Csv. Missing arguments, non-string values, empty paths and
unsupported schemes fail with a request error. A same-named LET binding
does not satisfy a statement argument.

`Runner::metadata().file_arguments` records names and formats before
execution. Literal URIs stay in `files`. Each execution resolves the argument
once and uses that URI for both the file read and row provenance. Changing
arguments clears the Runner's previous results. An already collected
BaseFrame retains its own Path snapshot.

An eager query LET receives the current arguments. A later refresh runs
without arguments, so a refreshable query that requires a file argument
will fail on refresh. A refreshable source can use a literal URI or a
template that reads only literals and scalar LET bindings.

## Computed file paths

FlowQuery's `FString` evaluates its children in order and joins their
values. The local TypeScript Runner accepted this query on the example files.

```cypher
LOAD JSON FROM f"{$root}/gql_{$corpus}.json" AS s
RETURN s.id AS id
```

BaseFrame uses a typed sequence of scalar expressions. Supply a trusted
directory URI in `root` and either `sentences` or `questions` in `corpus`.

```rust
let source = gql_load_file_template(
    [gql_arg("root"), lit("/gql_"), gql_arg("corpus"), lit(".json")],
    FileFormat::Json,
    "s",
);
```

The Runner evaluates all parts in one Polars projection before opening the
file. Each part must yield a non-null string. Use `gql_to_string` for numeric
parts. The resulting URI follows the same local file rules as a literal.
Separators are explicit. A directory prefix supplies no path confinement.
The template cannot read graph properties, row variables or the file being
loaded. Metadata records the template's argument names in `file_arguments`
and scalar LET dependencies in `binding_names`. The resolved URI appears in
the runtime witness.

For a registry-controlled directory, use `[gql_binding("dir"), lit("/corpus.txt")]`.
This explicit LET lookup is an Oculus extension. In a reference probe, a bare
LET name in the corresponding FlowQuery f-string contributed an empty string.
Replacing `dir` leaves a cached query LET and its file witness unchanged until
refresh. On refresh the query reads the current registry, even without
statement arguments. Ordinary string bindings remain data unless explicitly
used in a file template.

Run `cargo run -p gds --example dataset_bf_path_gql_file`. The example
uses one program to expand two corpora into token rows through a query LET.
Filtering for *birds* produces three hits in the sentences and one in the
questions. The last sentence hit traces from `let://tokens[6]` to
`gql_sentences.json[2].tokens[2]`. The question hit traces to
`gql_questions.json[0].tokens[2]`. The indices record the file row and
UNWIND occurrence.

For table-oriented JSON and NDJSON, see the existing
[Collections JSON reader](../../../io/json.rs). For XML text and token
extraction, see [XmlCorpusReader](../../core/stdlib/corpus.rs).
The GQL loader preserves FlowQuery's file emission rules and supports
JSON, Text and Csv.

## Row-driven file LOAD

Use `.load_file_each(parts, format, variable)` on an ungrouped input to
read a local file for each surviving row. The path expressions can read
the current row, including earlier LOAD fields, MATCH properties, WITH
variables and UNWIND elements. Argument and scalar LET reads work as in
a root template. The new record alias must be fresh. File selection
requires trusted input. Every catalog entry can select a file readable
by this process. A directory prefix provides no access control.

Run `cargo run -p gds --example dataset_bf_path_gql_catalog`. The example
visits questions, sentences and questions again, in order. The corresponding
FlowQuery retrieval uses a LET catalog and a directory URI argument.

```cypher
LOAD JSON FROM catalog AS c
LOAD JSON FROM f"{$root}/gql_{c.name}.json" AS s
UNWIND s.tokens AS word
WITH c.name AS corpus, s.id AS sentence, word AS token
WHERE token = 'birds'
RETURN corpus, sentence, token
```

```rust
let sentences = gql_load("catalog", "c").load_file_each(
    [gql_arg("root"), lit("/gql_"), gql_col("c", "name"), lit(".json")],
    FileFormat::Json,
    "s",
);
```

Each occurrence retains its incoming bindings. The first and last matches
both come from `gql_questions.json[0].tokens[2]`. Their catalog positions
are 0 and 2. With provenance enabled, `data_sources` contains the catalog
and file witnesses in clause order. Each file restarts its own row index.
The UNWIND occurrence carries the token offset.

This is an eager boundary. The Runner evaluates the parent rows and path
parts together, reads files sequentially, then gathers parent positions for
each emitted record. Repeated paths are read on each visit. Empty arrays
emit no rows and a failed read aborts the statement. The JSON converter
infers a shared schema across visits, so sparse fields become null and
incompatible column types fail. The resulting Polars Path holds a snapshot
and can replay without reopening any files. Multiple file expansions can
precede grouping. LOAD inside correlated subqueries and after aggregated
WITH remains pending.

## Source correspondence and limits

In-memory row counts follow `Load.emit` in FlowQuery. Local files follow the separate `Load.loadFromFile` branch. Rust exposes primitive rows
via a property because its typed projection API works with columns.
FlowQuery dispatches top-level strings to URL loading. BaseFrame treats
strings as local data, including URL-shaped strings. HTTP and async functions remain pending. Invalid UTF-8 fails explicitly.

`Runner::program` accepts scalar, JSON and query LET, REFRESH BINDING and DROP BINDING
before a final retrieval. See `FLOWQUERY-COMPUTE-PARITY.md` for statement
ordering and registry lifetime. Textual LET syntax remains pending.
There is no global Bindings singleton. A Runner's nested StatementSourceProvider
scans inherit its registry, including through refreshable definitions.
Standalone VirtualStatement.data and direct physical data calls outside a
Runner still have no caller registry. [Scalar reads](../FLOWQUERY-BINDINGS-PARITY.md#scalar-let-reads) use
`gql_binding`. Optional references and query-parameter inheritance
remain pending. The full Operation linked chain is still unported.

A traced LOAD now follows query-valued LET and refresh rows through their
original positions before filtering. See the runtime provenance section in
`FLOWQUERY-COMPUTE-PARITY.md`.

Verified cases: replacement on rerun, pre-run refresh, dependency refresh,
real cyclic refresh and recovery, record property filtering, graph/record
separation, missing/unsupported values and cancellation before refresh. Direct
FQ reference executions verify LOAD, reruns, refresh and cycle behavior.

Upstream MIT notice: ../../node/FLOWQUERY-LICENSE.
