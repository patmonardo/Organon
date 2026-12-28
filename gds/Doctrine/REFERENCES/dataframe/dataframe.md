# DataFrame as the root DSL

**A DataFrame makes a determination over typed Series expressible, inspectable
and executable.** Polars supplies the engine. `gds::GDSDataFrame` is the
root Object, also available as `gds::DataFrame`. A program can start here,
compose its work and return another DataFrame without invoking Dataset,
GQL or the Shell.
See the [Rust client comparison](../../../doc/POLARS-UPSTREAM-SYNC.md) for the Polars source, engine version and parity tests.

## The three Components

| Component | Rust API | What it makes available |
|---|---|---|
| [Frame](../../../src/collections/dataframe/frame.rs) | `GDSDataFrame` | Rows, named Series, values, nulls and the ordered schema |
| [LazyFrame](../../../src/collections/dataframe/lazy.rs) | `GDSLazyFrame` | Expressions composed into filters, projections, joins and aggregations |
| [Plan](../../../src/collections/dataframe/dsl_plan.rs) | `GDSPlan` | The logical operations, their expressions and the plan that can be inspected or replayed |

Series belongs to Frame. Expr belongs to the language of LazyFrame.
An Expr can be written independently and used through an eager Frame method.
For example, `filter_expr` delegates to LazyFrame and collects immediately.
The earlier [Intuition reading](dataframe-intuition.md) follows the table,
a column and a judgment into Dataset. The table above describes the Component
design of the root DSL itself.

## What does a type determine?

Read [What does a DataFrame know about its types?](type-determination.md)
with [Exemplar 042](../../EXEMPLARS/dataframe/042-type-judgment.md).
A pair of integers can stand for two varieties of bread in either order.
The expression establishes the order. A carefully chosen observation
tests whether that order agrees with the pricing rule.

```sh
bash gds/Doctrine/workbench.sh run types
```

[Exemplar 043](../../EXEMPLARS/dataframe/043-clock.md) goes one step
further. Two calculations agree on the schema and the mean. Can they
still disagree about which events happened after the trigger?

[Exemplar 044](../../EXEMPLARS/dataframe/044-predicates.md) follows two
detectors into three-valued logic. Ask which events contradict a rule
and which events still lack a decision.

[Exemplar 045](../../EXEMPLARS/dataframe/045-scope.md) groups events
into runs. Can the detector that witnesses an event change with each
row, or must a single detector cover an entire run?

[Exemplar 046](../../EXEMPLARS/dataframe/046-windows.md) returns a
run mean to each observation with `over()`. Compare two Plans that
show the same events but disagree about which events supply the mean.

## Start with one column

A bakery made 14 plain rolls on Monday. A bag holds four. That gives
three full bags and two rolls left over. The same calculation can answer
the question for three days at once.

```rust
use gds::dataframe::prelude::*;

let rolls = tbl_def!(
    (plain: i64 => [14, 23, 30]),
    (seeded: i64 => [9, 17, 12]),
)?;
let plain = rolls.column("plain")?;
let bags = plain.floordiv(4_i64)?;
let loose = (&plain % 4_i64)?;
assert_eq!(bags.get_index(0)?, AnyValue::Int64(3));
assert_eq!(loose.get_index(0)?, AnyValue::Int64(2));
```

Change the right operand to change how values are paired.

| Question | Rust expression | Pairing |
|---|---|---|
| How many full bags of each variety? | `rolls.floordiv(4_i64)?` | One number for every cell |
| What if the bag size changes daily? | `rolls.floordiv(&daily)?` | One Series shared across the columns |
| What if the two varieties use different bags? | `rolls.floordiv_df(&sizes)?` | Two Frames paired by position |

Use `plain.div(4_f64)?` to include fractional bags. With two integer operands,
Polars' Rust division returns an integer. An unknown count stays null.
The [arithmetic example](../../../examples.old/dataframe_arithmetic.rs) uses
floating-point columns so you can compare the two divisions. It leaves
Wednesday's seeded count missing to show how that uncertainty travels.

## Which batches had at least 14 rolls?

Put each batch on its own row. The comparison answers the question once
per row. That column of answers is called a **mask**.

```rust
use gds::dataframe::prelude::*;

let batches = TableBuilder::new()
    .with_str_column("batch", &["Mon plain", "Mon seeded", "Tue plain",
                                "Tue seeded", "Wed plain", "Wed seeded"])
    .with_i64_opt_column("rolls", &[Some(14), Some(9), Some(23), Some(17), Some(30), None])
    .build()?;
let rolls = batches.column("rolls")?;
let mask = rolls.gt_eq(14)?;
let selected = batches.filter(&mask)?;
assert_eq!(selected.height(), 4);
assert_eq!(rolls.filter(&mask)?.sum()?, AnyValue::Int64(84));

let remaining = batches.remove(&mask)?;
assert_eq!(remaining.height(), 2);
assert_eq!(remaining.column("rolls")?.count(), 1);
```

