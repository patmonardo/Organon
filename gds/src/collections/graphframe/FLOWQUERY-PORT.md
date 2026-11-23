# FlowQuery port into the Kernel

Layer: Kernel. Target: conceptual validity and empirical adequacy. The port
must preserve observable query behavior, explain the relation between source
operations and Kernel plans, and reconcile differences in representation
explicitly rather than hiding them in a lowering.

Source: [Microsoft FlowQuery](https://github.com/microsoft/FlowQuery), revision
`11d8abb4cd0937e0eb8c2484bd2241daf7e1d606`, MIT license. This document maps
source responsibilities; it does not claim that they have been ported. The
local reference is `ref/FlowQuery/`. It is ignored by the Organon checkout.

## First source slice

The openCypher `TriadicSelection1` fixture calls for a property graph with
node identity, zero or more labels, properties, and directed relationships
with their own identity, type, endpoints, and properties. It also calls for
query bindings and observable results. In FlowQuery, begin with:

| Source | Responsibility to study |
| --- | --- |
| `src/graph/graph_records.ts` | Entity identity, graph namespace, labels, endpoints and user properties. |
| `src/graph/memory_graph_store.ts` | Stored graph records, endpoint references, adjacency and write behavior. |
| `src/parsing/operations/write.ts` | `CREATE` and other graph writes, including variable references. |
| `src/graph/pattern.ts`, `patterns.ts`, `hops.ts` | Graph pattern and traversal representation. |
| `src/parsing/operations/match.ts`, `where.ts`, `with.ts`, `return.ts` | Matching, filtering and projection. |
| `src/compute/runner.ts`, `flowquery.ts`, `provenance.ts` | Query execution, results and provenance. |

Use Organon's Link terminology internally for Cypher's relationship, while
preserving its identity, type, direction, endpoints and properties. Study
the graph cache and resolver alongside Polars' existing planning machinery;
their cache scope and invalidation are questions to verify, not equivalences.

FlowQuery distinguishes an entity's identity from a user property named `id`;
it also associates identities with graph namespaces. These distinctions must
not disappear merely because a DataFrame uses an `id` column.

## Existing Kernel authorities

* `dataset/base_frame/kg.rs` defines a DataFrame-backed `KnowledgeGraph` with
  unique string node and link identities and checked directed endpoints. Its
  ordinary property columns are retained; it does not yet declare the full
  FlowQuery graph record contract.
* `graphframe/frame.rs` defines a GraphStore-backed `GraphFrame`, distinct from
  the DataFrame-backed KnowledgeGraph. Do not assume the two are interchangeable.
* `dataset/base_frame/optimizer.rs` prepares existing tabular MetaFrame Plans
  and exposes Polars IR; it does not yet lower graph patterns or writes.

## First behavioral target

Use the fixture graph and scenarios in `ref/gql/TriadicSelection1.feature`.
First represent its nodes and relationships, then execute scenario 1's two-hop
match and projection. Follow with scenario 2's optional match and null filter.
Preserve result multiplicity, relationship identity, direction, labels and
types, and the absence of side effects. Compare against the fixture rather
than treating a syntactically similar plan as proof of equivalent behavior.

FlowQuery includes extensions beyond openCypher. Porting its implementation
must distinguish those extensions from the chosen openCypher behavior. Retain
the upstream MIT copyright and permission notice wherever source code is
translated or otherwise incorporated.
