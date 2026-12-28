# Exemplar 042 — Which roll costs more?

## Principle

**Two Plans can agree on every output type and disagree on the price of
an order.** An observation teaches us something about the pricing rule
only if it can distinguish the alternatives.

Start with the [DataFrame lesson](http://127.0.0.1:3000/dataframe) **Price
an order** or read its [recording](../../../fixtures.old/collections/dataframe/dataframe_nested.json).
A plain roll costs \$2. A seeded roll costs \$3. The new
[RustScript study](../../../examples.old/dataframe_type_judgment.rs) keeps the
first order and adds an order with one of each variety.

## Frame · Establish the rule by name

```rust
let orders = tbl_def!((plain: i64 => [2, 1]), (seeded: i64 => [1, 1]))?;
let plain = orders.column("plain")?;
let seeded = orders.column("seeded")?;
let named = plain.mul(2_i64)?.add(seeded.mul(3_i64)?)?;
```

Read the second order first. We know the total is \$5. Can this observation
tell us which variety costs \$3?

## LazyFrame · Replace names with positions

```rust
let pairs = orders.select(&[
    concat_arr(&[col("plain"), col("seeded")])?.alias("counts")
])?;
```

Each cell of `counts` is now a pair. The order in `concat_arr` carries the
convention. The dtype states only that there are two integers.

The study builds the same expression with two different price arrays.
In each case one price row broadcasts across all orders.

```rust
let prices = GDSSeries::from("prices", &rates[..]).reshape(&[1, 2])?;
let total = arr_ns(col("counts")).dot(&prices).alias("total");
```

Before collecting, inspect the four fields in the [recording](../../../fixtures.old/collections/dataframe/dataframe_type_judgment.json).
The two calculations agree on all four. Try to locate the price rule in
the type of `total`. Then locate it in the expression and its operands.

## Plan · Decide what each check establishes

The [client](../../REFERENCES/dataframe/type-determination.md) lets us
ask about a field before evaluating a row.

```rust
let expected = Schema::from_lazy(&mut query)?;
let field = dtype_of(col("receipt")).structure().field_dtype("seeded");
assert_eq!(expected.resolve(&field)?, DataType::Int64);
```

1. **Resolve and optimize.** Polars infers the output types of each query.
   Preparation checks agreement across the two planning stages.
2. **Collect and replay.** Each Plan reproduces its own answer after
   serialization. Even the Plan with swapped prices passes this test.
3. **Test the price rule.** Compare both answers with the independent
   calculation over the two named input Series.

| Plain | Seeded | By name | Prices [2, 3] | Prices [3, 2] |
|---:|---:|---:|---:|---:|
| 1 | 1 | \$5 | \$5 | \$5 |
| 2 | 1 | \$7 | \$7 | \$8 |

For counts `p` and `s`, the swapped total minus the intended total is
`(3p + 2s) − (2p + 3s) = p − s`. Every order with equal counts conceals
the mistake. A thousand more such orders would leave the question open.

## Return to the schema

Construct an empty Frame with `expected.to_frame()`. It still knows the
width of `counts` and both field names of `receipt`. Then inspect
`CollectionsSchema::project_types(&expected)`. Only `items` and `total`
can be reconstructed from their catalog types today. This loss occurs
during translation, even before there are observations to lose.

## Reproduce

```sh
bash gds/Doctrine/workbench.sh run types
bash gds/Doctrine/workbench.sh run types 4 4
bash gds/Doctrine/workbench.sh run types 1 3
cargo test --locked -p gds --test dataframe_schema --example dataframe_type_judgment
```

Pass the plain and seeded counts to change the first order. Predict the
sign of the pricing error before running the last two cases.

**Next experiment.** Reverse the two inputs to `concat_arr` as well as
the prices. The totals agree again. Which check still fails? Look for the
assertion that opens the receipt and compares it with the original Frame.
