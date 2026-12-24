# Graph row expressions

[FlowQuery roadmap](FLOWQUERY-ROADMAP.md) · Step 2

Layer: Kernel. Target: conceptual validity and empirical adequacy. Explicit
binding scope preserves reflexive consistency; lowering through the existing
Link/Path/Node execution mediates the authored expression and its result.

FQ sources: `parsing/expressions/expression.ts`, `operator.ts`, `reference.ts`,
`parameter_reference.ts` and `parsing/operations/where.ts` / `return.ts`.
Those source directories contain runtime execution as well as parsing. FQ's
`Match` operation delegates matching to `graph/Patterns`; expression trees
and operation execution should not be confused with text parsing alone.

Rust reuses Polars expressions rather than implementing a second scalar
interpreter. `gql_col("n", "score")` names a property in a matched graph or
loaded record binding. `gql_arg("minimum")` names an existing SourceArguments
entry. Binding variables must not contain dots. The DSL reserves `$args` and `$with`. Property
names may contain dots. Literals containing dots are still literals. Physical
column prefixes are resolved by the lowerer, not exposed to callers.

```rust,ignore
let query = matching(node("n"), [])
    .where_expr(gql_col("n", "score").gt(gql_arg("minimum")));
let query = gql_return!(query;
    name = gql_col("n", "name").str().to_uppercase(),
    adjusted = gql_col("n", "score") * lit(2i64) + lit(1i64),
);
```

The original `gql_return!(query; n.name as name)` syntax remains available.
Dynamic projection names use `ExpressionItem::new(expression, alias)` and
`AstNode::returning_exprs`. `AstNode::Where` and `ReturnExpressions` are
ordinary children in the existing query tree, so Runner still discovers LOAD
binding dependencies underneath them.

## Inline WHERE comparisons

