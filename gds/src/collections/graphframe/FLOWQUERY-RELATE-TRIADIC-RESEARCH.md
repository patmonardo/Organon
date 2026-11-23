# FlowQuery and Relate: first triadic graph case

Status: exploratory comparison, not an implementation or conformance claim.
Layer: Kernel. Target: conceptual validity and empirical adequacy; preserve
observable behavior, explain the planning grounds, and keep differences
between source semantics and our proposed Polars realization visible.

## Case

`ref/gql/TriadicSelection1.feature`, scenario 1, selects two directed hops
beginning with a `KNOWS` Link from an `A` node and returns the final node's
name. Its expected unordered results are `b2`, `b3`, `c11`, `c12`, `c21`,
`c22`, with no side effects.

The graph used for this experiment is the binary-tree-1 creation query supplied
in the conversation: 13 nodes, four Links from `a`, eight Links to `c` nodes,
and four Links between `b` nodes. The reference feature file names the graph
but does not itself contain its definition; this experiment did not independently
retrieve the official graph fixture.

## Observed executions

* FlowQuery's checked-in browser bundle at
  `ref/FlowQuery/flowquery-vscode/flowQueryEngine/flowquery.min.js` ran the
  supplied graph in `memorygraph` and returned all six expected names with
  `MATCH (a:A)-[:KNOWS]->(b)-[]->(c) RETURN c.name`. The same bundle rejected
  the fixture's `-->` shorthand with `Expected whitespace or comment`. The
  bundle was tested as-is; its correspondence to the current TypeScript source
  was not verified. No claim is made about current source support.
* The locally built Relate CLI executed the fixture's exact `-->` spelling
  against the same supplied graph and returned all six names. `EXPLAIN` showed
  `ProduceResults` over `Expand`, rendering the second Link as `-[]->`.
  The result order differed, which is allowed by the feature's `in any order`.

The experiment observed result values; it did not independently assert the
fixture's no-side-effects condition or exercise the complete TCK harness.
FlowQuery source revision: `11d8abb4cd0937e0eb8c2484bd2241daf7e1d606`.
Relate source revision: `064fae65f777698d62b8f082576eabe82c214d15`.

## Source paths to study

* FlowQuery `src/graph/pattern.ts`: alternating node/relationship chain and
  traversal. For eligible deferred provider-backed patterns, `_planReversal`
  can select the opposite endpoint based on scores and available estimates;
  this is a targeted plan, not evidence of a separate general logical planner.
* FlowQuery `src/parsing/operations/match.ts`: pattern execution, shared
  relationship uniqueness scope, optional matching and selected predicate
  pushdown. These are behavior and optimization concerns to inspect separately.
* Relate `relate/relate-front/src/lib.rs`: parse and lower into query IR;
  `relate/relate-planner/src/plan.rs`: bind, validate and rewrite a logical
  plan; `relate/relate/src/plan_node/mod.rs`: EXPLAIN/PROFILE tree. The tree
  is an observability surface, not the plan object used by ordinary execution.

## Questions for Organon

Start from Node, Link and Path, but do not equate FlowQuery's record-based
runtime with a Polars plan. Determine how the existing DataFrame-backed graph
and GraphStore API represent identities, labels, directed endpoints and
properties. A potential fixed-hop lowering can use joins, filters and projection;
it must preserve binding scope, Link uniqueness, multiplicity and null behavior.
Scenario 2's optional match and null test is a useful next case.

The BaseFrame/MetaFrame and GraphFrame/GraphStore ownership of any resulting
operation remains a design decision; this comparison adds no runtime or new
catalog authority. FlowQuery's MIT notice and Relate's Apache-2.0 notice must
be retained if source is incorporated or adapted.
