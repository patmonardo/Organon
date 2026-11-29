# Graph row expressions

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
entry. Binding variables must not contain dots; `$args` is reserved. Property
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
Computed projections remain final operations; WITH-style rebinding is not yet
implemented. Each run binds current arguments; lowered plans remain inspectable,
replayable and serializable through the existing BaseFrame Path.

## Limits

Polars owns numeric types, null propagation, string/regex behavior and errors.
This does not emulate FQ's JS coercions, truthiness, UTF-16 string lengths or
host-object behavior. Well-typed scalar examples are compared to FQ without
claiming equivalence for those edge cases. Aggregates, windows, selectors,
row-changing operations, subqueries, pattern expressions, custom functions,
bare LET scalar expressions and automatic Cypher grouping are not implemented.
They require explicit query operations rather than scalar broadcasting.
The external text parser is unchanged; this extends the internal Rust DSL.

The local FQ `size` documentation mentions strings, but its implementation
currently requires an array. Native Polars character/byte counts are therefore
an extension here, not a verified port of a corresponding FQ string function.

Run `cargo run -p gds --example dataset_bf_path_gql_expressions`. Tests under
`gql_expression/tests.rs` exercise joined Node/Link expressions, arguments and
reruns, constant/empty-match cardinality, null/conditional handling, LOAD
records, scope/type/alias errors, plan replay and lowered-plan serialization.
