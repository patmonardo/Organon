# BaseFrame — Node, Link and Path

**What appeared, by what computation, and along which Path can we realize it again?**

In [Dataset analytics](../../ORGANON/Oculus.md#23-baseframe), BaseFrame gives the
Dataset a field in which we can pose questions about identity, relation
and traversal. Polars supplies the tabular operations. BaseFrame preserves
those operations and gives them a role in answering a question about a
knowledge graph. This is the sense in which BaseFrame *sublates* the
Polars machinery.

Read [Exemplar 034](../../EXEMPLARS/dataset/034-baseframe-gql.md) alongside
this reference. Its question is whether two analyses of a word lead back
to the same occurrence. The answer depends on which identities survive a join.

## One triad, two readings

| Component | In a graph pattern | In a realized [BaseFrame](../../../src/collections/dataset/base_frame/base.rs) |
|---|---|---|
| [Node](../../../src/collections/dataset/node/component.rs) | A variable ranges over entities with identity, labels and properties. | A `GDSDataFrame` holds the appearance, the rows and columns that resulted. |
| [Link](../../../src/collections/dataset/link/component.rs) | A typed relationship connects endpoints in a direction and has its own identity. | A `GDSLazyFrame` holds a deferred computation. |
| [Path](../../../src/collections/dataset/path/component.rs) | A sequence of Node and Link patterns constrains a walk. | A `GDSPlan` retains a lowered plan that can be collected again. |

The distinction matters when reading code. A single result Node can hold
a table of thousands of matches or just one aggregate. Its Link can express
many joins. A [KnowledgeGraph](../../../src/collections/dataset/base_frame/kg.rs)
requires identities for its graph records. A projected result such as
`RETURN count(t)` can have a single numeric column. A walk through the
graph and the plan for computing a table of walks are different objects.

## Two ways to answer a graph question

The [typed graph DSL](../../../src/collections/dataset/dsl/functions/graph.rs)
expresses the GQL operations used here. The following account covers
fixed-hop matching over local tables. The
[Component review](../../../src/collections/dataset/base_frame/FLOWQUERY-COMPONENT-REVIEW.md)
records the scope of agreement with the live cursor and the additional
rules for graph sources.

| Question | Live Pattern | Analytical Statement |
|---|---|---|
| Which Nodes qualify? | Advance a cursor and check each candidate. | Lower identity, label and property constraints to filters. |
| Which Links qualify? | Bind endpoints, claim a Link and release it on backtracking. | Join on endpoint columns, respecting direction and graph identity. |
| How does a repeated Node variable constrain the walk? | Return to the previously bound Node. | Require agreement with the earlier binding, including its graph. |
| What can the caller inspect? | The current bindings after each successful `next_match()`. | A result table, its plan and optionally the witnesses for each row. |

The two routes must agree on the identities and multiplicities of their
answers where they implement the same pattern. Two matching row counts alone
cannot establish that agreement.

### From a Statement to Polars

1. The [Statement](../../../src/collections/dataset/base_frame/statement.rs)
   associates a query with its sources. The
   [Runner](../../../src/collections/dataset/base_frame/compute/runner.rs)
   resolves the inputs and bindings for the run.
2. [Pattern lowering](../../../src/collections/dataset/base_frame/gql_match.rs#L119)
   joins the current Node to a Link and the Link to its next Node for
   each hop. It checks repeated Node variables and excludes reuse of a Link.
   Filters, projections and grouped reductions can remain in the lazy query.
3. The Runner retains the public Link and derives a Path from it. On the
   collected route it executes the query and places the public result in
   the Node. When capture is enabled, the Runner separates hidden evidence
   columns from the result and keeps the provenance alongside the BaseFrame.

For example, after the [unigram query](../../../examples.old/dataset_bf_path_gql_surprisal.rs)
has bound `base`, inspect the plan that produced the four rows.

```rust
println!("{}", base.plan().explain(false)?);
println!("{}", base.plan().explain(true)?);
```

Use [GDSPlan::explain](../../../src/collections/dataframe/dsl_plan.rs#L88)
with `false` and `true` to compare the authored and optimized plans. Check
which columns reach the joins and where filters run. To establish a speedup,
measure execution on representative sources with the same result and evidence
requirements. Plan inspection alone cannot establish throughput.

### Where data becomes material

- `Runner::run()` collects the final table. With `with_provenance()`, the
  caller can trace individual cells and the inputs to an aggregate.
- `run_with_row_sink()` delivers the final projection in rows and retains
  the plan. Intermediate `LET` queries can still collect records. The Runner
  rejects runtime provenance capture on this route.
- `Path::from_graph(...)` starts with a Node scan. Adding a Pattern configures
  the cursor. Use `next_match()` to traverse it. Calling `collect()` on this
  Path still executes the scan.
- To replay a Statement's result, call `base.path().collect()` on its
  returned BaseFrame. Replay executes the retained query plan. The original
  write operations and the Runner's evidence capture belong to the original run.

## From Path to Plan

There are two legitimate starting points for further analysis.

| Intention | Kernel operation |
|---|---|
| Begin with the rows that already appeared. | `base.scan_appearance()` starts a fresh lazy scan. [BaseFrame::prepare_plan](../../../src/collections/dataset/base_frame/optimizer.rs) lowers a compatible MetaFrame Plan over that appearance and checks that optimization preserves the output schema. |
| Continue the computation through which those rows appeared. | [Plan::from_base](../../../src/collections/dataset/plan/component.rs#L156) carries the BaseFrame forward with its Path. Model admission and source checks still apply. |

This is where [Model, Feature and Plan](model-feature-plan.md) enter.
BaseFrame can establish which Token occurrences a query reached. A Model
can require one observation per occurrence, and a Feature can depend on
that choice. The Planner then needs to know whether a row represents a
Token, an analysis of that Token or a group of Tokens.

## What the Workbench should make visible

For a future BaseFrame inspector, start with a selected result cell. Let
the reader follow a count back to its contributing bindings, inspect the
Pattern that selected them, and compare the authored and optimized plans.
When the run omitted capture, show that evidence is unavailable. Replaying
a query is a new observation.

The Dataset's [analytical history](../../../src/collections/dataset/core/folder.rs)
records persisted stages in `.frame`. A retained Path, a saved stage and
the live Runner's cell provenance answer different questions. The Agent
and the human reader should be able to tell which of the three they have.