Wednesday's seeded batch has no recorded count. Its comparison is unknown.
`filter` keeps only true answers. `remove` drops only true answers. That
leaves two rows after removal, with just one known count, nine. The mean
of the known counts is nine.

A mask belongs to the rows that produced it. For a reusable question,
write an **Expr**. LazyFrame evaluates it against the rows at that point
in the Plan.

```rust
let summary = batches.lazy()
    .filter(col("rolls").gt_eq(lit(14)))
    .select_exprs(vec![
        len().alias("rows"),
        col("rolls").count().alias("known"),
        col("rolls").sum().alias("total"),
        col("rolls").mean().alias("average"),
    ])
    .collect_frame()?;
assert_eq!(summary.column("average")?.first(false), AnyValue::Float64(21.0));
```

Try **Compare, filter & summarize** on the DataFrame dashboard. Its
[worked example](../../../examples.old/dataframe_selection.rs) checks the
Series and LazyFrame summaries against each other. For a different scope,
`list_ns(col("batches")).filter(element().gt_eq(lit(14)))` filters the
values inside each list. An empty list still occupies its original row.

## Which labels belong together?

A namespace gives a Series a vocabulary for a particular kind of value.
For text, enter it with `.str()`. Every String operation below returns a
Series. Once the labels are ready, `value_counts` gives us a Frame again.

```rust
use gds::dataframe::prelude::*;

let labels = GDSSeries::from("label", &[
    Some(" Rye "), Some("RYE"), Some("rye"),
    Some("Café"), Some("Cafe\u{301}"), None,
][..]);
let trimmed = labels.str().strip_whitespace()?;
let lower = trimmed.str().to_lowercase()?;
let cleaned = lower.str().normalize(UnicodeForm::NFC)?;
let counts = cleaned.value_counts(false, false, "batches", false)?;
assert_eq!(lower.n_unique()?, 4);
assert_eq!(counts.height(), 3);
```

Two labels look like *Café*. The fourth batch has one code point for
`é`. The fifth has two, an `e` followed by a combining accent. Lowercasing
merges the three rye labels. Unicode normalization then merges the two
café labels. The last batch has no recorded label, so it forms a separate
group. Choosing which distinctions to preserve is part of the question.

The [worked example](../../../examples.old/dataframe_labels.rs) expresses the
same operations on a LazyFrame and checks every stage against the
serialized Plan. Open **Clean & count labels** on the DataFrame dashboard
to follow one batch through those stages.

## How much does each order cost?

A **List** can hold any number of rolls. An **Array** has two positions
here because we sell two varieties. A **Struct** gives those counts names
and keeps the total beside them. Each step preserves one row per order.

```rust
use gds::dataframe::prelude::*;

let items = GDSSeries::from_list_str("items", &[
    &["plain", "seeded", "plain"], &["seeded"], &[],
]);
let orders = items.to_frame()?;
let prices = GDSSeries::from("prices", &[2_u32, 3][..]).reshape(&[1, 2])?;
let counts = concat_arr(&[
    list_ns(col("items")).count_matches("plain"),
    list_ns(col("items")).count_matches("seeded"),
])?;
let pair = arr_ns(col("counts"));
let named = pair.clone().to_struct_named(&["plain", "seeded"]);
let receipt = struct_ns(named).with_fields(vec![pair.dot(&prices).alias("total")]);
let table = orders.lazy()
    .with_columns_exprs(vec![counts.alias("counts")])
    .select_exprs(vec![struct_ns(receipt).unnest()])
    .collect_frame()?;
assert_eq!(table.column("total")?.first(false), AnyValue::UInt32(7));
assert_eq!(table.column("total")?.last(false), AnyValue::UInt32(0));
```

The first order has two plain rolls at \$2 each and one seeded roll at \$3.
The dot product pairs each count with the price in the same position.
The empty order still has a price of zero. In **Price an order** on the
Dashboard, switch between the four shapes to see the same order at each
step. The [Rust example](../../../examples.old/dataframe_nested.rs) checks
the eager Series against a replayed Plan.

Inside a struct, `field("plain")` reads the count. `col("plain")` reads a
column of the surrounding Frame. Use `with_fields` to keep the existing
fields and `eval` to return only the fields you request. For example,
`receipt.struct_().eval(vec![(field("plain") + field("seeded")).alias("rolls")])?`
on a Series gives a one-field Struct. Calling `unnest()?` on its struct
namespace opens the fields as columns of a Frame.

## One judgment, two applications