Step 13 brings a subset of the Kernel expression language into
[Studio](http://localhost:3000/baseframe?study=directory&query=shared).
The Agent asks which other Plugins share method names with BaseFrame.

```gql
MATCH (a:Method)
  <-[r:CONTAINS]-(p:Plugin {key: "baseframe"})
  <-[u:CONTAINS]-(s:Application)
  -[v:CONTAINS]->(q:Plugin)
  -[t:CONTAINS]->(b:Method)
WHERE a.name = b.name
RETURN q.name AS plugin, b.name AS method
```

The Plugin key narrows the first hop. Reusing the same containment Link
for u and v is forbidden, so q must be a different Plugin in this tree.
Only after a and b are bound can we compare their local names. Their
Directory paths remain distinct. Sharing a name makes no claim about
the methods' signatures or behavior.

The [GQL reader](../../../../../model/src/sdsl/baseframe/gql.ts) and the BF
call `gql_where(path, gql_col("a", "name").eq(gql_col("b", "name")))` produce
the same `path.where` comparisons. The [inline adapter](../../../applications/collections/direct/baseframe.rs)
resolves fields against Node and Link tables, then lowers each comparison
through `AstNode::where_expr` before RETURN. The [candidate budget](compute/FLOWQUERY-COMPUTE-PARITY.md#target-filtering-before-expansion)
applies before WHERE. An anonymous Link receives an inspector id only after
the reader has reserved every name referenced by WHERE and RETURN.

- Combine up to eight comparisons with AND. The left side is a bound
  property. The right side is another property or a scalar literal.
- Equality and inequality use `=` and `<>`. Two null values are equal.
  Comparable non-null operands must have the same scalar type or both be numeric.
- Ordering uses `<`, `<=`, `>` and `>=` on numbers. Inline i64 values are
  safe JS integers and compare in f64. A null property fails an ordering
  test. The adapter rejects a null ordering literal. This limits the
  JavaScript coercions in the [reference operators](../../../../../ref/flowquery/src/parsing/expressions/operator.ts).

**Evidence.** On the installed 40-method Directory, the reference Runner and
`tsjson_cli` agreed on the full multiset of Plugin names, method names and
all four Link ids. Equality returned eight paths, adding `AND b.name = "collect"`
returned four, inequality returned 136, and restricting equality to a
missing name returned zero. The Agent independently checks every returned
binding. For the original study it also compares the complete result against
the Plugin declarations.

```sh
cargo test --locked -p gds --test baseframe_tsjson
cargo test --locked -p gds --lib cross_binding_filter_replays_with_both_parallel_link_witnesses
```

## Implemented slice

Arithmetic/comparison/Boolean binary expressions, casts, when/then/otherwise,
null checks, fill-null with a value, unary negation and powers are lowered to
native Polars expressions. Supported string functions include case conversion,
character/byte counts, prefix/suffix/contains checks, regex counts/replacement,
substring/head/tail and stripping. Unsupported function families are refused
explicitly by `gql_expression.rs`; this is a tracked slice, not all Polars or
all FQ functions. WHERE must resolve to Boolean; it does not use JS truthiness.

RETURN broadcasts scalar constants over matched rows, including zero rows for
an empty match. Explicit unique nonempty aliases prevent result-column
collisions. Unbound variables, missing properties/arguments, unqualified raw
column references and invalid expressions fail rather than inventing values.
RETURN establishes the final columns. Each run binds current arguments. Plans remain inspectable,
replayable and serializable through the existing BaseFrame Path.

## String cleanup and distance

The reference functions are in `parsing/functions/{trim,to_lower,replace,substring,string_distance}.ts`.
For a token lookup, normalize the observed spelling and keep the original
field available for inspection.

```rust,ignore
let query = gql_with!(matching(node("t"), []);
    normalized = gql_to_lower(gql_trim(gql_col("t", "word"))),
);
let query = gql_return!(query;
    original = gql_col("t", "word"),
    distance = gql_string_distance(gql_var("normalized"), gql_arg("target")),
).order_by([OrderItem::asc(gql_var("distance"))]);
```

For target `bird`, the spellings `" Bird "`, `"birds"` and `"bard"` score
0, 0.2 and 0.25. The distance cell traces to the original token after sorting.
The query author chooses whether to trim or fold case.
Run `cargo run -p gds --example dataset_bf_path_gql_spelling -- bird` to
include trailing punctuation cleanup and inspect the original spellings.

* `gql_trim` strips ECMAScript whitespace and line terminators at both ends.
  `gql_to_lower` uses Polars Unicode lowercase.
* `gql_replace` replaces all matches using Polars regex and replacement syntax.
  JavaScript-specific regex features and replacement tokens can differ.
* `gql_substring(text, start, length)` takes a fixed signed start and optional
  signed length. It clamps endpoints and swaps reversed bounds. Polars slices
  Unicode scalar values, so offsets across supplementary characters differ
  from JavaScript UTF-16 offsets.
* `gql_string_distance` divides the Levenshtein edit count by the longer
  UTF-16 length, matching the reference even for supplementary characters.
  Two empty strings score zero. A missing operand yields null.

Distance runs as a named elementwise Rust function in the Polars plan.
It reuses one row of costs across a batch. BaseFrame validates both operands
and admits only this implementation. When restoring a distance plan,
`GDSPlan::from_bytes` recognizes the exact versioned function identifier
and reconstructs the Rust expression. This depends on Polars 0.55.2's named
function encoding. Retest the serialized Path when upgrading Polars.

## Scalar conversions

The reference implementations are `parsing/functions/to_integer.ts`,
`to_float.ts` and `to_string.ts`. The Rust helpers build native Polars
expressions. A schema check distinguishes text from numeric and Boolean
inputs after graph properties, WITH aliases and current arguments resolve.

| Input | `gql_to_integer` | `gql_to_float` | `gql_to_string` |
|---|---|---|---|
| `true` | `1` | `1.0` | `"true"` |
| `"true"` | error | error | `"true"` |
| `"  -2.75 "` | `-2` | `-2.75` | `"  -2.75 "` |
| `"5.5e-1"` | `0` | `0.55` | `"5.5e-1"` |
| `"  "` | `0` | `0.0` | `"  "` |
| null | null | null | null |

For example, a tagger can supply confidence as decimal text in a LOAD
record. The percentage cell retains the original field in its trace.

```rust,ignore
let query = gql_with!(load; confidence = gql_to_float(gql_col("t", "raw")));
let query = gql_return!(query;
    percent = gql_to_integer(gql_var("confidence") * lit(100.0f64)),
);
```

Integer conversion truncates toward zero through Float64 and requires an
Int64 result. Precision beyond the exact integer range of Float64 can be
lost. This slice covers decimal and scientific notation. JavaScript radix
prefixes, exact formatting of extreme numbers and object or array JSON
serialization remain outside this slice.

## Numeric functions

FlowQuery's `parsing/functions/{log,log10,pow,round}.ts` supply the reference
behavior. The Rust helpers construct native Polars expressions that can be
serialized in a Path. They use Float64 for numeric inputs, including integer
bases with negative or fractional exponents.

| FlowQuery | Rust DSL | Example result |
|---|---|---|
| `log(x)` | `gql_log(x)` | `log(1) = 0` |
| `log10(x)` | `gql_log10(x)` | `log10(1000) ≈ 3` |
| `pow(x, y)` | `gql_pow(x, y)` | `pow(4, -0.5) = 0.5` |
| `round(x)` | `gql_round(x)` | `round(-2.5) = -2` |
| `round(x, n)` | `gql_round_to(x, n)` | `round(-2.5, 0) = -3` |

Omitted precision breaks ties toward positive infinity. Explicit precision
breaks ties away from zero. Negative precision rounds to tens, hundreds and
so on. Precision is a fixed Rust `i32`. Dynamic or null precision expressions
remain open. Null numeric operands propagate. Logarithms of zero give negative
infinity and negative inputs give NaN. Polars strict casts permit some values
such as numeric strings that the TypeScript functions reject. Floating-point
results can differ in the last bits across math libraries.

Run `cargo run -p gds --example dataset_bf_path_gql_surprisal` to group
tokens by word and calculate `-log(p) / log(2)` in bits. Each score traces
to the token rows contributing to its count. The denominator is the size
of the complete input table, supplied as a literal. This trace records
computational evidence. A logical derivation would additionally require
checked premises and an inference rule.

## WITH expression bindings

FQ `parsing/operations/with.ts` and `projection.ts` pass named expressions to
later clauses. The local reference Runner keeps earlier bindings visible.
For example, with incoming `y = 2`, the clause `WITH y + 1 AS y, y AS old`
produces `y = 3` and `old = 2`. Every expression reads the incoming scope.

`gql_with!` builds `AstNode::With`. For dynamic aliases use
`AstNode::with_exprs` with `ExpressionItem` values. A single Polars
`with_columns` step binds each clause. Later WHERE, WITH and RETURN expressions
read those values with `gql_var`. Original graph and LOAD properties remain
available through `gql_col`. A new sibling alias becomes visible only after
the clause completes. Empty, duplicate and unknown aliases fail validation.

The Runner follows each alias through earlier expressions to the properties
that supplied it. A direct property retains its property lineage. Computed
results retain the union of their source references. Only the final RETURN
names appear in the result. To inspect an intermediate value alongside its
inputs, include it in RETURN. Intermediate cells have no separate snapshot.

This slice supports row expressions. It excludes entity renaming, collisions
with entity or record names.
Use `with_aggregates` for a grouping boundary.

## Searched CASE

FlowQuery's `parseCase` in `parsing/parser.ts` requires at least one
WHEN condition. `parsing/logic/case.ts` selects the first matching THEN
value. The Rust builder starts with the first pair, accepts additional
`.when(condition, result)` pairs and finishes with `.otherwise(fallback)`
or `.end()`. Omitting ELSE gives null when every condition fails.

```rust,ignore
let target = |word: GDSExpr| word.eq(gql_arg("target"));
let usage = gql_case(gql_all(words.clone(), target), lit("only"))
    .when(gql_single(words.clone(), target), lit("once"))
    .when(gql_any(words, target), lit("repeated"))
    .otherwise(lit("absent"));
let query = gql_return!(query; sentence = gql_col("s", "text"), usage = usage);
```

The sentence `sing` satisfies both the first and second conditions for
target `sing`. The result is `only`. The predicate path for that result
contains just `[Some(true)]`. For `birds sing sing`, the path contains
`[Some(false), Some(false), Some(true)]`, giving `repeated`.

Conditions use Boolean expressions. A null condition falls through to
the next WHEN or ELSE. A true condition selects its result even when that
result is null. Both result arms must resolve in scope and have a common Polars type.
Polars can evaluate both arms in a batch, so CASE cannot guard an invalid
expression. The local reference parser rejects the simple `CASE x WHEN ...`
form. Express comparisons as explicit Boolean conditions.

Run `cargo run -p gds --example dataset_bf_path_gql_case` to inspect the
selected path before and after changing the target word.

## Lists within a single row

The reference implementations live in FQ `parsing/functions/` and
`parsing/expressions/operator.ts`. Each list
belongs to one graph or LOAD binding. Its elements never multiply result rows.

```rust,ignore
let query = matching(node("s"), []);
let query = gql_with!(query; words = gql_split(gql_col("s", "text"), lit(" ")));
let query = query.where_expr(gql_in(gql_arg("word"), gql_var("words")));
let query = gql_return!(query;
    first = gql_head(gql_var("words")),
    count = gql_size(gql_var("words")),
    rest = gql_join(gql_tail(gql_var("words")), lit(" ")),
);
```

- `gql_split` and `gql_join` take explicit separators. Use `lit("")` for
  character splitting or concatenation. Joining a string list preserves null
  positions as empty fields. A null list yields null.
- `gql_head` and `gql_last` return null on an empty list. `gql_tail` drops the
  first element. `gql_size` counts every position, including nulls.
- `gql_in(value, items)` uses Boolean membership. Append `.not()` for NOT IN.
  Null elements compare equal to null. A null list propagates null in Polars,
  whereas FQ requires an array on the right.
- Dataframe `coalesce(&[...])` selects the first non-null value from one or
  more expressions with a common Polars type. All inputs must resolve in scope.
  There is no guarantee of JavaScript short-circuit evaluation.

Run `cargo run -p gds --example dataset_bf_path_gql_lists` to filter sentences
twice with different arguments, inspect token lists and trace the computed
remainder back to the original text. The trace records the source cell for the
expression. It does not assign individual identities to tokens.

Compare the example with this query in the reference Runner, substituting
`'fly'` for `'birds'` on the second run. Both queries bind the list as `words` with WITH.

```cypher
UNWIND ['birds can fly', 'birds sing', 'time can fly'] AS s
WITH s, split(s, ' ') AS words
WHERE 'birds' IN words
RETURN words AS tokens, size(words) AS n, head(words) AS first,
       last(words) AS ending, join(tail(words), ' ') AS rest
```

Both rows in the second run yield `can fly`. Their source cells distinguish
`birds can fly` from `time can fly`.

## Property Maps

The Kernel declares `StringMap`, `LongMap`, `DoubleMap`, `BooleanMap`,
their arrays and `UntypedMap` in [ValueType](../../../types/value_type.rs).
The Rust GQL client can build a property Map per matched row and use it
through WITH, WHERE and RETURN.

```rust,ignore
let query = matching(node("n"), []);
let scores = gql_map_literal([
    ("now", gql_col("n", "score")),
    ("next", gql_col("n", "score") + lit(1_i64)),
]);
let query = gql_with!(query; scores = scores);
let query = query.where_expr(gql_map_get(gql_var("scores"), lit("next")).gt(lit(5)));
let query = gql_return!(query;
    current = gql_map_get(gql_var("scores"), lit("now")),
    keys = gql_map_keys(gql_var("scores")),
    values = gql_map_values(gql_var("scores"))
);
```

For keys supplied by data, pass a list of entries such as
`[{"key":"lang","value":"en"}]` to `gql_map_from_entries`.
Lookup also accepts the entries directly. For example,
`gql_map_get(gql_col("r", "entries"), gql_col("r", "pick"))`
reads a different key on each row. Keys must be unique, non-null strings
within one Map. Keys and values retain entry order and values share a
common Polars type. The existing `gql_map(items, closure)` transforms a list.

| Case | `gql_map_get` | `gql_map_contains_key` |
|---|---|---|
| Key present | Stored value | true |
| Key present with a null value | null | true |
| Key absent, including an empty Map | null | false |
| Map itself missing | null | null |

A JSON object with fixed fields still loads as a Struct. Use
`gql_field(gql_col("r", "meta"), "lang")` for an exact field known to
the schema. The loader merges field names across rows, so a missing
field and an explicitly null field can be indistinguishable there.
Use the entry representation when key presence matters.

Polars 0.55.2 stores the ordered entries as `List<Struct<key: String, value: T>>`.
The catalog and node property reader recognize that exact shape and one
additional List level for Map arrays. Shape recognition alone cannot prove
key uniqueness. The GQL operation validates entries at execution. An
`UntypedMap` declaration alone supplies too little information to build
a physical schema. The [integration tests](../../../../tests/gql_property_maps.rs)
exercise these boundaries and replay the serialized Path.

## Ranges, lookup and predicate sums

The reference files are `parsing/functions/range.ts`,
`parsing/data_structures/range_lookup.ts` and `parsing/functions/predicate_sum.ts`.
The reference Runner accepts the WHERE clause after the projection in
`sum(w IN words | 1 WHERE w = 'sing')`. It tests the predicate before
evaluating the projection.

| Rust helper | Behavior within one row |
|---|---|
| `gql_range(start, end)` | Advance by one from start through end. Descending bounds give an empty list and null bounds give null. |
| `gql_at(items, index)` | Look up a zero-based position. Negative and out-of-bounds indices yield null. |
| `gql_slice(items, start, end)` | Take a slice with fixed optional bounds and an exclusive end. Negative bounds count from the end. |
| `gql_sum(items, map)` | Sum a numeric or Boolean projection of the elements. |
| `gql_sum_where(items, predicate, map)` | Filter elements before mapping and summing. |

The local FlowQuery implementation treats a zero slice end as omitted.
Thus `xs[:0]` returns the full list. Integral ranges use Int64. A floating
endpoint selects Float64, so `range(1.5, 3.7)` yields `[1.5, 2.5, 3.5]`.
Range construction materializes the list and rejects lengths above the
JavaScript array limit. The result and its size must fit available memory.

The sum of an empty list is zero. Null elements contribute zero to an
identity sum. A null list raises an error. Polars supplies the arithmetic
and numeric types. JavaScript string concatenation is outside this sum.
Use `Reducer::Sum` to combine rows at a grouping boundary.

Run `cargo run -p gds --example dataset_bf_path_gql_collections -- sing`
to inspect the hits in each sentence and trace repeated tokens by position.

```cypher
UNWIND ['birds sing sing', 'birds fly', 'sing'] AS s
WITH split(s, ' ') AS words
WITH words, sum(w IN words | 1 WHERE w = 'sing') AS hits
UNWIND range(0, size(words) - 1) AS i
RETURN s, i, words[i] AS word, hits
```

The first sentence has two hits. Its three output rows carry the same
sentence total. UNWIND records the two matching positions separately at
indices 1 and 2. A scalar sum alone retains the source cell.

## List comprehensions and predicates

FQ `parsing/data_structures/list_comprehension.ts` binds an element, applies
the optional WHERE condition, then maps each surviving element. In Rust the
closure constructs a Polars expression once. It receives the local element as
a `GDSExpr`. Compose `gql_filter` and `gql_map` in that order for a filtered
comprehension. Either helper also works alone.

```rust,ignore
let words = gql_var("words");
let hits = gql_filter(words.clone(), |w| w.eq(gql_arg("target")));
let query = gql_return!(query;
    hits = gql_map(hits, |w| w.str().to_lowercase()),
    once = gql_single(words, |w| w.eq(gql_arg("target"))),
);
```

The source list may come from a graph property, LOAD, a scalar expression or
a grouped WITH. The element expression accepts literals, statement arguments
and bindings visible in the enclosing row. A list filter changes the number
of elements while preserving the containing row. UNWIND emits rows.

The four FQ implementations in `parsing/functions/predicate_*.ts` count
matching positions. Repeated equal words count separately. For the predicate
`word = 'sing'`, the reference Runner gives these results.

| Words | any | all | none | single |
| --- | --- | --- | --- | --- |
| `["sing", "sing"]` | true | true | false | false |
| `["sing", "fly"]` | true | false | false | true |
| `[]` or a null list | false | true | true | false |
| `["sing", null]` | true | false | false | true |
| `[null]` | false | false | true | false |

A null predicate result counts as a non-match. An explicit `is_null()`
can still match a null element. Rust requires list-typed inputs and Boolean
predicates. Polars propagates a null list through map and filter. FQ raises
an error for a comprehension over null. Polars evaluates expressions in
batches, so predicate evaluation does not promise JavaScript short-circuiting.

Run `cargo run -p gds --example dataset_bf_path_gql_predicates` to change
the target word between runs and compare each Boolean result with the matching
words. The cell trace identifies the original sentence. For evidence about
individual token positions, use indexed UNWIND on the original list.

### Correlated list expressions

An element predicate can use a different target in each row. The reference
Runner uses this pattern in the language name hits test in
`tests/compute/runner.test.ts`. Each message supplies the text used by the
predicate over the list of language names.

```rust,ignore
let query = gql_with!(input;
    words = gql_split(gql_col("q", "text"), lit(" ")),
    target = gql_col("q", "target"),
);
let hit = |word: GDSExpr| word.eq(gql_var("target"));
let query = gql_return!(query;
    matches = gql_filter(gql_var("words"), hit),
    hits = gql_sum_where(gql_var("words"), hit, |_| lit(1i64)),
);
```

Run `cargo run -p gds --example dataset_bf_path_gql_correlated`. For
`birds sing sing`, the targets `sing`, `birds` and `fly` give 2, 1 and 0 hits.
The trace for each count identifies both `q.text` and `q.target`.

Map, filter, quantifiers and predicate sums share the same scope. A body can
read Node and Link properties, LOAD fields and current WITH aliases.
After an aggregated WITH, only the projected group keys and reductions are
available from the earlier rows. Inline row aggregates and windows inside
the body remain unsupported.

Polars `list.eval` only accepts element references. For a correlated body,
BaseFrame pairs each item with the referenced fields of its own row in a
temporary struct. The plan reuses the list offsets and validity, keeping
empty lists, null lists and null elements distinct. Captured fields take
space proportional to the number of elements. Expressions using only
elements, literals and arguments keep the direct Polars evaluation path.

### Nested collection scopes

Each Rust closure binds its own element. A nested closure can use its
element, any enclosing element, and bindings visible in the graph row.
The source of an inner list still belongs to the enclosing scope. For
example, `[x IN range(1, 3) | [y IN range(1, x) | y]]` gives
`[[1], [1, 2], [1, 2, 3]]` in the reference Runner and BaseFrame.

```rust,ignore
let covered = gql_all(gql_var("terms"), |term|
    gql_any(gql_var("words"), |word| word.eq(term)));
let missing = gql_filter(gql_var("terms"), |term|
    gql_none(gql_var("words"), |word| word.eq(term)));
```

For non-null lists of words and terms, every term occurs exactly when
`missing` is empty. The trace identifies the source fields. To inspect
individual counterexamples, project `missing` alongside `covered`.

Run `cargo run -p gds --example dataset_bf_path_gql_nested` to compare
two orders of quantification over the sentences “birds sing” and “birds fly”.

| Requested terms | Each term occurs somewhere | One sentence contains all terms | Matching sentences |
| --- | --- | --- | --- |
| sing, fly | true | false | none |
| birds, sing | true | true | birds sing |
| birds, swim | false | false | none |

The first question permits a different sentence for each term. The second
requires a single sentence to witness all terms. The example collects token
lists in an aggregated WITH and returns the matching sentences explicitly.
The trace of the group still includes both input sentences.

`gql_ir/list_scope.rs` replaces temporary closure identities with the
number of intervening list bodies. The lowerer binds inner expressions
first and carries each captured element through the required enclosing
scopes. These internal references disappear before Polars executes the
plan. The plan can multiply the amount of data when an inner list is
repeated for many outer elements. Quantifiers retain batch evaluation.

## Aggregate RETURN

The typed Rust query specifies grouping keys and reducers separately. Each
expression sees the same incoming scope, including scalar WITH aliases.
For example, given the `words` binding above, count sentences and tokens
grouped by the first word.

```rust,ignore
let query = query.aggregate(
    [ExpressionItem::new(gql_head(gql_var("words")), "first")],
    [
        Reducer::Count.of(lit(1i64), "sentences"),
        Reducer::Sum.of(gql_size(gql_var("words")), "tokens"),
        Reducer::Collect.of(gql_size(gql_var("words")), "lengths"),
    ],
);
```

FQ sources are the reducers in `parsing/functions/`. Polars evaluates inputs
per row before grouping, so counting a non-null literal counts matches.
Stable grouping preserves first appearance and input order within each group.
An empty key list requests one global result even with no input. An empty
keyed query produces zero groups.

| Reducer | Semantics |
| --- | --- |
| Count | Number of non-null values |
| CountDistinct | Number of distinct non-null values |
| Sum | Numeric sum, null when no non-null values exist |
| Avg | Numeric sum divided by all input positions, including nulls, as in FQ |
| Min, Max | Polars extrema over non-null values |
| Collect | List of non-null inputs in order, preserving duplicates |
| CollectDistinct | Distinct non-null inputs in first occurrence order |

Polars extrema differ from FQ's order-dependent JavaScript comparisons with
null. For example, for `[1, 2, 2, null]` the FQ minimum is null and the Rust
minimum is 1. The Rust DSL requires explicit grouping. Nested reductions
within one expression remain open.

## Aggregated WITH

FQ `parsing/operations/aggregated_with.ts` emits one row per group to the
next operation. Rust uses the same Polars reduction for `aggregate` and
`with_aggregates`. The latter makes the keys and reducer outputs available
through `gql_var` to WHERE, scalar WITH, another grouping, or RETURN.

```rust,ignore
let by_length = query.with_aggregates(
    [
        ExpressionItem::new(gql_head(gql_var("words")), "first"),
        ExpressionItem::new(gql_size(gql_var("words")), "length"),
    ],
    [Reducer::Count.of(lit(1i64), "n")],
);
let by_first = by_length.with_aggregates(
    [ExpressionItem::new(gql_var("first"), "first")],
    [Reducer::Sum.of(gql_var("n"), "total")],
);
let frequent = by_first.where_expr(gql_var("total").gt(lit(1u32)));
let query = gql_return!(frequent; first = gql_var("first"), sentences = gql_var("total"));
```

The grouping boundary closes the incoming scope. Pass a property forward as
an explicit key or reducer input. This avoids a behavior observed in the
reference Runner where an ungrouped variable returned the last input value
for every group. The original bindings remain available to provenance.
Joining a new MATCH onto a grouped result remains outside this slice.

Run `cargo run -p gds --example dataset_bf_path_gql_groups` to inspect the
ordered contributors. See [runtime provenance](compute/FLOWQUERY-COMPUTE-PARITY.md)
for the relationship between each reducer's inputs and its source records.

## DISTINCT

FlowQuery's `parseWith` and `parseReturn` in `parsing/parser.ts` use grouped
operations for DISTINCT. BaseFrame uses the same rule. A projection with
keys and no reducers now groups by the entire tuple. Both lists cannot be
empty. Use `returning_distinct` for a final result or `with_distinct` to
bind each unique tuple for the next clause.

```rust,ignore
let texts = matching(node("s"), []).with_distinct([
    ExpressionItem::new(gql_col("s", "text"), "text"),
]);
let query = texts.aggregate([], [Reducer::Count.of(gql_var("text"), "n")]);
```

- Projection DISTINCT keeps the first appearance of each tuple. Repeated
  nulls in the same position with equal remaining keys form one group.
  Empty input produces no tuples. WITH DISTINCT closes the incoming scope.
- `CountDistinct` and `CollectDistinct` apply only to their own inputs.
  They skip nulls as in `parsing/functions/count.ts` and `collect.ts`.
  Other reducers in the same query still see every occurrence.
- For input `[2, 1, 2, null, 1, null]`, RETURN DISTINCT yields the three rows
  `2, 1, null`. CountDistinct returns `2` and CollectDistinct returns `[2, 1]`.
  Polars uses typed equality. JavaScript JSON serialization of arbitrary
  objects is outside the Rust DSL.

Run `cargo run -p gds --example dataset_bf_path_gql_distinct` to compare the
two forms and inspect the original sentence IDs.

## ORDER BY, SKIP and LIMIT

FlowQuery's `parsing/operations/order_by.ts` compares keys from left to right,
placing nulls first for ASC and last for DESC. BaseFrame uses the same null
placement and a stable Polars sort. Equal tuples retain incoming row order.
For a repeatable page across different input orders, include a unique final key.

```rust,ignore
let ranked = query.aggregate(
    [ExpressionItem::new(first, "first")],
    [Reducer::Count.of(gql_col("s", "id"), "sentences")],
).order_by([
    OrderItem::desc(gql_var("sentences")),
    OrderItem::asc(gql_var("first")),
]);
let page = ranked.skip(2).limit(2);
```

- `order_by` requires at least one key. Use `gql_var` for WITH names and
  RETURN aliases. Keys can combine named values, arguments and row expressions.
  An ordinary RETURN also accepts `gql_col` references to input properties,
  even if the result omits those properties. After aggregation or DISTINCT,
  only the projected aliases are in scope. Name a reducer before sorting by it.
- Modifiers execute in method order. A limit before grouping restricts the
  input rows. A limit after grouping restricts the groups. Both work on WITH
  and RETURN. The counts are nonnegative Rust `u32` values. Limit zero
  produces an empty table with the projected schema.
- The local FQ Runner implements LIMIT but rejects SKIP in a text query.
  `skip` is an Oculus DSL extension using a Polars slice. The external text
  parser is unchanged.

Run `cargo run -p gds --example dataset_bf_path_gql_order` to inspect two
pages of first-word counts with the contributing sentence IDs and Path replay.

## Ordered Directory results

Step 14 uses the [Step 13 walk](#inline-where-comparisons) with a different
projection. Open [Distinct Plugins](http://localhost:3000/baseframe?study=directory&query=distinct)
and choose **Collect**.

```gql
RETURN DISTINCT q.name AS plugin
ORDER BY plugin ASC
LIMIT 3
```

The [BF script](../../../../../model/examples/studio/app/data/pinakes/baseframe.ts)
names the filtered walk `shared`. Its last three statements are

```ts
const plugins = gql_return_distinct(graph, shared, gql_col("q", "name").alias("plugin"));
const ordered = order_by(plugins, asc("plugin"));
limit(ordered, 3);
```

The [inline adapter](../../../applications/collections/direct/baseframe.rs)
groups by the complete projected tuple, sorts from left to right, then
limits the output rows. Each sort key names an alias or a bound property.
After DISTINCT, a projected property resolves to its output alias and an
unprojected one is rejected. The inline subset accepts 1–32 sort keys and
an optional nonnegative u32 limit. The candidate budget still applies
before WHERE, grouping and limiting.

**Evidence per row.** Ordinary results retain a binding map at each
`bindings[i]`. For DISTINCT, that position contains a nonempty array of
binding maps, even for a single contributing path. Each map comes from one
[RowProvenance::rows](compute/provenance.rs) segment. Reading each segment
keeps parallel Links and preserves which Method went with which Plugin.
The [Agent](../../../../../model/src/execution/baseframe.ts) checks every path,
the projected values, tuple uniqueness, order and limit. The original study
also derives the ordered page and contributing method names independently
from installed declarations.

**Reference check.** The checkout of [FlowQuery](../../../../../ref/flowquery/src/parsing/operations/order_by.ts)
and `tsjson_cli` agreed on ordered rows and the set of contributing Link ids
per row for the first three names, the last two in descending order, a
two-key page of five Plugin/method pairs, four rows sorted by source
properties and a zero limit. On the 40-method Directory, eight paths
produce four distinct names. The first page contains DataFrame, GraphFrame
and LogicFrame. Each has one compile path and one collect path.
Polars orders text by UTF-8 bytes. JavaScript's UTF-16 ordering can differ
for supplementary characters.

```sh
cargo test --locked -p gds --test baseframe_tsjson
cargo test --locked -p gds --lib collections::dataset::base_frame::compute::provenance_tests
```

## Inline grouped WITH

Step 15 keeps the [Shared methods walk](#inline-where-comparisons) through
WHERE. [Method counts](http://localhost:3000/baseframe?study=directory&query=counts)
finishes it with

```gql
WITH q.name AS plugin, count(b.id) AS methods
RETURN plugin, methods
ORDER BY methods DESC, plugin ASC
```

The BF script names the same key and reducer input.

```ts
const counts = gql_return(graph, shared,
  gql_col("q", "name").alias("plugin"),
  gql_col("b", "id").count().alias("methods"),
);
order_by(counts, desc("methods"), asc("plugin"));
```

The inline reader accepts one grouped WITH. Name at least one property key
and one `count(binding.property)` using AS. RETURN must list every alias
once, in the desired output order. ORDER BY can use only those aliases.
This lets TSJSON carry one projection with `aggregate: "count"` on each
counted property. The Kernel lowers it through `with_aggregates` and
`returning_exprs`, exposing counts as i64. Global counts, COUNT DISTINCT,
a second WHERE and arbitrary WITH expressions are outside this reader.

Each group retains every matched path, even when a null input adds zero.
The Agent checks key agreement, recounts non-null inputs and rejects
duplicate groups or repeated paths. For the original study it also checks
the expected Plugin names and methods from declarations. This independent
check matters because correct arithmetic alone cannot detect a missing path.

The local FlowQuery runner and `tsjson_cli` agreed on ordered rows and
contributing Link IDs per group for the full study, a descending Plugin
page limited to two and LIMIT 0. Eight matches yielded four groups of two.
The [inline tests](../../../../tests/baseframe_tsjson.rs) also cover parallel
Links, nullable count inputs, empty matches and invalid scope.

## UNWIND

FlowQuery's `parsing/operations/unwind.ts` evaluates a list for each incoming
row and sends its elements downstream in order. Use `unwind(items, "word")`
after MATCH, LOAD or WITH. Read the element with `gql_var("word")`. Existing
bindings remain in scope. An element alias can replace a scalar binding.

```rust,ignore
let tokens = matching(node("s").with_label("Sentence"), [])
    .unwind_indexed(gql_split(gql_col("s", "text"), lit(" ")), "word", "position");
let rows = gql_return!(tokens;
    sentence = gql_col("s", "id"),
    position = gql_var("position"),
    word = gql_var("word"),
);
```

- A null or empty list emits zero rows. Each null element inside a list
  emits one row. Other scalar inputs fail validation.
- `unwind_indexed` is an Oculus extension exposing the zero-based offset
  within the current list. Positions restart for each incoming row.
  Element and position names must be nonempty, distinct and separate from
  graph and record bindings.
- The lazy plan filters empty containers before exploding the list. If
  positions are needed, a parallel integer range is exploded with it.
  Filters and ordering therefore preserve original positions.
- The typed operation requires an upstream query. Standalone UNWIND over
  literal arrays and the external text parser are outside this slice.

Run `cargo run -p gds --example dataset_bf_path_gql_unwind` to compare
token frequency with the number of distinct sentences containing each word.

## Correlated EXISTS and NOT EXISTS

The Kernel can now ask whether a graph supplies a witness for a row.
The equivalent FlowQuery query for the sentence example is

```cypher
MATCH (s:Sentence)
WHERE EXISTS {
    MATCH (s)-[:CONTAINS]->(t:Token)
    WHERE t.lemma = 'sing'
}
RETURN s.text AS sentence
```

```rust
let sentences = matching(node("s").with_label("Sentence"), []);
let occurrence = matching(
    node("s"),
    [outgoing("r", node("t").with_label("Token")).with_type("CONTAINS")],
).where_expr(gql_col("t", "lemma").eq(gql_arg("lemma")));
let hits = sentences.clone().where_exists(occurrence.clone());
let misses = sentences.where_not_exists(occurrence);
```

Run `cargo run -p gds --example dataset_bf_path_gql_exists`. Two occurrences
of “sing” establish one result for “Sing, sing!”. The negative query returns
“Fly!”. Both results agree with the local FlowQuery Runner.

- The inner MATCH uses the same Node and Link sources and statement arguments.
  At least one graph alias must be shared. Every shared alias contributes its
  identity to the correlation tuple. A change of binding kind is an error.
- A lazy Polars join tests membership against distinct inner tuples and
  preserves outer order and multiplicity. The Path can be serialized and replayed.
- Statement metadata includes inner graph reads. Local aliases leave scope
  at the predicate boundary. Runtime provenance stores matching rows in
  separate witness scopes under the selected outer row.
- The inner query accepts a directed fixed-hop MATCH with one or more Links
  and optional WHERE filters and correlated subqueries. A filter can read
  its own pattern bindings, enclosing graph bindings, local subquery values
  and statement arguments.

### Correlated subquery values

A filter decides which outer rows survive. A value subquery keeps each outer
row and makes its result available by a fresh alias. The sentence example
uses the same pattern for three questions.

```rust
let evidence = sentences
    .with_exists(occurrence.clone(), "found")
    .with_count(occurrence.clone(), "count")
    .with_collect(occurrence, gql_col("t", "text"), "forms");
let query = gql_return!(evidence;
    sentence = gql_col("s", "text"),
    found = gql_var("found"),
    count = gql_var("count"),
    forms = gql_var("forms"),
    exact = gql_any(gql_var("forms"), |form| form.eq(gql_arg("lemma"))),
);
```

| Sentence | EXISTS | COUNT | COLLECT | Any surface form equals “sing” |
| --- | --- | --- | --- | --- |
| Sing, sing! | true | 2 | ["Sing", "sing"] | true |
| Fly! | false | 0 | [] | false |

The subquery nodes in the query tree lower to lazy Polars operations on
the Path. Each branch groups by the shared identities before joining to
the outer rows. EXISTS needs only distinct identities. COUNT counts matching
rows, including parallel Links. COLLECT takes one inner expression and keeps
duplicate values and null positions in traversal order. An unmatched row
receives an empty list with the projected element type. This differs from
the aggregate `Reducer::Collect`, which drops nulls.

The resulting variables can feed WHERE, WITH, UNWIND and RETURN. For example,
`where_expr(gql_in(lit("sing"), gql_var("forms")))` selects sentences with
that exact surface form. The metadata crawler records the inner reads and
the cell trace points to the shared outer identities. Each value currently
has its own branch.

### Nested subqueries and witness provenance

The example uses a partial lexicon in which both occurrences of “sing”
have a HAS_LEMMA Link and “Fly” has none. The FlowQuery equivalent is

```cypher
MATCH (s:Sentence)
RETURN s.text AS sentence,
  COLLECT {
    MATCH (s)-[:CONTAINS]->(t:Token)
    RETURN COUNT { MATCH (t)-[:HAS_LEMMA]->(l:Lemma) } AS n
  } AS counts,
  COLLECT {
    MATCH (s)-[:CONTAINS]->(t:Token)
    WHERE EXISTS { MATCH (t)-[:HAS_LEMMA]->(l:Lemma) }
    RETURN t.text
  } AS linked
```

| Sentence | counts | linked |
| --- | --- | --- |
| Sing, sing! | [1, 1] | ["Sing", "sing"] |
| Fly! | [0] | [] |

The zero records a token with no matching Link in this graph. The empty
list records that no token passed the existence filter. Neither establishes
that the word has no lemma outside this graph.

With `Runner::with_provenance()`, each contributing `RowSegment` has
`subqueries` in evaluation order. Each `SubqueryTrace` carries the operation,
its optional value alias and the ordered `witnesses` for that invocation.
A witness is a `RowProvenance` with access to its contributing segments. For “Fly!”, the counts branch has one
token witness whose own count branch has zero witnesses. The linked branch
has zero witnesses. Filtered-out candidates are absent. For grouped output,
use `runner.provenance()[i].rows()` to inspect each contributor separately.

Polars groups the hidden binding snapshots with each result in the same
plan. The decoder restores one scope per level, retaining the individual
Link identities even for repeated values. Capture costs space proportional
to the evidence retained. Plain execution skips those snapshots. Serialized
public Paths replay the values. Witness trees belong to the traced run.

### Graph bindings across enclosing scopes

Run `cargo run -p gds --example dataset_bf_path_gql_scope`. Two sentences
share a Word node for “birds”. Both actions are possible for this subject.
Which action does each sentence actually contain?

```cypher
MATCH (s:Sentence)-[:SUBJECT]->(w:Word)
RETURN s.text AS sentence,
  COLLECT { MATCH (w)-[:ACTION]->(v:Verb) RETURN v.text } AS possible,
  COLLECT {
    MATCH (w)-[:ACTION]->(v:Verb)
    WHERE EXISTS { MATCH (s)-[:VERB]->(v) }
    RETURN v.text
  } AS observed
```

| Sentence | Possible | Observed |
| --- | --- | --- |
| Birds sing. | ["sing", "fly"] | ["sing"] |
| Birds fly. | ["sing", "fly"] | ["fly"] |

The innermost test uses the sentence `s` from the outer scope and the verb
`v` from the intervening scope. The middle MATCH never names `s`. The
metadata crawler and Kernel lowering walk the branch for graph aliases,
including those read by descendant MATCH, WHERE and COLLECT expressions.
The lazy plan carries the required enclosing identities through that middle
scope. It deduplicates the correlation tuples before joining them to the
local matches, preserving parallel outer rows without multiplying their
answers. With provenance enabled, the inner VERB Link connects the original
sentence to the observed verb. Intermediate witnesses expose their own
pattern bindings and nested traces.

### Enclosing WITH values in graph subqueries

The second query in `dataset_bf_path_gql_scope` computes the words of
each sentence once. A nested graph predicate reads both that list and a
scalar search term. The corresponding FlowQuery expression is

```cypher
MATCH (s:Sentence)-[:SUBJECT]->(w:Word)
WITH s, w, split(replace(s.text, '[.]', ''), ' ') AS words, 'sing' AS target
RETURN s.text AS sentence, words, target,
  COLLECT {
    MATCH (w)-[:ACTION]->(v:Verb)
    WITH toLower(v.text) AS form, words AS terms
    WITH form, form IN terms AS present, form = target AS wanted
    WHERE present AND wanted
    RETURN form
  } AS selected
```

| Sentence | words | target | selected |
| --- | --- | --- | --- |
| Birds sing. | ["Birds", "sing"] | sing | ["sing"] |
| Birds fly. | ["Birds", "fly"] | sing | [] |

Use `gql_var` in a branch predicate or COLLECT projection to read a value.
The query tree distinguishes graph aliases from free expression variables.
A nested subquery can supply a local alias for later expressions in its
scope. The caller keeps its own value when the branch finishes. The cell
trace for `selected` includes the source property `s.text` through `words`
even though the inner MATCH names only `w` and `v`.

The Kernel imports only referenced variables. Equal graph identities can
occur with different values after UNWIND. When a branch imports a value,
the Path indexes the incoming rows and caches that enumeration for both
sides of the join. The index keeps occurrences separate without comparing
list contents. It is removed from the result. Graph-only branches continue
to share work across duplicate identity tuples.

### Local WITH clauses and witness values

Inside a correlated MATCH, `gql_with!` can compute local scalar and list
values for WHERE, a subsequent WITH, a deeper subquery or the final COLLECT
expression. In the example the first local clause normalizes a candidate
verb. The second computes two Boolean values from that form. The enclosing
sentence supplies `words` and `target`.

All expressions in one WITH read the incoming scope. If a clause replaces
`score` and also defines `original = gql_var("score")`, the latter reads
the previous score. A newly introduced alias is available in the next
clause. The Kernel discovers free variables by visiting clauses backwards,
removing all the aliases defined together before examining their inputs.
This keeps local names private and preserves dependencies on enclosing
values. Like BaseFrame's outer scalar WITH, local WITH retains earlier
bindings unless explicitly rebound.

With provenance enabled, `witness.local_with` stores one map of typed,
single-row Series per local WITH in execution order. For the surviving
“sing” witness, `local_with[0]["form"]` contains “sing” and
`local_with[1]["present"]` and `local_with[1]["wanted"]` both contain true.
The snapshots follow the witness through filtering and grouping. They
preserve earlier assignments even when a later WITH reuses an alias.
Rejected candidates have no witness entry. Plain execution skips these
snapshots.

### Aggregated WITH inside a correlated subquery

Run `cargo run -p gds --example dataset_bf_path_gql_exists`. The sentence
example asks how many tokens have the lemma “sing” and which lemmas recur.

```cypher
MATCH (s:Sentence)
RETURN s.text AS sentence,
  COLLECT {
    MATCH (s)-[:CONTAINS]->(t:Token)
    WHERE t.lemma = 'sing'
    WITH count(t.id) AS n
    RETURN n
  } AS sing_counts,
  COLLECT {
    MATCH (s)-[:CONTAINS]->(t:Token)
    WITH t.lemma AS lemma, count(t.id) AS n
    WHERE n > 1
    RETURN lemma
  } AS repeated
```

| Sentence | sing_counts | repeated |
| --- | --- | --- |
| Sing, sing! | [2] | ["sing"] |
| Fly! | [0] | [] |

Use `with_aggregates` inside a branch. Each outer row supplies a private
grouping key in addition to any authored keys. A global reduction over no
matches still emits one group. A keyed reduction over no matches emits
none. A subsequent COUNT counts the surviving groups. WHERE and scalar
WITH read the projected keys and reducer outputs. As at the top level, an
aggregated WITH closes the previous binding scope.

The Kernel records each surviving group as one witness. Its `values` hold
keys and reducer results, `inputs` hold the original operands including null
positions, and `rows()` yields the contributing graph bindings. For “Sing,
sing!” the repeated lemma is supported by two separate token IDs. The
zero-count group for “Fly!” has no contributing rows. Local WITH values
computed before grouping belong to the individual contributors. Later
assignments belong to the group. A second reduction can consume the
first result. For example, after `with_distinct` followed by a global count,
`witness.groups` holds the distinct groups and `witness.rows()` still reaches
the original Links, including parallel Links.

The public type of `SubqueryTrace::witnesses` is now `Vec<RowProvenance>`.
Code that explicitly expected `Vec<RowSegment>` should use `rows()` on each
witness to access its individual segments. Ordinary single-row witnesses
retain direct access to `binding()` and `local_with`.

**Reference difference.** The local FlowQuery Runner produced the table
above when queried separately for each sentence. In a separate multi-row
probe with two, one and zero matches, its COLLECT of an aggregated count
returned `[2]`, `[2, 3]`, `[2, 3, 3]`. BaseFrame intentionally isolates
the invocations and returns `[2]`, `[1]`, `[0]`, consistent with running
the reference once for each outer row.

### Local UNWIND inside a subquery

Run `cargo run -p gds --example dataset_bf_path_gql_scope`. The final query
expands a sentence into words and tests each word against the subject’s
actions. A second branch matches the verb first and expands it into letters.

```cypher
MATCH (s:Sentence)-[:SUBJECT]->(w:Word)
WITH s, w, split(replace(s.text, '[.]', ''), ' ') AS words
RETURN s.text AS sentence,
  COLLECT {
    UNWIND words AS word
    WITH word WHERE EXISTS {
      MATCH (w)-[:ACTION]->(v:Verb) WHERE v.text = word
    }
    RETURN word
  } AS actions,
  COLLECT {
    MATCH (s)-[:VERB]->(v:Verb)
    UNWIND split(v.text, '') AS letter
    RETURN letter
  } AS letters
```

| Sentence | actions | letters |
| --- | --- | --- |
| Birds sing. | ["sing"] | ["s", "i", "n", "g"] |
| Birds fly. | ["fly"] | ["f", "l", "y"] |

Use `AstNode::OuterRow.unwind(gql_var("words"), "word")` to start a
collection branch directly from one enclosing row. Use `.unwind(...)`
on an existing branch after MATCH, WITH or grouping. Both forms also
support `unwind_indexed`. The new `OuterRow` leaf is valid only as the
input of an initial subquery UNWIND. A collection-only branch requires
no Link provider. A nested MATCH still uses the statement’s graph sources.

The input list is evaluated before its local element and position aliases
are bound. Reusing the input name leaves the enclosing variable unchanged.
An empty or null list emits no witnesses. Duplicate elements and real null
elements each have their own occurrence. The witness trace preserves the
original index through filtering, so “sing” remains at index 1 after “Birds”
is removed. If a group is later expanded, the new occurrence belongs to
the group witness. Earlier occurrences remain on its contributing `rows()`.

Each inner MATCH still needs a shared graph identity. Disconnected graph
scans and changes to the external text parser remain outside this subset.

### Local ordering and pagination

Use `order_by`, `skip` and `limit` on a branch before passing it to
`with_collect`, `with_count` or an existence test. The second example in
`cargo run -p gds --example dataset_bf_path_gql_order` pages through words
independently for each sentence.

```rust,ignore
let words = AstNode::OuterRow
    .unwind(gql_split(gql_col("s", "text"), lit(" ")), "word")
    .order_by([OrderItem::asc(gql_var("word"))]);
let pages = matching(node("s").with_label("Sentence"), [])
    .with_collect(words.clone().limit(2), gql_var("word"), "first")
    .with_collect(words.skip(2).limit(2), gql_var("word"), "second")
    .with_exists(AstNode::OuterRow.unwind(gql_var("second"), "rest"), "has_more");
```

| Sentence | First page | Second page | has_more |
| --- | --- | --- | --- |
| time flies away | ["away", "flies"] | ["time"] | true |
| birds sing softly | ["birds", "sing"] | ["softly"] | true |
| fly | ["fly"] | [] | false |

The sort is stable and accepts multiple keys, including enclosing variables.
Each slice counts the remaining rows independently per invocation. Thus
`skip(1).limit(1)` returns the second row if present, while
`limit(1).skip(1)` returns none. A page can select whole groups or individual
matches. Witnesses follow the selected rows. For “time flies away” the
original UNWIND positions on the first page are 2 and 1.

The Kernel combines consecutive SKIP and LIMIT operations into one interval
and uses a cumulative count over the caller index. Adjacent independent
value subqueries share the indexed input. A branch that reads an earlier
result, such as `has_more` reading `second`, receives the updated frame.

**Reference differences.** The local TypeScript Runner returned the same
first pages with `ORDER BY word LIMIT 2`. It rejected SKIP. Without ORDER BY,
a bare LIMIT 1 in the same COLLECT returned a word only for the first
sentence. Oculus applies LIMIT independently even without sorting. SKIP
is a Rust DSL extension. The external text parser is unchanged.

## Limits

Polars owns numeric types, null propagation, string/regex behavior and errors.
This does not emulate FQ's JS coercions, truthiness, UTF-16 string lengths or
host-object behavior. Well-typed scalar examples are compared to FQ without
claiming equivalence for those edge cases. Inline aggregates in scalar expressions, windows, selectors,
row-changing operations inside scalar expressions, general subqueries, scalar
pattern expressions, custom functions and automatic Cypher grouping are pending.
[Scalar LET reads](FLOWQUERY-BINDINGS-PARITY.md#scalar-let-reads) use `gql_binding`.
The external text parser is unchanged; this extends the internal Rust DSL.

The local FQ `size` documentation mentions strings, but its implementation
currently requires an array. Native Polars character/byte counts are therefore
an extension here, not a verified port of a corresponding FQ string function.

Run `cargo run -p gds --example dataset_bf_path_gql_expressions`. Tests under
`gql_expression/tests.rs` exercise joined Node/Link expressions, arguments and
reruns, constant/empty-match cardinality, null/conditional handling, LOAD
records, scope/type/alias errors, plan replay and lowered-plan serialization.
