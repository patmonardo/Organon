# Exemplar 044 — Which events remain undecided?

[The clock experiment](043-clock.md) asked whether a detection happened
after the trigger. Give two detectors that question independently.
Each returns true, false or no reading. What can we conclude from one
positive report and one missing report?

```sh
bash gds/Doctrine/workbench.sh run predicates both
bash gds/Doctrine/workbench.sh run predicates either
```

Find event **3** in each result. The readings stay fixed. The rule
changes. Follow the [RustScript](../../../examples.old/dataframe_predicates.rs)
or inspect the [recording for both detectors](../../../fixtures.old/collections/dataframe/dataframe_predicates.json).

## Frame · Preserve the question on every row

The nine synthetic events exhaust the possible pairs. They are a test
of the rule, so their frequencies tell us nothing about the reliability
of either detector. We interpret a null as an unknown answer to the
timing question. The reason for its absence would require another column.

```rust
let (t, f, u) = (Some(true), Some(false), None);
let input = tbl_def!(
    (event: i64 => [1, 2, 3, 4, 5, 6, 7, 8, 9]),
    (a: Option<bool> => [t, t, t, f, f, f, u, u, u]),
    (b: Option<bool> => [t, f, u, t, f, u, t, f, u])
)?;
```

## LazyFrame · Evaluate before filtering

```rust
let query = input.lazy().with_columns_exprs(vec![
    expr!(a && b).alias("both"),
    expr!(a || b).alias("either"),
    expr!(a ^ b).alias("exactly_one"),
]);
```

The macro builds expressions over columns. Rust's scalar short-circuit
control flow does not apply. A decisive Boolean result gives no guarantee
that Polars skipped evaluating the other operand.

| Event | A | B | Both | Either | Exactly one |
|---:|:-:|:-:|:-:|:-:|:-:|
| 1 | T | T | T | T | F |
| 2 | T | F | F | T | T |
| 3 | T | ? | ? | T | ? |
| 4 | F | T | F | T | T |
| 5 | F | F | F | F | F |
| 6 | F | ? | F | ? | ? |
| 7 | ? | T | ? | T | ? |
| 8 | ? | F | F | ? | ? |
| 9 | ? | ? | ? | ? | ? |

Read rows 3 and 6 together. A single true settles OR. A single false
settles AND. XOR needs both answers. These are the strong Kleene rules
for AND and OR, with null propagating through negation and XOR.
Across two columns, `all_horizontal` and `any_horizontal` give the same
answers as AND and OR respectively.

Try `expr!(a || (!a))`. On rows 7–9 it returns null. A missing report
leaves both operands unknown. This is a statement about the evaluation
of a nullable expression. It does not decide a question about the
validity of excluded middle in classical logic.

## Plan · What did the filter discard?

```mermaid
flowchart LR
  F["Frame<br/>two reports"] --> L["LazyFrame<br/>predicate p"]
  L --> P["Plan<br/>prepare and replay"]
  P -->|filter p| T["True · 1"]
  P -->|filter NOT p| N["False · 2, 4, 5, 6, 8"]
  P -->|filter is_null p| U["Unknown · 3, 7, 9"]
  N --> R["remove p · 8 events"]
  U --> R
```

For the **both** rule, compare these operations on the Frame with the
computed Boolean column. Each line starts from the same nine events.

| RustScript | Rows retained | Question |
|---|---:|---|
| `table.filter(col("both"))?` | 1 | Which events satisfy the rule? |
| `table.filter(col("both").not())?` | 5 | Which events contradict it? |
| `table.filter(col("both").is_null())?` | 3 | Which events remain undecided? |
| `table.remove(col("both"))?` | 8 | Which events remain after removing confirmed ones? |

**Negating a predicate and complementing a selection are different
operations.** Negation leaves unknown unchanged. Filtering keeps only
true. To reproduce `remove` with a filter, use
`col("both").neq_missing(lit(true))`. This comparison always gives a
definite Boolean here, including when the left operand is null.

Switch to **either**. The number of undecided events is still three.
Their IDs are now 6, 8 and 9. Comparing counts alone misses the change
in which readings need investigation.

## A second judgment over the remaining events

After removing every confirmed event, does any remaining event satisfy
the rule? Ask the Boolean Series twice.

```rust
let rest = table.remove(col("both"))?.column("both")?;
assert_eq!(rest.any(true)?, Some(false));
assert_eq!(rest.any(false)?, None);
```

The argument is `ignore_nulls`. The first call considers the five
known answers. All five are false. The second considers all eight
answers. Any of the three missing answers could still be true.

This is a reduction **down** the Series. Contrast it with the decision
**across** detectors for one event. On an empty Boolean Series,
`any(false)` yields false and `all(false)` yields true. On a Series
containing a single null, both yield unknown. The difference between
no events and one event without a report matters.

The Kernel checks every pair against the [expected truth table](../../../tests/dataframe_boolean.rs)
and replays the selections. Which reports suffice to confirm an event
is a separate decision that needs a reason grounded in the experiment.

```sh
cargo test --locked -p gds --test dataframe_boolean --test dataframe_selection --example dataframe_predicates
```
