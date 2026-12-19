# Keeping the DataFrame DSL aligned with Polars

The reference client is the **Rust** crate `crates/polars-python` in the
Polars repository. Its Rust methods show which engine objects, options and
errors make up the client contract. Organon expresses that contract in Rust
through `gds::dataframe::prelude`. GDS has no Python runtime requirement.
Python callers can help verify observable behavior such as column order.

## Component ownership

| Component | Reference under `crates/polars-python/src` | Organon implementation |
|---|---|---|
| Frame owns Series | `dataframe/general.rs`, `series/general.rs` | [GDSDataFrame](../src/collections/dataframe/frame.rs), [GDSSeries](../src/collections/dataframe/series.rs) |
| LazyFrame owns Expr | `lazyframe/general.rs`, `expr/general.rs`, `expr/selector.rs` | [GDSLazyFrame](../src/collections/dataframe/lazy.rs), [selectors](../src/collections/dataframe/selectors.rs), [expression namespaces](../src/collections/dataframe/expressions/) |
| Plan records the computation | Logical plans built by the LazyFrame methods | [GDSPlan](../src/collections/dataframe/dsl_plan.rs), [preparation](../src/collections/dataframe/prepared.rs) |

The Kernel owns this behavior. Dataset consumes the same expressions and
adds graph semantics, including scope and admission rules. A useful check
on a change is to run the same projection eagerly, lazily, and after plan
serialization. Compare its ordered schema and values, including nulls.
Make new Dataset semantics explicit in the [compatibility matrix](FRAME-COMPATIBILITY-MATRIX.md).

## Current baseline

The source comparison used Polars checkout `4d5208aa6e` with
`PYPOLARS_VERSION = "2.2.0"`. The workspace resolves the Rust engine
and its companion crates to **0.55.2**. These versions move independently.

- `frame.to_series(-1)` returns the last native Series. `frame.series(-1)`
  opens the same column through `GDSSeries`. Both support negative positions.
  `gather` preserves repeated row indices. `n_unique` counts distinct rows
  after expanding the selected expressions, including zero-column subsets.
- Named projections take an ordered slice of pairs. Scalars broadcast.
  Selectors remain expressions until schema resolution. Use
  `cs::expand_selector` for explicit, fallible inspection. Missing names
  fail by default. `cs::by_name_optional` skips them.
- `filter_inputs` and `remove_inputs` combine predicates and named equality
  constraints into one expression. Removal retains null predicate results.
- The 0.55 list and array namespaces use `eval` for per-element transformations
  and `agg` for reductions. An array's unique values are returned as a list.
  GQL admits only the specific element-local Boolean reductions it needs.
- Sampling takes `Option<bool>` for shuffle. Sorted merges take multiple
  keys and a maintain-order flag. Business-day holidays are expressions.
  Window construction can fail. Ordered collection requests `implode(true)`.
- Polars recursively resolves deep joins during schema inspection and
  collection. The DataFrame client uses `stacker::maybe_grow` at these
  boundaries to keep a query on its calling thread. The regression test
  prepares and collects 48 successive projections on a 2 MiB worker.
- Parquet statistics use the footer belonging to the column chunk. The compact
  metadata API dropped the old chunk summary fields `encodings`, `file_path`
  and `file_offset`. Page offsets and the byte range remain available.

For example, this projection resolves the final index **after** adding a column.

```rust
use gds::dataframe::prelude::*;

fn project(frame: &DataFrame) -> gds::dataframe::pl::PolarsResult<DataFrame> {
    frame.lazy()
        .with_columns_exprs(vec![lit(7_i64).alias("extra")])
        .select_exprs(vec![cs::by_index(&[-1, 0]).as_expr()])
        .collect_frame()
}
```

The checkout has `map` and `union_dtype` selectors that the 0.55.2 engine
cannot represent. It also corrects an intersection bug in
`Selector::to_dtype_selector`. Keep the nested datatype regression test
when replacing the local conversion with the upstream fix.

## Eager arithmetic

[Frame and Series arithmetic](../src/collections/dataframe/arithmetic.rs)
follows `dataframe/general.rs` and `series/arithmetic.rs`. The named methods
are `add`, `sub`, `mul`, `div`, `rem` and `floordiv`. Frame pairs take the
`_df` suffix. Rust operators on borrowed operands return `PolarsResult`.
Scalar operators use a one-element typed Series, so Polars' Series coercion
rules apply. An explicit `f64` operand allows fractional division. This
differs from the raw binding's dtype-specific scalar entry points.

