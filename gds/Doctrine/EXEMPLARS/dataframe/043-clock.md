# Exemplar 043 — Did the event happen after the trigger?

A detector records an integer clock reading when it fires. A tick lasts
half a nanosecond. A second channel records the trigger on the same clock.
We want to know which detections occurred **strictly after** the trigger.

Start with a short-running clock. Then move the origin forward, keeping
every elapsed interval fixed. Predict what should remain unchanged.

```sh
bash gds/Doctrine/workbench.sh run clock small
bash gds/Doctrine/workbench.sh run clock
```

Read the [RustScript experiment](../../../examples.old/dataframe_clock.rs)
alongside the [large-clock recording](../../../fixtures.old/collections/dataframe/dataframe_clock.json).
All readings are synthetic. This Kernel study tests empirical adequacy
against known intervals and conceptual validity against a change of origin.

```mermaid
flowchart LR
  subgraph D["DataFrame Design"]
    F["Frame<br/>raw Series"]
    L["LazyFrame<br/>parse and timing Exprs"]
    P["Plan<br/>resolve, optimize and replay"]
    F -->|lazy| L -->|prepare| P
    P -->|collect| R["Frame<br/>intervals and validity flags"]
  end
  R -->|compare by row| E["Known offsets"]
  R -->|filter| C["Positive events"]
  R -->|aggregate| M["Mean delay"]
```

## Frame · Which attempts yielded readings?

The first three tokens are decimal integers. The fourth is absent.
The fifth contains the word `lost`. A strict cast to `Int64` fails on
the last token. An existing null is legal in an integer Series.

```rust
let target = Schema::from_pairs([("raw", DataType::Int64)], true)?;
let mut strict = raw.lazy().cast_schema(&target, true);
assert_eq!(Schema::from_lazy(&mut strict)?, target);
assert!(strict.collect_frame().is_err());
```

Polars can resolve the output type before it has parsed any token.
The eager spelling is `raw.cast_schema(&target, true)?`. Both Components
require the named column to exist, even with `strict = false`.

To continue the experiment, retain the original Series and parse into
a second one with `col("raw").cast(DataType::Int64).alias("tick")`.
In a subsequent projection we can ask two different questions.

```rust
col("raw").is_null().alias("missing")
col("raw").is_not_null().and(col("tick").is_null()).alias("rejected")
```

Once both become null in `tick`, the parsed column alone cannot recover
that distinction. Retaining the input lets us revisit the decision.

## LazyFrame · When does Polars introduce a float?

```rust
let scale = col("ns_per_tick");
let early = col("tick") * scale.clone() - col("origin") * scale.clone();
let late = (col("tick") - col("origin")) * scale;
```

Here `tick` and `origin` are `Int64`. The scale is `Float64`.
An explicit **cast** names a target. **Coercion** occurs here when Polars
chooses a common type for the mixed multiplication. Locate the first
multiplication in each expression. How large is the integer entering it?

A strict cast can also lose precision. Try converting the adjacent
integers 2⁵³ and 2⁵³ + 1 to `Float64` and back with strict casts.
Both conversions succeed, yet only one integer survives. In this case
strictness checks whether conversion is allowed. Exact recovery needs
a separate test.

Both outputs are `Float64`. At origin 1,000 the results agree. At origin
2⁵³ the next representable larger binary64 number is 2⁵³ + 2. The
integer one tick above the trigger rounds down, and the one three ticks
above rounds up. Scaling the two large readings separately has already
discarded information by the time we subtract.

| Offset in ticks | Scale first (ns) | Subtract first (ns) | Strictly after? |
|---:|---:|---:|---|
| 0 | 0 | 0 | Both say no |
| 1 | 0 | 0.5 | Only subtraction first says yes |
| 3 | 2 | 1.5 | Both say yes |
| Absent | null | null | Unknown |
| Rejected | null | null | Unknown |

Subtracting first preserves these small integer differences exactly.
This relies on the difference fitting in `Int64` and being exactly
representable when scaled. Check those conditions for a different clock.

## Plan · What would count as a successful check?

The study compares inferred, optimized and materialized schemas and
replays the serialized Plan. Both expressions pass. **Even the means
agree.** The errors of −0.5 and +0.5 ns cancel. Yet filtering on
`elapsed > 0` retains one event under the first expression and two
under the second. A null predicate also drops out of a filter. We
cannot infer that every excluded detection coincided with the trigger.

The decisive test is to translate the clock and compare each interval
with its known offset. This connects a physical requirement to a
repeatable check on the Plan. [Exemplar 042](042-type-judgment.md)
changed the order to expose an error. Here we change the origin while
holding the event sequence fixed.

## Which mean are we reporting?

| RustScript expression | Result | Population |
|---|---:|---|
| `len()` | 5 | All attempted readings |
| `col("subtract_first").count()` | 3 | Parsed readings |
| `col("subtract_first").mean()` | ⅔ ns | Parsed readings, including the genuine zero |
| `col("subtract_first").fill_null(lit(0.0)).mean()` | 0.4 ns | All attempts, assuming both unknown intervals were zero |

The last expression asserts something about the detector. The recording
supplies no evidence that either unknown interval was zero. The first
mean describes the observed subset. Generalizing it to all attempts
requires a reason to believe that losing a reading did not depend on
its delay.

**Try one variation.** Replace a null with a floating-point NaN after
conversion. Predict `count()` and `mean()` before opening the
[client tests](../../../tests/dataframe_casts.rs). NaN is a present
floating-point value. Dropping NaNs and dropping nulls are separate
decisions.

```sh
cargo test --locked -p gds --test dataframe_casts --example dataframe_clock
```
