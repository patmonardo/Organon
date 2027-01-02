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
[Studio](http://localhost:3000/catalog?view=gql&query=shared).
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
collisions. Strict property reads, variable bindings and arguments must
resolve. Use [gql_property_or_null_expr](#path-weights) to allow an absent
property column on a graph entity.
RETURN establishes the final columns. Each run binds current arguments. Plans remain inspectable,
replayable and serializable through the existing BaseFrame Path.

## Function catalog

[gql_functions](../dsl/functions/graph/catalog.rs#L49) returns a typed list of
Polars records. Supply `None` for all 51 native entries, or pass an exact
category at construction. [Category counts](../../../../tests/base_frame_api.rs#L655)
are 40 scalar, 5 predicate and 6 aggregate. An [unknown category](../../../../tests/gql_opencypher.rs#L2651)
returns an empty list with the same nested schema. Use `aggregate` here.
The FlowQuery runner returned no entries for `aggregation`, even though
its [example](../../../../../ref/flowquery/src/parsing/functions/functions.ts)
uses that spelling.

To find the functions that accept a Path, start with one input row.

```rust,ignore
let field = |name: &str| gql_field(gql_var("f"), name);
let rows = input
    .unwind(gql_functions(Some("scalar")), "f")
    .unwind(field("parameters"), "p")
    .where_expr(gql_field(gql_var("p"), "name").eq(lit("path")));
let query = gql_return!(rows;
    name = field("name"),
    builder = field("builder"),
    result = gql_field(field("output"), "type")
);
```

See [the three results](FLOWQUERY-TRACKER.md#function-catalog) and the
[saved Path test](../../../../tests/gql_opencypher.rs#L2622).

| Field | Meaning |
| --- | --- |
| `name`, `category` | Together identify one signature. Both `sum` entries return a number. |
| `builder` | Primary Rust entry point. For example, `gql_sum` maps list elements and `Reducer::Sum` combines rows. |
| `description` | What the operation does, including relevant native alternatives. |
| `parameters` | Ordered records with `name`, `type`, `description` and Boolean `required`. Zero arguments give an empty list. |
| `output` | Record with `type` and `description`. Arrays also have `items.type`. Other outputs have null `items`. |
| `examples` | FlowQuery statements. The native text readers still have their own syntax limits. |

The types follow the [FlowQuery query signatures](../../../../../ref/flowquery/src/parsing/functions/function_metadata.ts).
For example, `path` has query type `array`. Rust takes the binding name,
and BaseFrame stores a record containing two lists. A time input can be
omitted in FlowQuery. Pass `gql_timestamp()` to capture the clock in Rust
and supply an explicit zone for a local view.

**Reference check.** The local comparison matched all 70 declared parameter
names and types in order. [Five differences](../../../../tests/gql_opencypher.rs#L2577)
follow the runtime. [join](../../../../../ref/flowquery/src/parsing/functions/join.ts)
and [split](../../../../../ref/flowquery/src/parsing/functions/split.ts)
default to an empty separator. [round](../../../../../ref/flowquery/src/parsing/functions/round.ts)
accepts omitted precision. [substring](../../../../../ref/flowquery/src/parsing/functions/substring.ts)
accepts omitted length. [stringify](../../../../../ref/flowquery/src/parsing/functions/stringify.ts)
accepts an optional indent, giving BaseFrame 71 parameters. The runner
returned −2 for `round(-2.5)`, `ling` for `substring('sapling', 3)` and
compact JSON for `stringify({age:7}, 0)`.

Descriptions and examples are authored here. The catalog omits
heterogeneous sample values and recursive property descriptions.
The [static table](../dsl/functions/graph/catalog/entries.rs#L57) travels
with the saved plan as a literal. It does not register new executable code.

### Catalog audit

The [tracker](FLOWQUERY-TRACKER.md#catalog-audit) counts entries by
category and name. Each example in the [native catalog](../dsl/functions/graph/catalog/entries.rs)
has a [Rust expression](../../../../tests/flowquery_catalog.rs#L34).
The test evaluates each example on a graph with two Items and one USES
Link. It [encodes the result and replays the plan](../../../../tests/flowquery_catalog.rs#L203).
The optional [comparison](../../../../tests/flowquery_catalog/compare.cjs)
runs the same examples in a temporary FlowQuery memorygraph in UTC.
[Nine list and range examples](../../../../tests/flowquery_catalog.rs#L233) each
require one row with a null cell. Returning no rows fails the comparison.

| Comparison | Examples | What is checked |
| --- | ---: | --- |
| Direct | 95 | Values after JSON transport, including row and list order, multiplicity and temporal records. |
| Graph | 3 | `id`, `nodes` and `relationships` use textual IDs for comparison. Check visited Node names, Link type, properties and endpoints. BaseFrame carries additional graph columns. |
| Discovery | 1 | `functions('aggregate')` returns the same ordered category and name pairs. The full catalog signatures are checked separately. |
| Variable results | 2 | `rand()` lies in [0, 1). `timestamp()` falls within the run in epoch milliseconds. Each native value repeats on replay. |

**FlowQuery's own examples.** A separate reference-only run used the 95
examples published by the 51 non-async entries at `11d8abb`. With two
Person Nodes and a KNOWS Link, 91 returned rows, one returned no rows and
three raised errors. These are distinct from the 101 paired examples above.

- `functions('aggregation')` yielded no rows after UNWIND. Use `aggregate`.
- [Bare clocks](FLOWQUERY-TRACKER.md#time-and-local-time) failed in both `time` and `localtime`. BaseFrame accepts them.
- The [predicate sum](#ranges-lookup-and-predicate-sums) example with WHERE before the projection failed to parse. The accepted order gives 18.

```cypher
WITH [1, 2, 3, 4] AS nums
RETURN sum(n IN nums | n * 2 WHERE n > 1) AS total
```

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
  signed length. `gql_substring_expr` takes the same arguments as expressions.
  Both now use UTF-16 code units and swap reversed endpoints after clamping.
  For `'a😀b'`, start 1 and length 2 return `'😀'`. A cut inside the emoji
  would produce an unpaired surrogate in JavaScript. BaseFrame reports an
  error because Polars strings require valid UTF-8. Earlier fixed-offset
  plans used scalar offsets. Use `cypher::substring` for scalar offsets.
* `gql_string_distance` divides the Levenshtein edit count by the longer
  UTF-16 length, matching the reference even for supplementary characters.
  Two empty strings score zero. A missing operand yields null.

Distance runs as a named elementwise Rust function in the Polars plan.
It reuses one row of costs across a batch. BaseFrame validates both operands
and admits only this implementation. When restoring a distance plan,
`GDSPlan::from_bytes` recognizes the exact versioned function identifier
and reconstructs the Rust expression. This depends on Polars 0.55.2's named
function encoding. Retest the serialized Path when upgrading Polars.

## String predicates

```rust,ignore
let keep = gql_starts_with(gql_col("r", "name"), lit("Jo"))
    .and(gql_ends_with(gql_col("r", "name"), lit("s")).not());
let query = gql_return!(query.where_expr(keep);
    name = gql_col("r", "name"),
    hits = gql_comprehension(
        gql_col("r", "words"),
        |word| gql_contains(word, gql_col("r", "term")),
        |word| word,
    ),
);
```

[John and Jonathan](../../../../tests/gql_opencypher.rs#L5008) pass the
name filter. Jones fails the suffix test. Each surviving row searches
its own list using its own term. Both source cells appear in the trace.

The [six helpers](FLOWQUERY-TRACKER.md#string-predicates) share a
[Polars implementation](../../dataframe/row_functions/strings.rs#L632).
A literal UTF-8 match has the same result on the underlying byte views.
[Search terms](../../../../tests/gql_opencypher.rs#L4917) may vary by row
on either side. No regex escaping, case folding or Unicode normalization
is applied. For example, `'['` matches a literal opening bracket and
a decomposed accent differs from its precomposed form.

[FlowQuery](../../../../../ref/flowquery/src/parsing/expressions/operator.ts#L256)
returns 1 or 0 for text pairs. BaseFrame returns Booleans. Both inputs
are evaluated before the null check. If either is null, the result is
null. Otherwise the FlowQuery helpers require two strings. The
[Cypher string operators](https://neo4j.com/docs/cypher-manual/current/expressions/predicates/string-operators/)
return null for non-string inputs. Use `.not()` to negate any of the
[three tests](../../../../tests/gql_opencypher.rs#L4885) while preserving
nulls. [CASE and coalesce](../../../../tests/gql_opencypher.rs#L4986) skip
type errors on unused branches. Successful projections replay from the
serialized plan.

## openCypher string functions

Use the Rust `cypher` namespace for the twelve functions in the
openCypher 9 string chapter, Tables 168–179.

```rust,ignore
let query = gql_with!(matching(node("t"), []); only
    token = cypher::trim(gql_col("t", "word")),
    offset = gql_col("t", "offset"),
);
let query = gql_return!(query;
    initial = cypher::left(gql_var("token"), lit(1i64)),
    rest = cypher::substring(gql_var("token"), gql_var("offset"), None),
    display = cypher::replace(gql_var("token"), lit("."), lit(" ")),
);
```

| Rust helper | Rule and evidence |
| --- | --- |
| [substring](../dsl/functions/graph/cypher.rs#L272) | Start at zero. `None` takes the remainder. Zero length gives empty text. For present text, negative or explicitly null bounds fail. See the [openCypher default-length example](https://github.com/opencypher/openCypher/blob/master/tck/features/expressions/string/String1.feature). |
| [left and right](../dsl/functions/graph/cypher.rs#L281) | Require a positive integer length. An oversized length returns the whole string. |
| [replace](../../dataframe/row_functions/strings.rs#L200) | Replace every literal match. Polars handles fixed patterns and replacements. A per-row pattern or replacement uses Rust string replacement. A null operand gives null. |
| [split](../dsl/functions/graph/cypher.rs#L337) | Split on a literal delimiter. A null string or delimiter gives null. |
| [trim, ltrim and rtrim](../dsl/functions/graph/cypher.rs#L315) | Use Polars whitespace removal on both ends, the start or the end. |
| [string_reverse](../dsl/functions/graph/cypher.rs#L328) | Polars keeps combining marks attached to their base. Use `cypher::reverse` for Lists. |
| [to_lower, to_upper and to_string](../dsl/functions/graph/cypher.rs#L294) | Use Unicode case conversion and [scalar display](../dsl/functions/graph/cypher.rs#L297). |

Substring, left and right count Unicode scalar values, as does
`cypher::string_size`. A combining mark has its own position. For example,
the first scalar of `e` followed by a combining acute accent is `e`.
The [list and broadcast tests](../../../../tests/gql_opencypher.rs#L1489)
exercise these offsets inside a List and across rows.

The [bounds check](../../dataframe/row_functions/strings.rs#L35) feeds Polars
slice, head and tail. A null source suppresses bounds errors for that row.
In a [conditional expression](FLOWQUERY-TRACKER.md#conditional-evaluation)
only a reached branch checks its bounds strictly. An [internal copy](../../dataframe/row_functions/strings.rs#L80)
determines which rows reach a later branch without rejecting skipped rows.
The result and branch trace are checked against [native examples](../../../../tests/gql_opencypher.rs#L1385).

## Formatted strings

FlowQuery parses the expressions inside an f-string. In the Rust DSL,
[gql_format](../dsl/functions/graph.rs#L803) accepts ordinary expressions
alongside a [DataFrame template](../../dataframe/functions/misc.rs#L86).

```rust,ignore
let query = gql_with!(matching(node("t"), []); only
    word = gql_col("t", "word"),
    count = gql_col("t", "count"),
);
let label = gql_format("{word} × {}", [gql_var("count")])?;
let query = gql_return!(query; label = label);
```

- `{word}` resolves a WITH alias. For a property or calculation, pass the
  expression to `{}` or use a numbered slot like `{0}`. Use doubled braces
  for literal braces. The template follows Polars field syntax.
- [Display rules](../../dataframe/row_functions/strings.rs#L385) turn null
  into empty text and a List into comma-separated elements. The number
  2.0 displays as `2`. The text `"2.0"` stays unchanged. Exponents follow
  [the scalar rules](#number-formatting). For a record, select a field or
  render JSON with `gql_stringify`.
- The [expression check](gql_expression.rs#L289) verifies the insertion
  count and UTF-8 positions. Binding checks still visit the arguments.
  The [examples](../../../../tests/gql_opencypher.rs#L1638) trace the inputs
  through WITH and replay the saved Path.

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

### FlowQuery numeric text

[The two helpers](../dsl/functions/graph.rs#L87-L98) share a
[text parser](../../dataframe/row_functions/number.rs#L64) and finish with
a strict Polars cast. The parser trims the same whitespace as `trim`,
including U+FEFF. Signs work on decimal numbers and `Infinity`.
[Radix prefixes](../../dataframe/row_functions/number.rs#L86) are
case-insensitive and require unsigned digits.

| Text | `gql_to_integer` | `gql_to_float` |
| --- | ---: | ---: |
| `0x10`, `0B11`, `0o17` | 16, 3, 15 | 16.0, 3.0, 15.0 |
| `-0x10`, `0x`, `0b2`, `0x1_2` | error | error |
| `inf`, `infinity`, `NaN` | error | error |
| `1e400`, `Infinity` | error | positive infinity |
| `-1e-400` | 0 | negative zero |

[Integer conversion](../../../../tests/gql_opencypher.rs#L2786) truncates
toward zero. A stored Int64 keeps `9007199254740993` exactly. Text with
those digits rounds to `9007199254740992` through Float64. Even the text
`9223372036854775807` rounds up to 2⁶³ and fails the Int64 cast.
FlowQuery allows infinity as an integer result. BaseFrame rejects
nonfinite values and overflow.

[Mixed inputs](../../../../tests/gql_opencypher.rs#L2675) and
[rounding tests](../../../../tests/gql_opencypher.rs#L2747) cover replay.
[Branch masks](gql_expression.rs#L419) keep malformed text in a skipped
`CASE` or `coalesce` branch from failing the row, including
[inside a list](../../../../tests/gql_opencypher.rs#L2704).

### Nested values in toString

[FlowQuery](../../../../../ref/flowquery/src/parsing/functions/to_string.ts)
and [gql_to_string](../dsl/functions/graph.rs#L102) keep a null cell
missing and encode a list or record as compact JSON. The [live comparison](../../../../tests/flowquery_catalog.rs#L83)
covers integers, floats, lists and a record. For a different indentation use
[gql_stringify_with_indent](../dsl/functions/graph.rs#L350).

```rust,ignore
let query = gql_return!(rows;
    whole=gql_to_string(gql_var("groups")),
    nested=gql_map(gql_var("groups"), gql_to_string)
);
```

For `groups = [[1, 2], [], null, [3, null]]`, the [two projections](../../../../tests/gql_property_maps.rs#L366)
work at different levels.

| Column | Result |
| --- | --- |
| `whole` | One string containing `[[1,2],[],null,[3,null]]` |
| `nested` | A list of strings and a null cell, `["[1,2]", "[]", null, "[3,null]"]` |

The [registered operation](../../dataframe/row_functions/strings.rs#L243)
uses the Polars JSON writer with the outer validity bitmap. The
[JSON formatter](../../dataframe/row_functions/strings.rs#L338) keeps
quoted keys and values intact. For example, `[1.0, 2.5, -0.0]` renders
as `[1,2.5,0]`. The string `"42.0"` stays unchanged.

[Binary fields](../../../../tests/gql_property_maps.rs#L480) fail validation.
A property Map uses the physical list of key/value entries documented
under [Property Maps](#property-maps). The [Cypher helper](../dsl/functions/graph/cypher.rs#L297)
keeps its existing scalar conversion.

### Number formatting

[Scalar conversion](../../dataframe/row_functions/strings.rs#L300) keeps
the shortest digits Polars supplies and uses decimal notation for
magnitudes from 10⁻⁶ up to, but excluding, 10²¹. Negative zero prints as
`0`. These rules also apply to numbers in formatted strings.

| Numeric value | Scalar text | Inside a JSON list |
| --- | --- | --- |
| 10⁻⁷ | `1e-7` | `[1e-7]` |
| 10⁻⁶ | `0.000001` | `[0.000001]` |
| 10²⁰ | `100000000000000000000` | `[100000000000000000000]` |
| 10²¹ | `1e+21` | `[1e+21]` |
| Negative infinity | `-Infinity` | `[null]` |
| NaN | `NaN` | `[null]` |

[Lists and templates](../../../../tests/gql_opencypher.rs#L2831) cover
the smallest positive Float64 and the largest finite Float64.
[Compact and indented JSON](../../../../tests/gql_opencypher.rs#L2882)
preserve quoted text, field order and exact Int64 digits. For instance,
the key `"1e20"` stays literal. Indentation never reparses a number.
Float32 uses the shorter digits of its own Polars type.

### openCypher numeric conversions

`cypher::to_integer` and `cypher::to_float` accept numeric, string and null
inputs. A bad string or empty text yields null. A Boolean, a List or a
record fails type checking. Both functions trim surrounding whitespace.

```rust,ignore
let query = gql_return!(load;
    confidence = cypher::to_float(gql_col("t", "raw")),
    counts = gql_map(gql_col("t", "counts"), cypher::to_integer),
);
```

The [integer examples](https://github.com/opencypher/openCypher/blob/master/tck/features/expressions/typeConversion/TypeConversion2.feature)
include decimal text in a List. [Float conversion](https://github.com/opencypher/openCypher/blob/master/tck/features/expressions/typeConversion/TypeConversion3.feature)
keeps fractional values. The [Kernel implementation](../../dataframe/row_functions.rs#L1069)
uses Int64 and Float64. Integer conversion truncates toward zero. It reads
the integer part of ordinary decimal text directly, preserving
`9007199254740993` in `'9007199254740993.9'`. Exponent notation goes through
Float64 and can round. Integers outside the Int64 range yield null.

## Time and local time

The [clock helpers](../dsl/functions/graph/temporal.rs#L36) accept every
calendar input, a Polars `Time` column or [time-only text](../../dataframe/row_functions/temporal/clock.rs).
Only `gql_time` and `gql_local_time` accept a clock without a date.

```rust,ignore
let tokyo = TimeZone::opt_try_new(Some("Asia/Tokyo"))?.unwrap();
let query = gql_with!(load; only
    utc = gql_time(gql_col("r", "s")),
    local = gql_local_time(gql_col("r", "s"), tokyo),
);
let query = gql_return!(query;
    utc = gql_field(gql_var("utc"), "formatted"),
    local = gql_field(gql_var("local"), "formatted"),
);
```

| Input `s` | UTC | Tokyo |
| --- | --- | --- |
| `12:30` | `12:30:00.000Z` | `21:30:00.000` |
| `00:15:00+01:00` | `23:15:00.000Z` | `08:15:00.000` |
| `23:59:59.987654321Z` | `23:59:59.987Z` | `08:59:59.987` |

Use two digits per field in `HH:MM` or `HH:MM:SS`. Seconds may have
one to nine decimal places. An optional `Z`, `z` or signed `±HH:MM` offset
sets the source zone. Unzoned clocks use UTC. Clock fields and formatted
output truncate to milliseconds. Null stays null. Invalid times such as
`24:00` and `12:60` fail on [selected rows](../../../../tests/gql_opencypher.rs#L2166).

For a bare clock, the source date is January 1 of the UTC year captured
when building the expression, as for a Map with only an hour and minute.
Apply the source offset first, then let Polars convert the instant to the
requested zone. Supply a full datetime for date-specific offsets. In
[New York](../../../../tests/gql_opencypher.rs#L2104), `12:30` displays as
`07:30:00.000` and `2024-07-01T12:30:00Z` as `08:30:00.000`.
[Native Time and list tests](../../../../tests/gql_opencypher.rs#L2122)
reopen the saved Path. See the [FlowQuery comparison](FLOWQUERY-TRACKER.md#time-and-local-time).

## Signed calendar durations

Use [gql_duration](../dsl/functions/graph/temporal.rs#L117) with text,
a Map or a record. [Text](../../dataframe/row_functions/temporal/duration.rs#L12)
can take one leading sign, as in `-P1DT2H`, or signs on individual
components, as in `P1DT-2H`. Combining both forms is an error.

```rust,ignore
let query = gql_with!(load; only
    span = gql_duration(gql_col("r", "s")),
);
let query = gql_return!(query;
    months = gql_field(gql_var("span"), "totalMonths"),
    days = gql_field(gql_var("span"), "totalDays"),
    seconds = gql_field(gql_var("span"), "totalSeconds"),
    text = gql_field(gql_var("span"), "formatted"),
);
```

| Input | Months | Days | Seconds | Formatted |
| --- | --- | --- | --- | --- |
| `-P1.5Y` | −18 | 0 | 0 | `-P1Y6M` |
| `P0.5W` | 0 | 3 | 43200 | `P3DT12H` |
| `P2DT-1H` | 0 | 2 | −3600 | `P2DT-1H` |
| `PT-0.25S` | 0 | 0 | 0 | `-PT0.250S` |

- Multiply the fractional year by 12 and add the fractional month.
  The sum must be integral. `P0.1Y0.8M` yields two months. `P1.2Y`
  would require a choice of month length and fails.
- A week has seven days. Split each remaining day fraction using 24 hours.
  Whole days stay in `totalDays`. The `days` field already includes whole
  weeks, so adding weeks again would double count them.
- `totalSeconds` sums the whole clock fields. Read the signed remainder
  from `milliseconds` and `nanoseconds`. For `PT-0.25S` the remainder is
  −250 milliseconds. The [formatter](../../dataframe/row_functions/temporal/duration.rs#L109)
  preserves the sign even when the whole seconds field is zero.

The [replay test](../../../../tests/gql_opencypher.rs#L2309) compares
the whole record from text, component input and reparsed output.
See the [FlowQuery differences](FLOWQUERY-TRACKER.md#signed-durations-and-calendar-fractions).

## Temporal component Maps

The [FlowQuery calendar constructors](../../../../../ref/flowquery/src/parsing/functions/temporal_utils.ts)
accept components as well as strings. Pass a property Map or a record
from LOAD to the existing [Rust helpers](../dsl/functions/graph/temporal.rs#L22).
This comparison uses FlowQuery in UTC.

```rust,ignore
let parts = gql_map_literal([
    ("year", gql_col("r", "y")),
    ("month", gql_col("r", "m")),
    ("day", gql_col("r", "d")),
]);
let query = gql_with!(load; only
    date = gql_date(parts),
    span = gql_duration(gql_map_literal([("days", lit(14i64)), ("hours", lit(16i64))])),
);
let query = gql_return!(query;
    ordinal = gql_field(gql_var("date"), "dayOfYear"),
    duration = gql_field(gql_var("span"), "formatted"),
    kind = gql_value_type(gql_var("date")),
);
```

For February 29, 2024 the result is `60`, `P14DT16H`, `object`.

| Input | Component rules |
| --- | --- |
| [Calendar](../../dataframe/row_functions/temporal/components.rs#L85) | `year` defaults to the UTC year captured when building the expression. `month` and `day` default to 1. `hour`, `minute`, `second` and `millisecond` default to 0. Components must be integral and form a valid UTC date and time. |
| [Duration](../../dataframe/row_functions/temporal/components.rs#L128) | `years`, `months`, `weeks`, `days`, `hours`, `minutes`, `seconds`, `milliseconds` and `nanoseconds` default to 0. All accept signs. Years through seconds accept up to nine decimal places. Milliseconds and nanoseconds must be integral. |

A missing or null field uses its default. A null parent yields a null
result. The [component reader](../../dataframe/row_functions/temporal/components.rs#L15)
rejects unknown names, duplicates and nonnumeric values. A property Map
has a common value type. Use a record for fields with distinct types.

**Calendar.** Construct an instant in UTC. `gql_local_datetime` and
`gql_local_time` display that instant in the supplied zone. They preserve
the instant across a local date change. A date view represents UTC
midnight. [Plan replay](../../dataframe/row_functions/temporal.rs#L285)
covers both the previous single-input encoding and the captured year.

**Duration.** The [same calculation](../../dataframe/row_functions/temporal/duration.rs#L56)
handles ISO text and component input. Convert fractional hours to minutes
and fractional minutes to seconds using integer billionths. For example,
`PT1.5H` yields `PT1H30M` and `PT90M` stays `PT90M`. Each has 5400 whole
seconds. See [fractional units](FLOWQUERY-TRACKER.md#fractional-hours-and-minutes).

Fractional seconds, milliseconds and nanoseconds add together. Whole seconds carry forward, with millisecond
and sub-millisecond fields preserving the remainder. For example,
`{seconds:2.5, milliseconds:500, nanoseconds:1}` yields `PT3.000000001S`.
Weeks count toward days. Months stay separate. The [comparison](FLOWQUERY-TRACKER.md#temporal-component-maps)
records differences from the [FlowQuery formatter](../../../../../ref/flowquery/src/parsing/functions/duration.ts).

**Value types.** [gql_value_type](../../dataframe/row_functions.rs#L1128)
uses the column type and each row's null flag. Temporal records and Maps
are objects. A raw List with the same `key` and `value` storage as a Map also
counts as an object. Use `gql_type("r")` to read a Link's stored type.
A missing OPTIONAL Link has a null type cell. The value helper reports
that cell as the string `"null"`.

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
so on. Use `gql_round_to` for a fixed Rust `i32` or
[gql_round_to_expr](../dsl/functions/graph.rs#L168) for a column or argument.
Both forms use the same [Polars operation](../../dataframe/row_functions/math.rs#L44).
[Null precision](gql_expression/tests.rs#L3099) yields null.

[Argument checks](../../../../tests/gql_opencypher.rs#L2938) reject text,
Booleans and lists. Use `gql_to_float` or `gql_to_integer` to parse text
before arithmetic. [Conditional evaluation](../../../../tests/gql_opencypher.rs#L2989)
checks only the rows and list elements that reach the operation.

| Expression | FlowQuery and BaseFrame | Reason |
| --- | --- | --- |
| `pow(null, '2')` | null | Either missing operand takes precedence over type checking. |
| `pow(null, toFloat('bad'))` | error | Both expressions run before the null check. |
| `round(null, toFloat('bad'))` | null | A missing value skips the precision expression. |
| `round(true, null)` | error | The value must be numeric before precision is considered. |

[Extreme precision](../../../../tests/gql_opencypher.rs#L3058) can overflow
the scaled value or the scale factor itself. For `round(2, p)`, precisions
`308`, `309`, `-323` and `-324` give positive infinity, NaN, zero and NaN.
[Logarithms and powers](../../../../tests/gql_opencypher.rs#L3078) preserve
nonfinite results. A logarithm of zero gives negative infinity. A negative
input gives NaN. Raising −∞ to 0.5 gives positive infinity. Raising either
1 or −1 to an infinite exponent gives NaN. Finite results can differ in
the last bits across math libraries.

The [surprisal test](gql_expression/tests.rs#L991-L1023) raises a Node
score to a supplied exponent and calls that result `probability`. For a
score of 4, the exponents −1 and −0.5 give probabilities of 0.25 and 0.5.
The expression `-log(probability) / log(2)` gives 2 bits and 1 bit.
The test checks the trace and replays each plan. The trace explains the
calculation. It does not establish that the scores form a probability model.

```sh
cargo test --locked -p gds --lib logarithms_and_powers_replay_with_current_numeric_inputs
```

## WITH expression bindings

```rust,ignore
let rows = gql_with!(walk; only item=gql_entity("a"), edge=gql_entity("s"));
let query = gql_return!(rows;
    name=gql_col("item","name"), weight=gql_col("edge","weight"),
    source=gql_field(gql_start_node("edge"),"name")
);
```

[Projected entities](FLOWQUERY-TRACKER.md#entity-aliases-and-nested-scopes)
keep graph identity, user properties and stored Link endpoints.
The trace cites the original bindings. An [OPTIONAL miss](../../../../tests/base_frame_api.rs#L4112)
produces a null entity. The alias is a projected value. Keep an explicit
graph binding in the WITH list when another MATCH needs an anchor.


FQ `parsing/operations/with.ts` and `projection.ts` pass named expressions to
later clauses. The local reference Runner keeps earlier bindings visible.
For example, with incoming `y = 2`, the clause `WITH y + 1 AS y, y AS old`
produces `y = 3` and `old = 2`. Every expression reads the incoming scope.

A row-only `gql_with!` builds `AstNode::With`. For dynamic aliases use
`AstNode::with_exprs` with `ExpressionItem` values. A single Polars
`with_columns` step binds each clause. Later WHERE, WITH and RETURN expressions
read those values with `gql_var`. Original graph and LOAD properties remain
available through `gql_col`. A new sibling alias becomes visible only after
the clause completes. Empty, duplicate and unknown aliases fail validation.

For [WITH scope](FLOWQUERY-TRACKER.md#with-scope) limited to the projection,
use `gql_with!(q; only [a], score = gql_col("b", "score"))`. This keeps
each input row and exposes only `a` and `score`. The brackets carry Nodes,
Links and LOAD records by name. Project named Paths with `gql_var`.
Use `gql_with!(q; distinct score = gql_col("b", "score"))` for one row
per score, including one group for repeated nulls. Both forms retain
the contributing rows as evidence. Omitted graph names remain reserved.

The Runner follows each alias through earlier expressions to the properties
that supplied it. A direct property retains its property lineage. Computed
results retain the union of their source references. Only the final RETURN
names appear in the result. To inspect an intermediate value alongside its
inputs, include it in RETURN. Intermediate cells have no separate snapshot.

This slice supports row expressions. It excludes entity renaming, collisions
with entity or record names.
A reducer in `gql_with!` starts an [aggregated WITH](#aggregated-with).
Use `with_aggregates` to supply the two lists explicitly.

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
BaseFrame guards strict casts in unused branches. Both arms are still checked
for valid names and types. Use a numeric fallback for arithmetic. Mixing
numbers and text can make the entire column text, including numeric rows.

Run `cargo run -p gds --example dataset_bf_path_gql_case` to inspect the
selected path before and after changing the target word.

## Simple CASE

The local FlowQuery parser rejects `CASE x WHEN ...`. The Rust DSL supports
the openCypher 9 form in Table 21. A candidate matches when
[three-valued equality](#equality-and-membership) returns true.

```rust,ignore
let color = cypher::case(gql_col("n", "eyes"))
    .when(lit("blue"), lit(1i64))
    .when(lit("brown"), lit(2i64))
    .otherwise(lit(3i64));
let age = gql_col("n", "age");
let earlier = gql_case(age.clone().is_null(), lit(-1i64))
    .otherwise(age - lit(10i64));
let query = gql_return!(query; color = color, earlier = earlier);
```

For brown eyes the trace is `[Some(false), Some(true)]`. For missing eyes
it is `[None, None]` and the result is 3. Using `.end()` omits ELSE, giving
null on a miss. To detect null itself, use a predicate as in `earlier`.
See [the paired queries](FLOWQUERY-TRACKER.md#conditional-evaluation).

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

- [Splitting text](#splitting-text) and [joining list elements](#joining-list-elements)
  accept an omitted separator, a literal or an expression supplied by a column.
- [List positions](#list-positions) distinguish a missing list, an empty
  list and a present list containing nulls.
- [IN and NOT IN](#in-and-not-in) return Booleans. For a missing list,
  `gql_in` returns null and `gql_in_strict` raises the FlowQuery error.
- Dataframe `coalesce(&[...])` selects the first non-null value from one or
  more expressions with a common Polars type. All inputs must resolve in scope.
  There is no guarantee of JavaScript short-circuit evaluation.

The [list expression test](gql_expression/tests.rs#L301-L392) splits
`a||b` on `|`, drops the first field and joins the remaining fields with
`/`. The result is `/b`. The trace points back to the original text cell.

```sh
cargo test --locked -p gds --lib loaded_list_expressions_preserve_fields_nulls_and_source_cells
```

Run this query in FlowQuery, substituting `'fly'` for `'birds'` on the
second run. Both queries bind the list as `words` with WITH.

```cypher
UNWIND ['birds can fly', 'birds sing', 'time can fly'] AS s
WITH s, split(s, ' ') AS words
WHERE 'birds' IN words
RETURN words AS tokens, size(words) AS n, head(words) AS first,
       last(words) AS ending, join(tail(words), ' ') AS rest
```

Both rows in the second run yield `can fly`. Their source cells distinguish
`birds can fly` from `time can fly`.

### List positions

[The four helpers](../dsl/functions/graph.rs#L504-L519) use Polars list
operations. `gql_head` and `gql_last` select the first and final positions.
`gql_tail` drops one position and `gql_size` counts all positions.
The [comparison table](FLOWQUERY-TRACKER.md#list-positions) shows why
`size([null])` is 1 even though `head([null])` is null.

A [missing literal, column or WITH alias](../../../../tests/gql_opencypher.rs#L3489)
can have Polars type `Null`. The [input check](../../dataframe/row_functions.rs#L385)
supplies `List<Null>` for those missing values and preserves existing list
types. The [position tests](../../../../tests/gql_opencypher.rs#L3510) check
the source cell and replay the saved plan. `gql_size` retains Polars'
UInt32 count. `cypher::list_size` returns Int64.

For [nested lists](../../../../tests/gql_opencypher.rs#L3563), the input
`[null, [], [null], [1, null, 3]]` gives the following results.

| Projection | Result |
| --- | --- |
| `gql_map(groups, gql_size)` | `[null, 0, 1, 3]` |
| `gql_map(groups, gql_tail)` | `[null, [], [], [null, 3]]` |
| `gql_head(gql_tail(groups))` | `[]` |

[Non-list values](../../../../tests/gql_opencypher.rs#L3605) fail when a row
reaches the operation. Unused CASE and coalesce branches skip the check.
The [Path resolver](gql_match/path.rs#L408) preserves the origin of a known
list of Nodes or Links. An ordinary list of records gains no graph identity.

### Splitting text

[gql_split](../dsl/functions/graph.rs#L333) returns a list of strings for
each row. Use `None` to omit the separator. An explicit `lit("")` has
the same meaning. A null separator is `lit(NULL)`.

| Input | FlowQuery and BaseFrame | BaseFrame `cypher::split` |
| --- | --- | --- |
| `split('oak')` | `["o","a","k"]` | Requires a second argument |
| `split('', '')` | `[]` | `[]` |
| `split('', '.')` | `[""]` | `[""]` |
| `split('.a..b.', '.')` | `["","a","","b",""]` | Same |
| `split(null, null)` | null | null |
| `split('oak', null)` | Error | null |

The [Kernel operation](../../dataframe/row_functions/strings.rs#L541)
uses Polars string splitting. It expands a [constant source](../../../../tests/gql_opencypher.rs#L3338)
when the separator varies by row. This avoids extra empty fields at both
ends when a row selects the empty separator. [Null checks](../../../../tests/gql_opencypher.rs#L3401)
respect the two dialects. [CASE and coalesce](../../../../tests/gql_opencypher.rs#L3444)
skip invalid delimiters on unused branches.

For `WHERE t.pos IN split('NOUN,VERB,NOUN', ',')`, the
[source filter](source_where.rs#L737) can use the two distinct values
before scanning. Both split arguments must be string literals. A separator
read from a property or a null value keeps the split in the row expression.

**Unicode boundary.** FlowQuery splits on UTF-16 code units when the
separator is empty. Polars keeps each Unicode scalar intact. For example,
[the round trip](../../../../tests/gql_opencypher.rs#L3290) keeps the seedling
as one element and separates the combining accent from its base letter.
An explicit seedling delimiter works in both engines.

### Joining list elements

[gql_join](../dsl/functions/graph.rs#L482) accepts the existing separator
expression or `None` to omit it. The [registered operation](../../dataframe/row_functions/strings.rs#L473)
formats the child column and uses Polars list join. The outer list keeps
its validity, including when one list repeats over many separators.

```rust,ignore
let query = gql_return!(rows;
    compact = gql_join(gql_var("items"), None),
    label = gql_join(gql_var("items"), gql_var("separator")),
);
```

| FlowQuery | Result |
| --- | --- |
| `join([true, false])` | `"truefalse"` |
| `join([1, null, 2], '\|')` | `"1\|\|2"` |
| `join([toFloat('1e-6'), toFloat('1e21')], '\|')` | `"0.000001\|1e+21"` |
| `join([[1, 2], [], [3]], '\|')` | `"1,2\|\|3"` |
| `join([], '\|')` | `""` |
| `join(null, null)` | null |
| `join([], null)` | error |

[Numbers](#number-formatting) use the same spelling as formatted strings.
[Nested lists](../../../../tests/gql_opencypher.rs#L3186) use commas inside
each element. Ordinary records display as `[object Object]` in FlowQuery.
To show record data, map a field or `gql_to_string` over the list first.
The Kernel keeps Polars' common element type for a list.

[Invalid separators](../../../../tests/gql_opencypher.rs#L3235) fail only
when a present list reaches the call. A literal null is `lit(NULL)` in
Rust. It differs from `None`, which supplies the default empty text.

## Boolean operands

Use [gql_and, gql_or and gql_not](../dsl/functions/graph.rs#L840) to
interpret FlowQuery values as conditions. Null, false, zero, NaN and
empty text are false. An empty list is true. Direct WHERE conditions
still require Boolean results. The [Cypher helpers](../dsl/functions/graph/cypher.rs#L361)
accept Boolean or null operands and include XOR.

```rust,ignore
let positive = gql_to_integer(gql_col("r", "text")).gt(lit(0i64));
let selected = query.where_expr(gql_and(gql_col("r", "go"), positive));
```

For a false flag the integer conversion is unnecessary. For a null flag
FlowQuery also skips it. With `cypher::and` a null flag still needs the
right operand, since a false right operand settles the conjunction.
[Lowering](gql_expression.rs#L531) guards fallible right inputs on logical
AND and OR. Polars bitwise operators keep their existing semantics.
The [truth tables](FLOWQUERY-TRACKER.md#boolean-logic) distinguish RETURN
values that WHERE would discard.

[JSON in a list](../../../../tests/gql_opencypher/operators.rs#L107)
illustrates the same issue. In an ANY test for a positive decoded number,
`['1','bad']` succeeds and `['bad','1']` fails. A probe tries the whole
typed Polars decode first. If it fails, the probe splits the batch until
it isolates invalid rows. The selected prefix still uses the strict decoder.

## Arithmetic and comparison boundaries

Use ordinary Polars `+`, `-`, `*` and unary minus for typed numbers.
Text plus text concatenates strings. Use [gql_concat_lists](../dsl/functions/graph.rs#L868)
to append the elements of two lists. The Polars result has one element type.

| Expression | FlowQuery | Native BaseFrame |
| --- | --- | --- |
| `7 / 2` | 3.5 | `gql_divide` gives 3.5 |
| `-7 % 2` | −1 | `gql_modulo` gives −1 |
| `1 / 0` | Infinity | Positive infinity |
| `0 / 0` or `7 % 0` | NaN | NaN |
| `1 + null` | 1 | null |
| `null < 1` | 1 | `cypher::lt` gives null |
| `[1,null] = [1,null]` | 1 | `gql_equals` gives true and `cypher::equals` gives null |

[Division and remainder](../dsl/functions/graph.rs#L858) use Float64.
Polars integer arithmetic retains its [fixed width](../../../../tests/gql_opencypher/operators.rs#L252).
Widen the inputs before adding if the result can exceed the column type.
The [ordered scalar tests](../dsl/functions/graph/cypher.rs#L380) compare
numbers across types, text with text, and Booleans with Booleans.
They return null for incomparable pairs. [Large integer cases](../../../../tests/gql_opencypher/operators.rs#L219)
distinguish both signs immediately beyond 2⁵³.

[FlowQuery equality](../dsl/functions/graph.rs#L874) matches nulls
recursively, including list positions and record fields. Use `.not()`
for inequality. Use `.is_null()` and `.is_not_null()` for the two null
tests. The [operator audit](FLOWQUERY-TRACKER.md#operator-audit) covers
one example per operator class. It does not imply JavaScript coercion
for unrelated types.

## Equality and membership

Use the `cypher` namespace for three-valued equality. Ordinary Polars
`.eq()` remains available for DataFrame comparisons.

```rust,ignore
let query = matching(node("n"), [])
    .where_expr(cypher::in_list(lit("score"), cypher::keys("n")));
let query = gql_return!(query;
    score = gql_col("n", "score"),
    one = cypher::equals(gql_col("n", "score"), lit(1.0f64)),
    chosen = cypher::in_values(gql_col("n", "score"), [lit("1"), lit(2i64)]),
);
```

For an integer score of 1, `one` is true and `chosen` is false. Each
alternative keeps its own type. A match wins, an empty list returns false,
and an unknown comparison leaves the result null in the absence of a match.
Only true passes WHERE. A stored List still has a single element type.

The [openCypher comparison cases](https://github.com/opencypher/openCypher/blob/master/tck/features/expressions/comparison/Comparison1.feature)
guide the [native examples](../../../../tests/gql_opencypher.rs#L751).
An integer and a float must have the same numeric value. For example,
`9007199254740993` differs from `9007199254740992.0`. NaN differs from itself.
List position matters. Checked Maps compare by key and records by field
name. A definite difference settles the comparison even if another pair
contains a null. These examples exercise the Rust DSL and Path replay.

Polars stores a property Map as a List of records with fields `key`
(String) and `value`. The [comparison](../../dataframe/row_functions/equality.rs#L157)
recognizes that shape, so a raw List with exactly those fields also receives
Map comparison. Use `gql_map_from_entries` to check incoming keys for
duplicates and nulls before comparing Maps.

### IN and NOT IN

```rust,ignore
let query = gql_return!(query;
    allowed = gql_in_strict(gql_col("r", "pos"), gql_var("tags")),
    excluded = gql_in(gql_col("r", "pos"), gql_var("tags")).not(),
);
```

For a present list, [both helpers](../dsl/functions/graph.rs#L523) follow
[FlowQuery](../../../../../ref/flowquery/src/parsing/expressions/operator.ts#L230)
for scalar membership. Null matches a null element, NaN matches NaN and
both signs of zero match. An empty list contains nothing. BaseFrame returns
Booleans where FlowQuery returns 1 or 0. See the [null table](FLOWQUERY-TRACKER.md#in-and-not-in)
for the three ways to handle a missing list or element.

The [lookup](../../dataframe/row_functions/equality.rs#L205) uses Polars
for matching types. Mixed numbers retain integer precision beyond 2⁵³.
Text and Booleans never become numbers. Lists still have one element type.
Nested values of the same type use Polars value comparison. FlowQuery uses
JavaScript object identity for those values.

[Evaluation order](gql_expression.rs#L490) matters for fallible conversions.
A [missing list](../../../../tests/gql_opencypher.rs#L4624) skips the lookup
value. An empty list evaluates it. A present non-list is an error in either helper. [Tests](../../../../tests/gql_opencypher.rs#L4487)
exercise WHERE, nested lists, CASE, coalesce, provenance and saved-plan replay.
A [static list](source_where.rs#L737) can still supply a positive IN hint
to a source provider. BaseFrame rechecks the full predicate locally.

## Entity equality

[Two MATCH clauses](FLOWQUERY-TRACKER.md#entity-equality) can visit
one Link in opposite directions. Use the binding names for fixed Links
or compare single elements selected from the two Paths.

```rust,ignore
let rows = matching(node("a"), [outgoing("r", node("b"))]).named_path("p")
    .then_match(node("b"), [incoming("s", node("a"))]).named_path("q");
let rows = gql_with!(rows;
    x = gql_head(gql_relationships("p")),
    y = gql_head(gql_relationships("q"))
);
let query = gql_return!(rows;
    fixed = gql_same_entity("r", "s"),
    selected = cypher::equals(gql_var("x"), gql_var("y")),
    different = cypher::same_entity("r", "y").not(),
    member = cypher::in_list(gql_var("x"), gql_relationships("q"))
);
```

The [identity key](gql_ir/entity.rs#L30) is shared with
[open traversal](gql_match/unbounded.rs#L14). Compare Nodes by graph
namespace and local ID. Compare Links by graph, effective type and
local ID. Endpoint order, labels and user properties do not enter the
key. Testing only `gql_id` loses the namespace and Link type.

| Input | Native Rust DSL |
| --- | --- |
| Two aliases bound to Nodes or to Links | `gql_same_entity` and `cypher::same_entity` are equivalent. |
| Two single Path elements or endpoint Nodes | [`cypher::equals`](gql_match/path.rs#L488) recognizes their origin. |
| [IN, nested list predicates and simple CASE](../../../../tests/base_frame_api.rs#L2150) | Each comparison uses the individual entity's identity. |
| [Missing operand](../../../../tests/base_frame_api.rs#L2186) | Equality and inequality both give null, including two missing Links. |
| [Ordinary records](../../../../tests/base_frame_api.rs#L2276) | Fields determine equality. An `id` field alone grants no graph identity. |

[openCypher 9](../../../../../ref/gql/openCypher9.pdf) p. 53 treats
Nodes, relationships and literal Maps as incomparable with one another.
The Kernel rejects mixed entity kinds and comparisons between an entity
and a constructed record. The [live WHERE test](source_tests.rs#L2562)
checks both kinds and missing bindings. Ordinary Polars `.eq()` retains
its own semantics.

## Path equality

Use `cypher::equals` on a named Path or on one of its ordered lists.
For the [return hop](FLOWQUERY-TRACKER.md#path-equality), the first
MATCH visits alpha then beta. The second visits beta then alpha.

```rust,ignore
let rows = matching(node("a"), [outgoing("r", node("b"))]).named_path("p")
    .then_match(node("b"), [incoming("s", node("a"))]).named_path("q");
let query = gql_return!(rows;
    path = cypher::equals(gql_var("p"), gql_var("q")),
    visits = cypher::equals(gql_nodes("p"), gql_nodes("q")),
    links = cypher::equals(gql_relationships("p"), gql_relationships("q"))
);
```

On the same Link, this gives `false, false, true`. The [ordered keys](gql_match/path.rs#L206)
preserve position and multiplicity. [Revisiting alpha](../../../../tests/base_frame_api.rs#L2372)
on different parallel Links shows why both lists matter. The sequence
alpha, beta, alpha reads the same backwards. The sequence 3, 4 does not.

[openCypher 9](../../../../../ref/gql/openCypher9.pdf) p. 53 compares a
Path as an alternating sequence of Nodes and relationships. BaseFrame
stores the two lists separately. Position i in the Link list connects
visits i and i + 1, so comparing both lists preserves that sequence.

- [Zero hops](../../../../tests/base_frame_api.rs#L2411) give a Path equal to its one-element Node list. Empty Link lists alone cannot identify the starting Node.
- [OPTIONAL misses](../../../../tests/base_frame_api.rs#L2445) give null for equality and inequality. A present zero-hop Path remains distinct from a missing Path in the result.
- [Graph and type](../../../../tests/base_frame_api.rs#L2213) distinguish entities that share a local ID. [Copying both fields](../../../../tests/base_frame_api.rs#L2474) creates an ordinary record without Path identity.

[Bounded and open searches](../../../../tests/base_frame_api.rs#L2486)
each return five walks from alpha. Of the 25 pairs, nine have the same
Node visits and five have the same whole Path. All five survive replay.

The Rust DSL supports comparison with typed Node or Link lists. General
heterogeneous list literals containing alternating Nodes and Links remain
outside this slice. The tests cover WITH aliases, WHERE, simple CASE,
traced Statements and saved-plan replay.

## Entity keys

```rust,ignore
let query = gql_with!(matching(node("n"), []); only props=cypher::properties("n"));
let query = gql_return!(query; names=cypher::keys(gql_var("props")));
```

For a bound Node or Link, `cypher::keys("n")` and `gql_keys("n")` read the
same public fields as the projected record above. A null field in a record
represents an absent property. A present entity with no properties gives
`[]`. A missing OPTIONAL entity gives null. Use `gql_field` to read one
record field. A checked Map can retain an explicit null-valued entry.
See the [side-by-side tests](../../../../tests/gql_opencypher.rs#L841).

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

For [list slices](#list-slices), `xs[:0]` returns the full list. See [range endpoints](#range-endpoints)
for numeric types, evaluation order and materialization limits.

### Predicate sums

[Predicate sum](../../../../../ref/flowquery/src/parsing/functions/predicate_sum.ts)
reduces a list within one row. Use `Reducer::Sum` to combine rows at a
grouping boundary. [gql_sum_where](../dsl/functions/graph.rs#L291)
filters first. An [empty filter result](../../../../tests/gql_opencypher.rs#L4311)
gives zero even if the projection would fail on every input element.
Null elements contribute zero to an identity sum. A constant projection
of 1 counts every position, including nulls.

[Polars list.sum](../dsl/functions/graph.rs#L283) handles numeric and
Boolean projections. BaseFrame rejects a text projection. FlowQuery
uses JavaScript addition and returns `'0ab'` for an identity sum over
`['a','b']`. Use an explicit conversion to sum numeric text.

[Branch selection](gql_expression.rs#L509) carries a separate Boolean
mask into the [list check](../../dataframe/row_functions.rs#L978).
A selected null list raises an error. The same list in an unused CASE
or coalesce branch need not supply a value. [Replay](../../dataframe/row_functions.rs#L680)
restores the check with its mask, while older plans keep the original
single-input check. Tests cover [untyped nulls](../../../../tests/gql_opencypher.rs#L4270)
and [sums inside a list projection](../../../../tests/gql_opencypher.rs#L4288).
See the [comparison query](FLOWQUERY-TRACKER.md#predicate-sums).

### Range endpoints

The [FlowQuery implementation](../../../../../ref/flowquery/src/parsing/functions/range.ts)
evaluates both bounds. A [failed conversion](../../../../tests/gql_opencypher.rs#L3677)
in either expression still raises an error. A [missing value](../../../../tests/gql_opencypher.rs#L3655)
then yields a null list, even if the other value is text or Boolean.
For two present values, both must be numbers.

[BaseFrame](../../dataframe/row_functions.rs#L858) keeps integral endpoints
exact within [Int64](../../../../tests/gql_opencypher.rs#L3739). A floating
endpoint selects Float64. For [fractional bounds](../../../../tests/gql_opencypher.rs#L3700)
the length is `max(0, floor(end - start + 1))`. The list is materialized
and must fit memory. Lengths above 4,294,967,295 raise an error.

[CASE and coalesce](../../../../tests/gql_opencypher.rs#L3763) check
endpoints only on rows that use the call. A saved plan restores both
the strict operation and the nonthrowing probe used to select branches.
See the [comparison table](FLOWQUERY-TRACKER.md#range-endpoints).

### List lookup

[FlowQuery lookup](../../../../../ref/flowquery/src/parsing/data_structures/lookup.ts)
reads a JavaScript property. [gql_at](../dsl/functions/graph.rs#L301)
selects list elements. The [Kernel](../../dataframe/row_functions.rs#L730)
accepts positions from 0 through 4,294,967,294. Polars `list.get` checks
the length of the actual list and returns a typed null for a miss.

| Index into `[10,20]` | BaseFrame result |
| --- | --- |
| `0`, `-0.0`, `'0'` | 10 |
| `1`, `1.0`, `'1'` | 20 |
| `'01'`, `'+1'`, `'1.0'`, `' 1'` | null |
| `true`, `null`, `1.5`, `-1`, `2` | null |

[Text indices](../../../../tests/gql_opencypher.rs#L3832) keep their spelling.
[Numeric indices](../../../../tests/gql_opencypher.rs#L3855) must be whole.
[BaseFrame](gql_expression.rs#L555) guards index evaluation for a
[missing list](../../../../tests/gql_opencypher.rs#L3889) and for unused
[CASE and coalesce branches](../../../../tests/gql_opencypher.rs#L3922).
An empty list still evaluates its index.

**Intentional boundary.** FlowQuery can read `xs['length']` and coerce
`xs[[1]]` to `xs['1']`. [BaseFrame](../../../../tests/gql_opencypher.rs#L3954)
returns null for both keys and for nonfinite numbers. Use
`gql_size(xs)` for length. For [Path selections](../../../../tests/base_frame_api.rs#L1510)
only the source list supplies graph identity.

### List slices

[FlowQuery](../../../../../ref/flowquery/src/parsing/data_structures/range_lookup.ts)
chooses defaults before converting bounds to numbers. [gql_slice](../dsl/functions/graph.rs#L308)
and [gql_slice_expr](../dsl/functions/graph.rs#L314) use one [Kernel operation](../../dataframe/row_functions/number.rs#L125)
to resolve each bound against the current list length. Polars then slices
by offset and length. The exclusive end never contributes an element.

| Bound | Effect |
| --- | --- |
| Omitted, null, numeric zero, NaN, false or empty text | Start at zero or end at the list length |
| `'0'`, a blank space or nonnumeric text | Position zero |
| `true` | Position one |
| `'0x3'` or `3.8` | Position three, clamped to the list length |
| `-2.8` | Two positions from the end, clamped at the beginning |
| `-0.9` | Position zero |
| Negative or positive infinity | Beginning or end respectively |

[Text bounds](../../../../tests/gql_opencypher.rs#L3983) use the existing
numeric parser. [Fractional bounds](../../../../tests/gql_opencypher.rs#L4036)
truncate before the sign check. An explicit [conversion](../../../../tests/gql_opencypher.rs#L4108)
such as `toInteger('bad')` still fails when its branch runs.

**Intentional differences.** [Missing lists](../../../../tests/gql_opencypher.rs#L4072)
remain null in BaseFrame. The FlowQuery runner throws on a null list.
FlowQuery also coerces a singleton array such as `[2]` to a number.
BaseFrame [rejects collection bounds](../../../../tests/gql_opencypher.rs#L4145)
on selected rows. For openCypher integer bounds, use `cypher::slice`.
See the [comparison query](FLOWQUERY-TRACKER.md#list-slices).

### Word positions and predicate sums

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
a `GDSExpr`. Use `gql_comprehension` for a required list. Compose
`gql_filter` and `gql_map` for a nullable list. Either helper also works alone.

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

### Filtered list comprehensions

```rust,ignore
let values = gql_comprehension(
    gql_col("r", "xs"),
    |x| x.neq(lit("bad")),
    gql_to_integer,
);
```

[FlowQuery](../../../../../ref/flowquery/src/parsing/data_structures/list_comprehension.ts#L78)
checks the list before binding an element. [BaseFrame](../dsl/functions/graph.rs#L436)
uses the same Polars filter and projection as the nullable helpers.
Its [input check](../../dataframe/row_functions.rs#L385) rejects a missing
list on [selected rows](../../../../tests/gql_opencypher.rs#L4798).
CASE and coalesce can skip that check. Both forms reject a present non-list.

A [null predicate](../../../../tests/gql_opencypher.rs#L4774) drops the
element. Use `|x| x.is_null()` to keep null positions explicitly.
Predicates must be Boolean or null. FlowQuery also accepts JavaScript
truthy values. A [constant projection](../../../../tests/gql_opencypher.rs#L4787)
runs only for surviving positions. Each list keeps its order and duplicates.

For limits `[0,2,3]` and values `[2,null,3,2]`, the [nested query](../../../../tests/gql_opencypher.rs#L4841)
`[n IN limits | [x IN xs WHERE x > n | x - n]]` yields
`[[2,3,2],[1],[]]`. Both source cells appear in the trace.
The [Path resolver](gql_match/path.rs#L408) also preserves known Link
identity through a required list check, projection, WITH and UNWIND.
See the [comparison table](FLOWQUERY-TRACKER.md#filtered-list-comprehensions).

### List quantifiers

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
can still match a null element. [BaseFrame](../dsl/functions/graph.rs#L446)
accepts an untyped null list. Present values must be lists, and predicates
must be Boolean. FlowQuery also treats a non-list as empty for these
four quantifiers. A filtered comprehension has its own input rules above.

[Guarded conversions](gql_expression.rs#L453) use two passes. A tolerant
Polars evaluation finds the [deciding position](../../dataframe/row_functions.rs#L440)
in each list. Strict evaluation runs through that position, or through the
whole list when the answer remains open. [Later conversion errors](../../../../tests/gql_opencypher.rs#L4404)
are skipped. [Earlier ones](../../../../tests/gql_opencypher.rs#L4442) still
fail. This applies independently to [nested lists and row bindings](../../../../tests/gql_opencypher.rs#L4457)
and [Node visits on a Path](../../../../tests/base_frame_api.rs#L3774).
[Saved plans](../../dataframe/row_functions.rs#L681) retain both passes.

The probe can inspect every element. This preserves the tested conversion
outcomes without promising early termination of all Polars work.
[JSON decoding](../../dataframe/row_functions/logic.rs#L80) now uses a
tolerant probe as well. Other fallible operations need individual checks. See [example queries](FLOWQUERY-TRACKER.md#list-quantifiers).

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

Run `cargo test --locked -p gds --lib nested_quantifier_order` to compare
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

In [a mixed projection](FLOWQUERY-TRACKER.md#grouping-in-with-and-return),
`gql_return!` and `gql_with!` group by every column without a reducer.
The explicit `aggregate` form accepts keys and reducers separately. Each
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

The same grouping can be written in projection order.

```rust,ignore
let query = gql_return!(query;
    first = gql_head(gql_var("words")),
    sentences = gql_count_rows(),
    tokens = Reducer::Sum.on(gql_size(gql_var("words"))),
    lengths = Reducer::Collect.on(gql_size(gql_var("words"))),
);
```

Use `ProjectionItem::new(value, alias)` with `returning_projection` or
`with_projection` for dynamic aliases. An ordinary Polars `.sum()` inside
a row expression is still rejected. Select `Reducer::Sum.on(value)` for
the group or `gql_sum` for a list within a row.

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
| StDev, StDevP | Sample and population standard deviation over non-null values |
| PercentileCont, PercentileDisc | Interpolated and discrete [percentiles](FLOWQUERY-TRACKER.md#statistical-aggregates) |

Polars extrema differ from FQ's order-dependent JavaScript comparisons with
null. For example, for `[1, 2, 2, null]` the FQ minimum is null and the Rust
minimum is 1.

### Combining reducers

Use [grouped expressions](FLOWQUERY-TRACKER.md#combining-reducers) in either
`gql_with!` or `gql_return!`. Arithmetic on `Projection` supports `+`, `-`,
`*`, `/` and `%`. Division uses Polars `true_div` for fractional results.
Plain expressions in the same projection still determine the groups.

```rust,ignore
let weight = gql_col("r", "weight");
let total = Reducer::Sum.on(weight.clone());
let count = gql_count(weight);
let query = gql_return!(rows;
    name = gql_col("a", "name"),
    mean = total.clone() / count.clone(),
    above = (total / count).map(|mean| mean.gt(lit(1.0f64))),
);
```

Use `left.zip(right, |a, b| ...)` for a scalar operation on both results,
such as [a guarded division](../../../../tests/gql_opencypher.rs#L682).
The closures build Polars expressions when authoring the plan. The saved
Path replays without the closures. References to graph properties belong
inside the reducers. To reduce a grouped value, start another WITH or
RETURN. Both FQ and BaseFrame reject a reducer inside another reducer.

[Inspect the result](../../../../tests/base_frame_api.rs#L1085) with
`trace_row` for the source bindings and `provenance()[i].inputs` for
each reducer's input series, including nulls. A combined cell can have
several such series. For example, `mean#1:Sum` and `mean#2:Count` record
the two inputs for `mean`. These evidence names may gain underscores
to avoid collisions. Later clauses read `gql_var("mean")` itself.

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

### DISTINCT on graph values

For the [two return trips](FLOWQUERY-TRACKER.md#distinct-on-graph-values),
both [FlowQuery count](../../../../../ref/flowquery/src/parsing/functions/count.ts)
and [collect](../../../../../ref/flowquery/src/parsing/functions/collect.ts)
use `JSON.stringify` on the whole record. The local run counted four
distinct records but only two distinct IDs. In BaseFrame the
[identity expression](gql_match/path.rs#L260) used by equality also supplies
[reducer inputs](gql_match.rs#L1335) and [grouping keys](gql_match.rs#L1416).
This follows the equivalence rule in [openCypher 9](../../../../../ref/gql/openCypher9.pdf)
pp. 31–32. The [graph and effective Link type](../../../../tests/base_frame_api.rs#L2213)
still distinguish Links with the same local ID.

```rust,ignore
let rows = walk().unwind(gql_relationships("p"), "e");
let grouped = gql_with!(rows;
    visits=gql_count(gql_var("e")),
    links=Reducer::CountDistinct.on(gql_var("e")),
    edges=Reducer::CollectDistinct.on(gql_var("e"))
);
let rows = grouped.unwind(gql_var("edges"), "edge");
let query = gql_return!(rows;
    visits=gql_var("visits"), links=gql_var("links"),
    id=gql_id("edge"), weight=gql_col("edge","weight")
);
```

The two rows are `(4, 2, "3", 2)` and `(4, 2, "4", 4)`.
[Polars selects the first occurrence](gql_match/path.rs#L274) per group.
The selected record keeps its traversal endpoints. After
[UNWIND](../../../../tests/base_frame_api.rs#L2568), `gql_start_node("edge")`
still reads the stored source. Both COLLECT forms preserve the entity
kind for lists of Nodes or Links.

| Input | Result |
| --- | --- |
| [Opposite directions on two parallel Links](../../../../tests/base_frame_api.rs#L2628) | Four Paths, two ordered Node lists and two ordered Link lists. |
| [Missing OPTIONAL Links](../../../../tests/base_frame_api.rs#L2657) | The reducers skip nulls. Projection DISTINCT keeps one null group. A present empty Link list counts once. |
| [Empty local group](../../../../tests/base_frame_api.rs#L2766) | The count is zero and the collection is empty. |
| [User records with an id field](../../../../tests/base_frame_api.rs#L2789) | Different fields still distinguish records. |

The trace keeps each reducer's original inputs in order. For
[projection DISTINCT](../../../../tests/base_frame_api.rs#L2709), inspect
`runner.provenance()[i].inputs` for the contributing key values.

### Collected Paths

[FlowQuery collects](../../../../../ref/flowquery/src/parsing/functions/collect.ts)
the original values. Its [UNWIND](../../../../../ref/flowquery/src/parsing/operations/unwind.ts)
passes one element at a time to the next clause. The native Statement
keeps the same order with Polars lists. Start with the
[return walk](../../../../tests/base_frame_api.rs#L1227) from alpha to beta and back.

```rust,ignore
let rows = walk().unwind(gql_relationships("p"), "step");
let groups = gql_with!(rows; paths=Reducer::CollectDistinct.on(gql_var("p")));
let rows = groups.unwind(gql_var("paths"), "route");
let rows = gql_with!(rows;
    origin=gql_head(gql_nodes("route")),
    first=gql_head(gql_relationships("route")),
    last=gql_last(gql_relationships("route"))
);
let query = gql_return!(rows; hops=gql_length("route"), src=gql_id("origin"),
    first=gql_id("first"), last=gql_id("last"));
```

[Both reducers](../../../../tests/base_frame_api.rs#L2820) preserve complete
Paths. Only DISTINCT removes repeated routes. See the
[side-by-side results](FLOWQUERY-TRACKER.md#collected-paths).
Each [collection](gql_match.rs#L1388) adds a list around the projected
graph value. [UNWIND or selection](gql_match/path.rs#L295) removes one layer.

| Check | Result |
| --- | --- |
| [Select after reversal](../../../../tests/base_frame_api.rs#L2923) | The first Link changes to 4. The selected Path still belongs to the original list. |
| [Collect two identical lists of Paths](../../../../tests/base_frame_api.rs#L2939) | DISTINCT keeps one list. Two UNWIND clauses recover both routes in order. |
| [Group OPTIONAL matches](../../../../tests/base_frame_api.rs#L2971) | Empty groups give no selected Link. Each zero-hop Path keeps its one Node. |
| [Collect copies of the public fields](../../../../tests/base_frame_api.rs#L3021) | The copies stay ordinary records. Graph operations require a known origin. |
| [Nested Link lists](../../../../tests/base_frame_api.rs#L3037) | The same ordered Links reached from opposite ends form one group. |

#### Paths from a local pattern

```cypher
MATCH (a:Item)
WITH COLLECT { MATCH p=(a)-[r:USES]->(b) RETURN p } AS routes
UNWIND routes AS route
RETURN id(head(relationships(route))) AS id
```

The [native test](../../../../tests/base_frame_api.rs#L3053) uses both
`with_collect` and `with_comprehension`. On alpha, beta and gamma the
route counts are 2, 0 and 0. Selecting the first route gives beta and
weight 2 for alpha, with nulls for the other two Items. The
[projected list](gql_match.rs#L897) carries the Path type out of the
branch. Its local name `p` stays private.

In the local FlowQuery memorygraph with alpha and beta,
`RETURN COLLECT { MATCH p=(a)-[r:USES]->(b) RETURN p } AS routes`
gave two Paths for alpha and an empty list for beta. The WITH form
above gave no rows after UNWIND. The bracket form
`[p=(a)-[r:USES]->(b) | p]` returned `[0, null, null]` for both Items.
BaseFrame preserves the projected Paths across both forms.

### Project from a list of Paths

The [FlowQuery list comprehension](../../../../../ref/flowquery/src/parsing/data_structures/list_comprehension.ts#L78)
introduces one variable for each element. In the [return trip](FLOWQUERY-TRACKER.md#project-from-a-list-of-paths),
each element is a Path and the projection returns its first Link.
The Rust fixture stores IDs as strings. FlowQuery's memorygraph assigned
the corresponding numeric IDs.

```rust,ignore
let rows = walk().unwind(gql_relationships("p"), "step");
let groups = gql_with!(rows; paths=Reducer::CollectDistinct.on(gql_var("p")));
let edges = gql_map(gql_var("paths"), |route| {
    gql_head(gql_relationships_expr(route))
});
let rows = gql_with!(groups; only edges=edges);
let rows = rows.unwind(gql_var("edges"), "e");
let query = gql_return!(rows; id=gql_id("e"), weight=gql_col("e","weight"));
```

Use [gql_nodes_expr](../dsl/functions/graph.rs#L775),
[gql_relationships_expr](../dsl/functions/graph.rs#L786) and
[gql_length_expr](../dsl/functions/graph.rs#L796) for a Path expression.
The named forms still accept aliases such as `gql_nodes("p")`.

| Projection | BaseFrame result |
| --- | --- |
| [First Link of each Path](../../../../tests/base_frame_api.rs#L3114) | UNWIND yields IDs 3 and 4, weights 2 and 4, both of type USES. |
| [Filter two-hop Paths and map their lists](../../../../tests/base_frame_api.rs#L3137) | Both start at alpha. The two Link lists flatten to 3, 4, 4, 3. |
| [Compare the first Link with a return hop](../../../../tests/base_frame_api.rs#L3168) | One Path matches by Link identity despite the opposite traversal. |
| [Filter each Path's Links against its own first Link](../../../../tests/base_frame_api.rs#L3188) | The inner Link and outer Path stay in scope together. IDs 3 and 4 survive. |
| [CASE with an omitted ELSE](../../../../tests/base_frame_api.rs#L3215) | Keeping first Links heavier than 2 yields IDs null and 4. Both positions survive. |
| [Copy the two Path fields into a record](../../../../tests/base_frame_api.rs#L3241) | Field reads work. The copied record supplies no graph identity. |

The [projection body](gql_match/path.rs#L375) determines the result kind.
For comparisons the [schema probe](gql_match/path.rs#L335) uses a representative
element to resolve field types. The comparison itself reads each current
element. Tests include a traced Statement and serialized plan replay.

### Entity fields in comprehensions

Use the [expression helpers](../dsl/functions/graph.rs#L700-L738) when the
Node or Link comes from a list element, lookup or choice. Existing helpers
such as `gql_id("e")` read a named binding. Both use the
[same property rules](gql_match/path.rs#L134).

```rust,ignore
let groups = gql_with!(walk(); paths=Reducer::CollectDistinct.on(gql_var("p")));
let first = gql_map(gql_var("paths"), |p| gql_head(gql_relationships_expr(p)));
let query = gql_return!(groups;
    ids=gql_map(first.clone(), gql_id_expr),
    kinds=gql_map(first.clone(), gql_type_expr),
    weights=gql_map(first, |e| gql_property_expr(e, "weight"))
);
```

The [comparison](FLOWQUERY-TRACKER.md#entity-fields-in-comprehensions)
returns three lists in one row. To filter before reading IDs, bind the
Links inside each Path. The result is `[["4"], ["4"]]`.

```rust,ignore
let heavy = gql_map(gql_var("paths"), |p| {
    let links = gql_filter(gql_relationships_expr(p), |e| {
        gql_property_expr(e, "weight").gt(lit(2i64))
    });
    gql_map(links, gql_id_expr)
});
```

| Operand | Available reads |
| --- | --- |
| Node or Link | `gql_id_expr` and `gql_element_id_expr` return the local string ID. |
| [Node](../../../../tests/base_frame_api.rs#L3308) | `gql_labels_expr` returns labels in source order. |
| [Link](../../../../tests/base_frame_api.rs#L3273) | `gql_type_expr` returns the effective Link type. |
| User properties | `gql_property_expr` requires a named field. [gql_property_or_null_expr](#path-weights) accepts an absent column. `gql_properties_expr` returns the record and `gql_keys_expr` lists present fields. |

[Missing Links](../../../../tests/base_frame_api.rs#L3400) retain their null
positions through conversion. A [present Node](../../../../tests/base_frame_api.rs#L3427)
with no populated properties has `[]` for keys. A missing Node gives null.
[Even on an empty list](../../../../tests/base_frame_api.rs#L3369), a copied
record cannot supply a graph ID and a Link cannot supply Node labels.

The [authored call](gql_ir/entity.rs#L123) keeps the operand so list
variables and source references remain visible. [BaseFrame](gql_match/path.rs#L488)
resolves the operand in its own scope and lowers the read before saving
the Polars plan. Tests compare native execution, traced Statements and replay.

### Path weights

Use [predicate sums](#ranges-lookup-and-predicate-sums) inside a projection
to keep one total per Path. The outer binder selects the Path and the
inner binder selects its Links. The filter runs before the projection.

```rust,ignore
let weight = |e| gql_property_or_null_expr(e, "weight");
let query = gql_return!(groups;
    total=gql_map(gql_var("paths"), |p| gql_sum(gql_relationships_expr(p), weight)),
    heavy=gql_map(gql_var("paths"), |p| {
        gql_sum_where(gql_relationships_expr(p), |e| weight(e).gt(lit(2i64)), weight)
    })
);
```

The [two return trips](FLOWQUERY-TRACKER.md#path-weights) give `[6, 6]`
and `[4, 4]`. Both results retain the [four input visits](../../../../tests/base_frame_api.rs#L3606)
that supplied the two distinct Paths. The tests compare direct execution,
a traced Statement and a reloaded Polars plan.

Use `gql_property_expr` when a missing column should flag a schema error.
The [nullable read](../dsl/functions/graph.rs#L731) checks the public
property record. A missing field yields one null per element, including
when the entire column is absent. [Graph origin checks](../../../../tests/base_frame_api.rs#L3724)
still reject a copied record and keep traversal metadata private.
Polars sums the numeric values and gives zero for an empty list.

FlowQuery [relationships](../../../../../ref/flowquery/src/parsing/functions/relationships.ts)
returns an empty list for a missing Path. BaseFrame preserves null and
[sum](../../../../../ref/flowquery/src/parsing/functions/predicate_sum.ts)
requires a list. [A conditional sum](../../../../tests/base_frame_api.rs#L3673)
keeps an OPTIONAL miss null. To give that miss a zero cost, bind a zero-hop
Path on the starting Node and [use its empty Link list](../../../../tests/base_frame_api.rs#L3698).

```rust,ignore
let rows = matching(node("a"), []).named_path("zero").optional_path(
    "p", node("a"), [outgoing("r", node("b")).fixed()],
);
let links = coalesce(&[gql_relationships("p"), gql_relationships("zero")]);
let query = gql_return!(rows; total=gql_sum(links, weight));
```

### Path predicates

The [two return trips](FLOWQUERY-TRACKER.md#path-predicates) visit Links
with weights 2 and 4 in opposite orders. To test each Path, bind the
Paths in the outer list and their Links in the inner list.

```rust,ignore
let heavy = |e| gql_property_or_null_expr(e, "weight").gt(lit(2i64));
let per_path = gql_map(gql_var("paths"), |p| {
    gql_single(gql_relationships_expr(p), heavy)
});
```

The [FlowQuery helpers](../dsl/functions/graph.rs#L446) count only true
predicates as matches. The [cypher helpers](../dsl/functions/graph/cypher.rs#L195)
preserve an unknown result until a known value decides the answer.
The latter use the [DataFrame List namespace](../../dataframe/expressions/list.rs#L27-L43).
Only true passes WHERE.

| Link weights or Path | Helper family | any | all | none | single |
| --- | --- | --- | --- | --- | --- |
| 2 and 4 | Both | true | false | false | true |
| 4 and 4 | Both | true | true | false | false |
| [Missing and 4](../../../../tests/base_frame_api.rs#L3861) | FlowQuery | true | false | false | true |
| Missing and 4 | cypher | true | null | false | null |
| Missing and 2 | FlowQuery | false | false | true | false |
| Missing and 2 | cypher | null | false | null | null |
| Weight column absent | FlowQuery | false | false | true | false |
| Weight column absent | cypher | null | null | null | null |
| [Zero hops](../../../../tests/base_frame_api.rs#L3879) | Both | false | true | true | false |
| OPTIONAL miss | FlowQuery | false | true | true | false |
| OPTIONAL miss | cypher | null | null | null | null |

[Scope changes the question](../../../../tests/base_frame_api.rs#L3922).
Every Path has exactly one heavy Link. Two Paths have a heavy Link,
so exactly one qualifying Path would be false.

```cypher
RETURN all(p IN paths WHERE single(e IN relationships(p) WHERE e.weight > 2)) AS covered,
       single(p IN paths WHERE any(e IN relationships(p) WHERE e.weight > 2)) AS uniquePath
```

To distinguish the two trips, compare each Link with the first Link
of its own Path. The [inner predicate](../../../../tests/base_frame_api.rs#L3936)
captures `p` from the outer projection. Both engines give `[true, false]`.
Filtering by that predicate leaves only the route starting on Link 3.

```cypher
RETURN [p IN paths | single(e IN relationships(p)
        WHERE e.weight > head(relationships(p)).weight)] AS beatsFirst
```

### Path costs across rows

In [the six-reducer query](FLOWQUERY-TRACKER.md#path-costs-across-rows),
`gql_sum_where` computes one cost per Path. `Reducer::Sum` combines those
costs. The [test](../../../../tests/base_frame_api.rs#L3961) compares the
direct expression below with a WITH that names the cost before RETURN.
It checks both contributing values, traced execution and saved-plan replay.

```rust,ignore
let links = gql_relationships("p");
let weight = |e| gql_property_expr(e, "weight");
let first = weight(gql_head(links.clone()));
let cost = gql_sum_where(links, |e| weight(e).gt(first), weight);
let query = gql_return!(walk(); total=Reducer::Sum.on(cost));
```

| Include Links | Costs | Total | Mean |
| --- | --- | ---: | ---: |
| All | `[6, 6]` | 12 | 6 |
| Weight above 2 | `[4, 4]` | 8 | 4 |
| Weight above the first Link's weight | `[4, 0]` | 4 | 2 |

## ORDER BY, SKIP and LIMIT

Choose the [ORDER BY rule](FLOWQUERY-TRACKER.md#order-by) on the native Statement.
Use `order_by` for FlowQuery (nulls first for ASC and last for DESC) or
`order_by_cypher` for openCypher 9 (nulls last for ASC and first for DESC).
Both use one stable Polars sort, comparing keys from left to right.
Equal tuples retain incoming row order.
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

- Both methods require at least one key. Use `gql_var` for WITH names and
  RETURN aliases. Keys can combine named values, arguments and row expressions.
- An ORDER BY immediately after `gql_with!(rows; only ...)` can use omitted
  input names as well as projected aliases. The new alias wins if a name
  occurs in both scopes. After that sort, only projected names remain.
  An ordinary RETURN also accepts input properties as sort keys.
- After aggregation or DISTINCT, only the projected aliases are in scope.
  Name a reducer before sorting by it.
- Modifiers execute in method order. A limit before grouping restricts the
  input rows. A limit after grouping restricts the groups. Both work on WITH
  and RETURN. The counts are nonnegative Rust `u32` values. Limit zero
  produces an empty table with the projected schema.
- The local FQ Runner implements LIMIT but rejects SKIP in a text query.
  `skip` is an Oculus DSL extension using a Polars slice. The external text
  parser is unchanged.

Run `cargo test --locked -p gds --test base_frame_api ordered_with` for
Link evidence and paging per caller. Run
`cargo test --locked -p gds --test gql_opencypher order_by` for mixed
directions, null placement, alias scope and replay.

## Ordered Directory results

Step 14 uses the [Step 13 walk](#inline-where-comparisons) with a different
projection. Open [Distinct Plugins](http://localhost:3000/catalog?view=gql&query=distinct)
and choose **Collect**.

```gql
RETURN DISTINCT q.name AS plugin
ORDER BY plugin ASC
LIMIT 3
```

The [BF script](../../../../../model/examples/studio/app/data/directory/baseframe.ts)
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
WHERE. [Method counts](http://localhost:3000/catalog?view=gql&query=counts)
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

### Path elements

A named Path supplies two ordered lists. [UNWIND](gql_match.rs#L1047)
tracks each element as a Node or Link for expression reads. The following
query keeps the original position of each visit.

```rust,ignore
let rows = walk.unwind_indexed(gql_nodes("p"), "n", "i");
let query = gql_return!(rows;
    position = gql_var("i"),
    id = gql_id("n"),
    name = gql_col("n", "name"),
    labels = gql_labels("n")
);
```

| Read | Node from `gql_nodes("p")` | Link from `gql_relationships("p")` |
| --- | --- | --- |
| `gql_id`, `gql_element_id` | Local Node ID | Local Link ID |
| `gql_labels`, `gql_type` | Only labels | Only the stored Link type |
| `gql_properties`, `gql_keys` | User fields and present keys | User fields and present keys, excluding traversal endpoints |
| `gql_var` | Full visit record | Full Link record, including `startNode` and `endNode` |

[Direct projections](gql_match/path.rs#L371) preserve the origin of the Path,
the list or the element. Named variable-length Link lists work too.
Rebinding to a scalar or constructing a new record clears that origin.
Use `gql_field` for ordinary records. An unwound element remains a value
in the query scope. Using it as an anchor for a later MATCH is a separate
operation.

[Column lineage](compute/metadata.rs#L280) retains the producing Path's
witnesses. In each traced row, `occurrences` records the alias, zero-based
index and original element before downstream rebinding. Check both for
[repeated visits and parallel Links](FLOWQUERY-TRACKER.md#unwind-a-path).
The tests compare local execution, a traced Statement and replay from
the serialized plan.

### Selecting one Path element

Use WITH to name a selected Node or Link. The [two-walk example](FLOWQUERY-TRACKER.md#select-a-path-element)
reads the middle Node and the first and last Links in a single row.

```rust,ignore
let rows = gql_with!(walk; only
    n = gql_at(gql_nodes("p"), lit(1i64)),
    e = gql_head(gql_relationships("p")),
    z = gql_last(gql_relationships("p"))
);
let query = gql_return!(rows;
    via = gql_col("n", "name"),
    first = gql_id("e"),
    lastid = gql_id("z"),
    weight = gql_col("z", "weight")
);
```

[Polars list lookup](gql_match/path.rs#L371) takes the entity kind from
the list. A per-row index works too. For example,
`gql_at(gql_nodes("p"), gql_length("p"))` selects the end Node even
on a zero-hop Path, where the start and end coincide. A named range
Link list supports the same operations as `gql_relationships("p")`.

| Selection | Outcome |
| --- | --- |
| `gql_head`, `gql_last` | First or last element, or null on an empty or missing list |
| `gql_at` | [Zero-based lookup](#list-lookup) accepts whole numbers and canonical decimal text. Negative, fractional, null and out-of-range indices yield null. |
| `cypher::at` | Negative integer indices count from the end. An out-of-range index yields null. |
| Tail, slice, filter or reversal before selection | Original Node or Link records in the resulting list order |
| Map to a newly constructed record | Read its fields with `gql_field`. A field named `id` supplies no graph identity. |

**Intentional.** For a missing Link, `gql_type` gives a null cell.
The FlowQuery runner returned the text `undefined` for a negative
index and the text `null` for the head of an empty list.

[Selection and replay](../../../../tests/base_frame_api.rs#L1456) preserve
the contributing Path bindings. Scalar selection creates no UNWIND
occurrence. Use `unwind_indexed` to retain the position of every visit.

### Choosing a Node or Link

In the [two walks](FLOWQUERY-TRACKER.md#choose-a-node-or-link), the
heavier Link can occur first or last. Try the first Link, then take the
last if the test fails.

```rust,ignore
let rows = gql_with!(walk; only
    x = gql_head(gql_relationships("p")),
    y = gql_last(gql_relationships("p"))
);
let heavy = gql_col("x", "weight").gt(lit(2i64));
let maybe = gql_case(heavy, gql_var("x")).end();
let rows = gql_with!(rows; only e = coalesce(&[maybe, gql_var("y")]));
let query = gql_return!(rows;
    id = gql_id("e"), kind = gql_type("e"), weight = gql_col("e", "weight")
);
```

[WITH](gql_match/path.rs#L352) keeps the entity kind when all result
arms select Nodes or all select Links. Literal null and an omitted ELSE
are allowed. A [mixed choice or a constructed record](../../../../tests/base_frame_api.rs#L1827)
cannot acquire graph identity, even when the predicate is constant.
If every candidate is missing, `gql_type` returns a null cell. The
local FlowQuery runner gave the text `null` for that case.

Read `runner.trace_row(i)?["weight"].case_path` in evaluation order.
The first entry records the WHEN result. The next entry says whether
that result supplied a Link. Only a miss requires testing the fallback.

| Link order | [Captured decisions](../../../../tests/base_frame_api.rs#L1766) |
| --- | --- |
| 3, 4 | `[Some(false), Some(false), Some(true)]` |
| 4, 3 | `[Some(true), Some(true)]` |

If the [WHEN condition is null](../../../../tests/base_frame_api.rs#L1847),
the first entry is `None`. The next entry is `Some(false)` because
the omitted ELSE supplied no Link.

The [row trace](compute/FLOWQUERY-COMPUTE-PARITY.md#conditional-result-paths)
retains all contributing Path bindings. For a scalar fallback between
Link weights, [cell write tracing](../../../../tests/base_frame_api.rs#L1803)
follows the tested predicate and only the candidates reached.

### Reading Link endpoints

[openCypher 9](../../../../../ref/gql/openCypher9.pdf) tables 106 and 115
return Nodes from a relationship. A null relationship gives null.
The [return hop](FLOWQUERY-TRACKER.md#link-endpoints) makes the direction
visible. Bind the result in WITH or [read it directly](#endpoints-in-comprehensions).

```rust,ignore
let rows = gql_with!(walk; only e = gql_last(gql_relationships("p")));
let rows = gql_with!(rows; only
    src = cypher::start_node("e"),
    dst = cypher::end_node("e")
);
let query = gql_return!(rows;
    source = gql_col("src", "name"),
    target = gql_col("dst", "name"),
    labels = gql_labels("dst")
);
```

The same helpers are available as `gql_start_node` and `gql_end_node`.
They take one Link alias. For a fixed pattern such as `(b)<-[r]-(a)`,
use `gql_start_node("r")` directly. For a [variable-length binding](../../../../tests/base_frame_api.rs#L2037),
select or UNWIND one Link first. [Scope checks](../../../../tests/base_frame_api.rs#L2008)
reject Nodes, whole Link lists and ordinary records.

For traversal order, read `gql_field(gql_var("e"), "startNode")` or
`gql_field(gql_var("e"), "endNode")`. Those fields describe this visit.
The functions return the stored endpoints even for an undirected MATCH.
[Live WHERE](source_tests.rs#L2309) can read a property of the result
with `gql_field(cypher::end_node("r"), "age")`.

The [trace](../../../../tests/base_frame_api.rs#L1875) of a fixed Link
cites the stored endpoint ID on that Link. A choice between Path Links
keeps its Path witnesses and the decision that selected the Link.
The saved plan reproduces the endpoint values.

### Endpoints in comprehensions

Use [gql_start_node_expr and gql_end_node_expr](../dsl/functions/graph.rs#L760-L767)
for a Link expression. The result is a Node, so it can supply an ID,
labels or a property inside the same projection.

```rust,ignore
let rows = gql_with!(walk(); paths=Reducer::CollectDistinct.on(gql_var("p")));
let last = |p| gql_last(gql_relationships_expr(p));
let query = gql_return!(rows;
    sources=gql_map(gql_var("paths"), |p| gql_id_expr(gql_start_node_expr(last(p)))),
    targets=gql_map(gql_var("paths"), |p| gql_property_expr(gql_end_node_expr(last(p)), "name")),
    visits=gql_map(gql_var("paths"), |p| gql_id_expr(gql_field(last(p), "startNode")))
);
```

For the [two return hops](../../../../tests/base_frame_api.rs#L3471),
`sources` gives `["a", "a"]`, `targets` gives `["beta", "beta"]` and
`visits` gives `["b", "b"]`. The [direction check](gql_match/path.rs#L173)
uses the source ID and graph namespace, including when
[two graphs share a local ID](../../../../tests/base_frame_api.rs#L1928).

[Missing Links](../../../../tests/base_frame_api.rs#L3519) give null endpoints.
An ordinary record with fields named `startNode` and `endNode` cannot
supply a graph Node. The Kernel checks that the input is a single Link.
The [local FlowQuery runner](FLOWQUERY-TRACKER.md#endpoints-in-comprehensions)
rejected both function names. We checked the results against openCypher 9
tables 106 and 115.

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
claiming equivalence for those edge cases. [Combined reducers](FLOWQUERY-TRACKER.md#combining-reducers)
support scalar calculations on group outputs. Raw Polars aggregates inside
row expressions, windows, selectors, row-changing operations, general subqueries and
custom functions are pending. See the tracker for [scalar patterns](FLOWQUERY-TRACKER.md#scalar-pattern-predicates)
and [grouping rules](FLOWQUERY-TRACKER.md#grouping-in-with-and-return).
[Scalar LET reads](FLOWQUERY-BINDINGS-PARITY.md#scalar-let-reads) use `gql_binding`.
The external text parser is unchanged; this extends the internal Rust DSL.

The local FQ `size` documentation mentions strings, but its implementation
currently requires an array. Native Polars character/byte counts are therefore
an extension here, not a verified port of a corresponding FQ string function.

Run `cargo run -p gds --example dataset_bf_path_gql_expressions`. Tests under
`gql_expression/tests.rs` exercise joined Node/Link expressions, arguments and
reruns, constant/empty-match cardinality, null/conditional handling, LOAD
records, scope/type/alias errors, plan replay and lowered-plan serialization.
