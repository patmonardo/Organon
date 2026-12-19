# What does a DataFrame know about its types?

**A schema states the ordered result types of a computation. To understand
the determination that produced a field, keep the expression and its
Plan. To judge whether it answers the intended question, keep evidence
that can distinguish rival expressions.**

This is a Kernel study of empirical adequacy and conceptual validity.
[Exemplar 042](../../EXEMPLARS/dataframe/042-type-judgment.md) tests the
distinction with two receipts.

## Where the types begin

RustScript starts with Polars' type vocabulary. [`GDSDataType`](../../../src/collections/dataframe/datatypes/mod.rs)
is an alias for Polars `DataType`. A Series of pairs can therefore carry
`Array(Int64, 2)` even when another Kernel vocabulary cannot express its
width. Three different questions have been called *parity*.

| Question | Where to look | A discriminating test |
|---|---|---|
| Can a Series carry this type? | Polars version and enabled features | Construct a typed empty Frame and inspect the dtype. |
| Can RustScript express this operation? | Client helpers and [binding comparison](../../../doc/POLARS-UPSTREAM-SYNC.md) | Build an Expr, resolve its type and compare execution with replay. |
| Can the catalog reconstruct the type? | [ValueType](../../../src/types/value_type.rs) and [catalog projection](../../../src/collections/catalog/schema.rs) | Translate the dtype through the catalog and compare both ends. |

These questions can receive different answers for the same column.
Polars 0.55.2 supplies fixed-width Arrays. Organon can compute a dot product
over them. The catalog currently projects that Array to `Unknown`.

## The Design and its three Components

```mermaid
flowchart LR
  subgraph D["DataFrame Design"]
    F["Frame<br/>Series · actual values"]
    L["LazyFrame<br/>Expr · proposed result"]
    P["Plan<br/>authored · resolved · optimized"]
    F -->|lazy| L
    L -->|prepare| P
    P -->|collect and check| F
  end
  F -->|observe| S["Ordered Schema"]
  L -->|resolve| S
  P -->|inspect each IR| S
  S -->|project types| C["Catalog · ValueType"]
```

Schema is a question we can ask at each Component. In Frame the answer
describes the materialized columns. In LazyFrame Polars derives the answer
from expressions and input types. A logical Plan retains the operations.
Its resolved and optimized intermediate representations expose schemas at
individual operations, including intermediate fields absent from the result.

| RustScript | What it tells us |
|---|---|
| `Schema::from_frame(&orders)` | Which fields exist in the Frame, in order |
| `Schema::from_lazy(&mut query)?` | Which fields the query would produce, without collecting its result rows |
| `schema.resolve(&dtype_of(col("receipt")).structure().field_dtype("seeded"))?` | Which type the named field has in that scope |
| `Schema::from_ir(prepared.optimized())` | Which output types survive optimization |
| `schema.to_frame()` | How much can be reconstructed with zero observations |

A type expression depends on a scope just as a value expression does.
Changing the name of a field can invalidate the former before any values
are read. A known `Null` dtype and an unresolved dtype have different roles.
`Schema::from_pairs(fields, true)` checks for unresolved types, including
those inside collections. A draft can admit them with `false`.

## What survives projection

`CollectionsSchema::project_types(&schema)` keeps a comparison for every
field. Its `reconstructed` value answers what the catalog can recover
using the logical tag and available time unit. This is a type comparison.
It never casts the data.

| Series dtype | Catalog tag | Recoverable dtype |
|---|---|---|
| `Int64` | `Long` | `Int64` |
| `List(Int64)` | `LongArray` | `List(Int64)` |
| `Array(Int64, 2)` | `Unknown` | None |
| `Struct{plain: Int64, seeded: Int64}` | `UntypedMap` | None |
| `Decimal(12, 2)` | `Decimal` | `Decimal(38, 0)` |
| `List(Struct{key: String, value: Int64})` | `LongMap` | Same storage shape |

The word *Array* in `LongArray` is easy to misread. It names the catalog's
variable-length list. The fixed width disappears if we substitute that
list for a pair. A missing reconstruction has a different consequence.
`CollectionsSchema::to_polars_schema()` omits fields it cannot reconstruct.
Inspect the projection before relying on that conversion for persistence.

The Map row shows the converse limit. A list with duplicate keys can have
exactly the expected dtype. [GQL property Maps](../../../src/collections/dataset/base_frame/FLOWQUERY-EXPRESSION-PARITY.md#property-maps)
check uniqueness and reject null keys when evaluating entries. The
catalog recognizes a shape. GQL supplies a condition on its inhabitants.

## What is left for a judgment?

In [DataFrame as Intuition](dataframe-intuition.md), the body already has
determinate form. Here even a zero-row Frame preserves the width of a
pair. It cannot tell us whether the first position means plain or seeded.
Giving the positions names makes the convention inspectable. Applying the
same mistaken convention twice can still produce agreement.

The operational discipline is to state the convention independently and
choose an observation on which the alternatives disagree. The Agent can
show that evidence alongside a prepared schema. A claim about the meaning
of the positions requires its own rationale. For Oculus the open question
is which such commitments a Model should express and how to justify them.
No logical judgment follows automatically from a successful Polars plan.
