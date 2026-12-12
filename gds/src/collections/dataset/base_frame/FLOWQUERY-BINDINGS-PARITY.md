# FlowQuery LET bindings

Layer: Kernel. Target: conceptual validity and empirical adequacy. Source
mapping and explicit representation/execution limits preserve reflexive
consistency and dialectical mediation.

Source: `ref/flowquery/src/graph/bindings.ts`; implementation: `bindings.rs`.
This is the LET-value registry, separate from Path MatchRow/MatchBinding.
Like Database's Rust port, it is owned by its caller, not a global singleton.

Bindings implements set/get/has/delete/clear/get_entry/is_refreshable,
register_refreshable/invalidate/materialize. BindingEntry retains FQ's value,
statement, refresh flag/interval, timestamp and primed state. Monotonic Instant
replaces Date.now for freshness. Ordinary null is a present value; absence or
an invalidated value is None. has still reports an invalidated entry.

Plain values can be replaced; refreshable entries require an explicit drop
before replacement, and registration refuses any existing name. get does not
execute a statement. materialize does nothing for plain/missing/fresh entries.
Invalidation clears a refreshable value and forces its next materialization.
Expired entries execute the same native Statement AST used by VirtualStatement.
A failed refresh retains a previous good value (unless explicitly invalidated)
and clears the refresh-in-progress guard, as in FQ.

BindingValue is a Rust sum type: ordinary JSON primitives/arrays/maps retain
Value shape, while computed query records retain their GDSDataFrame. This is
an in-memory value API, not JSON persistence in the Frame protocol. There is
no automatic conversion between the two representations. Refreshed statements
produce Records rather than converting Polars rows to JS-style objects.

The typed `Runner::program` executes scalar, JSON and query-valued LET declarations, explicit
refresh and drop in order before a final retrieval. See
`compute/FLOWQUERY-COMPUTE-PARITY.md` for examples and failure behavior.

The Runner now discovers LoadBinding references, refreshes dependencies and
loads Polars records through an explicit registry. Nested virtual scans use
the current execution's registry. A binding refresh that enters a virtual
provider still participates in the same cycle detection. Real AST cycles and recovery
are tested; see `compute/FLOWQUERY-LOAD-PARITY.md`.

Query-valued LET and refresh retain row provenance for subsequent LOAD.
Replacing or invalidating a binding clears its old evidence.

## Scalar LET reads

Use `BindingOperation::scalar("minimum", 2)` in a program or set
`bindings.set("minimum", serde_json::json!(2))?` before `run_with_bindings`.
The latter lets the caller vary the threshold between runs. Each statement
resolves `gql_binding("minimum")` to a Polars literal before execution.
Replaying an existing Path keeps the original threshold. A cached query LET
keeps its rows until refresh, even if its scalar inputs change.

The expression DSL reserves `$let.` alongside `$args.` and `$with.`.
Runner metadata includes scalar and LOAD names in `binding_names`. Only
LOAD contributes record witnesses. Provider arguments stay separate.
The example `cargo run -p gds --example dataset_bf_path_gql_let` filters
first-word frequencies after grouping and prints the contributing sentences.

FlowQuery's `src/parsing/expressions/binding_reference.ts` supports both
strict and optional reads. The Rust helper is strict, including in RETURN.
An absent name fails, while stored JSON null becomes Polars null. Booleans,
strings, integers and floating-point numbers become native literals.
Records require LOAD. JSON objects and arrays cannot be read as scalars.
Use [JSON LOAD](compute/FLOWQUERY-LOAD-PARITY.md#in-memory-json-load) for structured values.
Text parsing and expression-valued assignments remain open.
The registry/definition AST and cached values are not persisted by this slice.

Upstream MIT notice: `../node/FLOWQUERY-LICENSE`.

### Frequency example in FlowQuery

Run the LET and retrieval as separate statements sharing one registry.

```cypher
LET minimum = 2
```

```cypher
UNWIND ['time flies', 'birds sing', 'clouds drift', 'time passes',
        'birds gather', 'birds fly'] AS sentence
WITH head(split(sentence, ' ')) AS first, count(sentence) AS sentences,
     minimum AS cutoff
WHERE sentences >= cutoff
RETURN first, sentences, cutoff
```

The local TypeScript Runner returned time (2) and birds (3). Replacing
minimum with 3 left birds (3). Removing the cutoff projection and reading
bare minimum directly in this WHERE returned no rows at either threshold.
Rust's explicit `gql_binding("minimum")` addresses the registry even after
grouping. The example compares the results of the explicit references.