Run the [standalone example](../../../examples.old/dataframe_root.rs) from the
workspace root with `cargo run --locked -p gds --example dataframe_root`.

```rust
use gds::dataframe::prelude::*;

let frame = tbl_def!(
    (word: ["birds", "sing", "fly", "rest"]),
    (occurrences: i64 => [4, 2, 1, 1]),
)?;
let repeated = expr!(occurrences > 1_i64);
let marked = frame.with_columns(&[repeated.clone().alias("repeated")])?;
let prepared = frame.lazy().filter(repeated).select_exprs(vec![col("word")]).prepare()?;
let result: GDSDataFrame = prepared.collect_frame()?;
```

The mark records a Boolean for all four rows. The filter admits two rows.
The example checks that reading the mark back as a predicate yields the same
words in the same order. Both paths use the same judgment. A caller can
use either result as the beginning of another computation.

## What the Plan preserves

`lazy.plan()` exposes the logical plan already inside the LazyFrame.
`plan.lazy()` reopens it for composition. `plan.collect_frame()` replays
it with Polars defaults. Reopening a plan can read its sources again.

Use [`lazy.prepare()`](../../../src/collections/dataframe/prepared.rs)
to retain the configured computation. Preparation resolves the ordered
output schema and compares it with the optimized schema before collecting
the result. Each [IR operation](../../../src/collections/dataframe/ir_plan.rs)
exposes its own output fields and the columns its expressions read.
`prepared.collect_frame()` checks the returned Frame against that schema.
The IR views describe planning. The configured LazyFrame performs collection.

`lazy.collect_frame()` provides direct collection when separate inspection
is unnecessary. The existing `lazy.collect()` returns a native Polars table
for interoperability. Neither collection attaches a plan to the resulting
Frame. Keep the plan if later inspection or replay matters.

## How higher Designs use DataFrame

BaseFrame gives the three Components graph-specific roles. Its Node holds the
result, Link the deferred computation, and Path the retained logical plan.
The [graph pattern](../dataset/baseframe.md) supplies the identity constraints
that explain why particular joins and predicates occur.

[Dataset Plan](plan.md) adds commitments about a Model and its Features.
[BaseFrame preparation](../../../src/collections/dataset/base_frame/optimizer.rs)
first asks Dataset to lower those commitments, then delegates the Polars
schema check to DataFrame. Equal output schemas alone cannot establish that
a query counted the right observations.

---

## DataFrame As Enclosure

DataFrame encloses live data without yet interpreting it as Dataset meaning.
This enclosure is not dead storage. It is formed immediacy: contents have enough
shape to be addressed, counted, typed, filtered, selected, joined, grouped, and
written.

The doctrinal word for this first enclosure is Intuition. From the Dataset side,
the same enclosure is EssentialBeing: determinate enough to mediate, not yet
mediated.

---

## Construction Discipline

Construction is where raw contents become a Frame.

Current construction surfaces include:

- columns
- rows
- records
- series
- schema pairs
- schema overrides
- orientation and strictness options

Construction is therefore not a minor utility. It is the threshold where loose
content receives tabular form.

Review rule:

If construction hides column order, dtype, schema, or null behavior, it weakens
the beginning of the path.

---

## Ordinary Operations

The ordinary DataFrame surface includes operations such as:

- `select`
- `filter`
- `with_columns`
- `sort`
- `group_by`
- `join`
- horizontal aggregations
- mapping over rows or columns
- `to_struct`
- table IO (`csv`, `json`, `ipc`, `parquet`)

These operations are not yet Dataset doctrine. They are how the immediate body
moves in its own sphere.

When Dataset later reflects DataFrame, some of these operations become material
for Plan. But inside DataFrame they remain ordinary tabular transformations.

---

## Relation To Dataset

The relation is asymmetrical:

- DataFrame can exist, execute, serialize, and write artifacts without Dataset.
- Dataset requires a DataFrame body in order to mediate anything concrete.

So Dataset is not a replacement for DataFrame. Dataset is a higher-order reading
of the same body.

This is why the first Dataset question is always:

`Where does the raw content become a DataFrame body?`

---

## Relation To Shell

Shell reads DataFrame as the immediate register.

The minimum Shell needs from DataFrame is:

- column names
- dtypes
- row count
- column count
- a schema seed
- a path into the mediated Dataset register

`ShellDataFrameKnowledge` is deliberately smaller than the full DataFrame API.
It records what the Shell needs to know about the immediate body, not everything
Polars can do.

---

## Boundary Rule

Do not make DataFrame responsible for Dataset mediation.

DataFrame does not by itself:

- name semantic intent
- prepare Model essence
- bind Feature roles
- govern Dataset Plan commitments
- produce SemDataset meaning
- validate PureForm return

DataFrame supplies the formed body. Dataset mediates. Shell governs the path.