In 0.55.2 the engine's Frame alignment helper is private and its unmatched
column loop stops at the row count. GDS handles unequal widths and floor
division explicitly. Missing cells are null, paired columns keep their
left names, and a Series operand must have length one or match the Frame
height. See the [arithmetic tests](../tests/dataframe_arithmetic.rs).

## Comparisons, filtering and aggregation

[Comparisons](../src/collections/dataframe/comparison.rs) follow
`series/comparison.rs`. The six comparisons accept a Series or a typed
scalar through one Rust method per operation. `eq` produces a Boolean
Series and propagates nulls. `eq_missing` treats paired nulls as equal.
`equals` checks the whole Series. Use `equals_with_options` to specify
dtype, name and null checks. Frame equality includes column names and
order. `equals_with_nulls(other, false)` rejects matching nulls.

| Question | Eager client | Expression in a LazyFrame |
|---|---|---|
| Which values match? | `rolls.gt_eq(14)?` | `col("rolls").gt_eq(lit(14))` |
| Which rows stay? | `frame.filter(&mask)?` | `frame.lazy().filter(predicate)` |
| How many rows? | `frame.height()` | `len()` |
| How many known values? | `rolls.count()` | `col("rolls").count()` |
| What is the sum? | `rolls.sum()?` | `col("rolls").sum()` |
| Which elements within each list? | `lists.list().filter(predicate)?` | `list_ns(col("batches")).filter(predicate)` |

Both `filter` and `remove` accept Boolean Series or expressions on Frame
and LazyFrame. `remove` preserves unknowns. A stored mask is positional,
so build an expression if the input can change. See the
[client contracts](../tests/dataframe_selection.rs) for the null truth
tables, shape errors, grouped counts and serialized Plan replay.

[Series reductions](../src/collections/dataframe/reductions.rs) use the
scalar kernels in `series/aggregation.rs` and return owned `AnyValue`
results for typed values. Frame reductions return a one-row Frame.
Horizontal Frame reductions return a `GDSSeries` with a value per row.
The `bitwise` and `approx_unique` features enable the corresponding
kernels. The pinned engine accepts one quantile fraction at a time.
The checkout also supports lists of fractions. Cumulative horizontal
sums here use named prefixes of explicit expressions on 0.55.2.

## Series manipulation and the String namespace

[Series methods](../src/collections/dataframe/series/manipulation.rs)
follow `series/general.rs`. A slice, sort, cast, alias or rechunk returns a
Series. `rename`, `append`, `extend` and `shrink_to_fit` require mutable access.
Use `to_frame()` for a one-column Frame. Frequency tables, dummy columns
and struct unnesting return the Frame client directly.

| Reference surface at `4d5208aa6e` | Explicit local names matched | Reading |
|---|---:|---|
| `series/general.rs` | 54 of 59 | Rust derives `Clone`. Pointer access, Python objects and two extension methods remain outside this pass. |
| `expr/string.rs` → [ExprString](../src/collections/dataframe/expressions/string.rs) | 56 of 57 | Polars enables `to_titlecase` only on nightly. |
| `expr/string.rs` → [StringNameSpace](../src/collections/dataframe/namespaces/string.rs) | 55 of 57 | The same titlecase restriction applies. Multi-column formatting lives on Expr as `format_str`. |

These counts track names. Use the [Series and String tests](../tests/dataframe_strings.rs)
for evidence about results, types, errors and Plan replay. The String
namespace now returns `GDSSeries` from its operations. Call `into_series()`
at a boundary that needs ownership of a Polars Series. For a column
literally named `*` or `^label$`, use `col_exact`. Series expressions use
that exact lookup automatically.

- `split` uses literal delimiters. Both regex split variants now use the
  engine's regex kernels and honor `strict`. `extract_groups` validates
  the pattern and produces a struct with named captures.
- `contains` and `find` accept `None` for the binding's default regex
  behavior. Pass `true` for literal search. `replace_many` takes an
  explicit final `leftmost` argument.
- The checkout has `to_code_point` and `from_code_point` beyond the
  pinned engine. The [named Rust operations](../src/collections/dataframe/row_functions.rs)
  implement the first Unicode scalar and its inverse. The inverse rejects
  invalid scalar values and noninteger inputs. Only DataFrame Plan replay
  recognizes these new names. BaseFrame's graph expression rules stay
  unchanged. Review these adapters on the next engine upgrade.

## List, Array and Struct

The [inventory](../../tools/polars_surface_diff.sh) checks both adapters
against explicit names in the Rust binding. The [nested tests](../tests/dataframe_nested.rs)
check behavior. The [order example](../examples/dataframe_nested.rs) compares
the same values across eager evaluation, LazyFrame and a replayed Plan.