---

## Doctrine-First Implementation Horizon

For the current phase, doctrine leads implementation. We write the required
shape first, then implement in Rust in small, testable batches.

This means:

- do not force premature API churn just to satisfy every doctrinal sentence now
- keep implementation TODOs explicit and local to the doctrine
- treat doctrine as the ideal contract for upcoming code work

### Planned TODO Bands

1. DataFrame beginning clarity TODO
  - tighten construction-time schema and orientation diagnostics
  - standardize shape and dtype reporting surfaces across wrappers

2. Expr passage discipline TODO
  - make the handoff from immediate Expr operations to mediated Plan usage
    more explicit in examples and helper APIs

3. Shell seed reliability TODO
  - ensure every DataFrame entry path preserves the minimum seed contract:
    columns, dtypes, row_count, column_count, schema projection

4. Projection backends TODO
  - keep Postgres/Neo4j/GML/TS/Rust/JSON/Zod projections downstream of
    DataFrame/Dataset grammar instead of introducing bypass surfaces

None of these TODOs requires breaking the doctrine-first method. They are
implementation consequences of it.

---

## Review Rule

When reviewing a DataFrame change, ask:

1. Does it preserve the ordinary Polars-facing body?
2. Are columns, dtypes, rows, schema, and shape still inspectable?
3. Which Component owns the change and which Objects does it expose?
4. Does it keep DataFrame operations distinct from Dataset Plan mediation?
5. Can Shell still seed its immediate register from the resulting body?

If these answers are unclear, the beginning of the Dataset path has become
unclear.

---

## The DataFrame Method

The DataFrame Method is the doctrinal procedure for working with DataFrame at
any scale: new API, new example, projection path, or code review. It is a
five-step cycle. Each step names the governing doctrine, the practical question,
and the acceptable answer form.

Run each step in order. A step that cannot be answered halts the work until it
is clarified.

---

### Step 1 — Locate the Beginning (EssentialBeing)

Governing doctrine: DataFrame is EssentialBeing. It is immediate and determinate
enough to mediate, but not yet mediated.

Question:

> Where does the raw content become a Frame with named, typed Series?

Acceptable answer form:

- name the construction surface used (columns / rows / records / series / IO)
- state the schema: column names and dtypes at construction time
- confirm that no Dataset concept has entered before this point

If construction is ambiguous or the schema is not stateable, the Beginning is
not yet a Beginning. Resolve it before proceeding.

---

### Step 2 — State the Asymmetry

Governing doctrine: DataFrame executes alone. Dataset cannot mediate without
DataFrame. Mediation is a higher-order reading, not a second body.

Question:

> Can this DataFrame body exist and execute independently of Dataset?

Acceptable answer form:

- yes: the body constructs, filters, selects, and writes without Dataset
- if no: identify which Dataset concept has leaked into DataFrame and remove it

This step catches the most common architectural error: making DataFrame
dependent on Dataset awareness it should not carry.

---

### Step 3 — Identify what Dataset adds

When Dataset takes up the Frame, identify the Model requirements, the
Series proposed as Features and the expressions that implement them.
Name the rule or decision by which each proposal is admitted or refused.
Standalone DataFrame computations need no such admission.

---

### Step 4 — Check the Plan boundary

Which Plan does the caller hold? A DataFrame `GDSPlan` exposes logical
operations. A prepared DataFrame plan also keeps the configured LazyFrame.
A Dataset `Plan` can contain commitments that still await lowering.
Show which columns the plan reads, which survive projection, and what
evidence remains available after collection.

---

### Step 5 — Verify the Shell Seed

Governing doctrine: Shell reads DataFrame as the immediate register. The minimum
Shell seed contract must survive every DataFrame entry path.

Question:

> After this work, can Shell still produce a valid seed from the DataFrame body?

Acceptable answer form:

- column names: present and non-empty
- dtypes: all columns typed
- row_count: stateable (may be approximate for lazy bodies)
- column_count: stateable
- schema projection: addressable by `ShellDataFrameKnowledge`

If Shell cannot produce a seed, the DataFrame body has lost enough determinacy
that the path into Dataset and PureForm return is severed. This is a hard stop.

---

### Method Summary

| Step | Governing Doctrine | Central Question |
|---|---|---|
| 1 | EssentialBeing | Where does raw content become Frame? |
| 2 | Asymmetry | Can this body execute without Dataset? |
| 3 | Dataset mediation | What determinations does Dataset add? |
| 4 | Plan Boundary | What does the Plan retain and exclude? |
| 5 | Shell Seed | Can Shell still read the minimum register? |

Each step is a constraint, not a checkbox. A step answered with a vague
affirmative is not answered. The Method earns its result only when each
question receives a stateable, falsifiable answer.