| Binding | Expr names | Series names | Engine boundary |
|---|---|---|---|
| `expr/list.rs` | 30 of 31 | 30 of 31 | `to_map` needs the Map dtype absent from 0.55.2. |
| `expr/array.rs` | 24 of 24 | 24 of 24 | `dot` validates width and numeric supertype before summing pairwise products. |
| `expr/struct.rs` | 9 of 9 | 9 of 9 | `eval` projects fields using the pinned engine's `with_fields` scope. |

- Eager operations return `GDSSeries` for one result. Struct `multiple_fields`,
  `field_many` and `unnest` return `GDSDataFrame`. A single-Series evaluation
  rejects multi-column output. Use `field_exact` for literal selector names.
- `list().set_operation(&other, SetOperation::Intersection)` accepts another
  Series. In an expression use `list_ns(col("items"))` with a column or
  literal. List and Array slices accept `None` for the remaining length.
  `explode_with_options` controls empty and missing rows separately.
- `arr().to_struct()` uses generated names. `to_struct_named(&["plain", "seeded"])`
  uses the checked rename operation. On each engine upgrade, revisit
  [named Rust operations](../src/collections/dataframe/row_functions.rs)
  for field count checks and array products, plus the [selector workaround](../src/collections/dataframe/expressions/structure.rs)
  for field names that look like patterns. These DataFrame operations leave
  the BaseFrame graph admission list unchanged.

The Kernel already has logical property Maps. [GQL Map operations](../src/collections/dataset/base_frame/FLOWQUERY-EXPRESSION-PARITY.md#property-maps)
use checked key/value entries on 0.55.2. The [storage mapping](../src/collections/dataframe/property_map.rs)
keeps the four typed Maps and their array forms available to the catalog.
Revisit this mapping when the engine provides native `dtype-map` support.
Keep the key-presence and [Path replay tests](../tests/gql_property_maps.rs)
when migrating.

## Reviewing the client boundary

- **Expr** is Polars' `Expr` under the name `GDSExpr`. The reference
  `expr/general.rs` has 181 explicit methods at the checkout above.
  Check method semantics against the engine before adding a wrapper.
  For example, `col("rolls").filter(predicate).sum()` restricts the
  input to one aggregation. `frame.filter(predicate)` selects whole rows.
- **Functions** build expressions. `functions/aggregation/horizontal.rs`
  re-exports the six shared Polars builders. The local vertical helpers
  expand column names into expressions. Compare by behavior too.
  For example, upstream `as_struct` corresponds to `structure` or `record`.
- **Namespaces** have two entry points. Start with
  [expressions](../src/collections/dataframe/expressions/) and check
  the [Series adapters](../src/collections/dataframe/namespaces/) on the same
  values. List filtering runs in element scope. Binary encoding
  and Expr metadata still have spelling or capability
  gaps deserving individual tests.
- **Dataset clients** use `GDSExpr` in the DAG and the `td!` and `plan!`
  macros. To review remaining native calls, run
  `rg 'pl::' gds/src/collections/dataset gds/examples`. Table construction,
  native dtype matching, plan traversal and Polars errors still use
  [pl](../src/collections/dataframe/pl.rs). A path search alone misses
  imported names and methods available on the engine Expr.

## Checking the next change

Run from the Organon root. The inventory defaults to `$HOME/GitHub/polars`.
Pass a checkout path or its `crates/polars-python` directory as the first
argument, or set `POLARS_REPO`.

```sh
tools/polars_surface_diff.sh > /tmp/organon-polars-surface.md
cargo check --locked --workspace --all-targets
cargo test --locked -p gds --test dataframe_client --test dataframe_root --test dataframe_arithmetic --example dataframe_arithmetic
cargo test --locked -p gds --test dataframe_selection --example dataframe_selection
cargo test --locked -p gds --test dataframe_strings --example dataframe_labels
cargo test --locked -p gds --test dataframe_nested --example dataframe_nested
cargo test --locked -p gds --test gql_property_maps
cargo test --locked -p gds --lib
```

The inventory compares explicit Rust names in paired files. Review signatures,
feature gates, macro-generated methods and implementations by hand. For example,
`GDSExpr` uses Polars' own `Expr`, and a matching method name can still be a stub.
Use [client tests](../tests/dataframe_client.rs) and [plan tests](../tests/dataframe_root.rs)
as executable evidence. On engine upgrades, include the Dataset tests of
correlated lists and named function replay. Serialized plans are engine-specific.

The function inventory groups explicit names by upstream file. It includes
binding utilities and feature-gated code. Prioritize runnable queries over
name counts. The existing Frame and LazyFrame `describe` methods still
return their inputs and must not be used for statistical summaries.
