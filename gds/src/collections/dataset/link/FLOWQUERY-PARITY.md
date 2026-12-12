# FlowQuery Relationship → Organon Link

Layer: Kernel. Target: conceptual validity and empirical adequacy. The source
mapping and explicit gaps preserve reflexive consistency and dialectical
mediation: tests support the implemented behaviors, not a full parity claim.

Read these files alongside their FlowQuery sources:

| FlowQuery source | Organon destination |
| --- | --- |
| `src/graph/relationship.ts` | `component.rs`: configuration, current binding, candidate selection, explicit match push/pop |
| `src/graph/relationship_data.ts` and endpoint lookup in `data.ts` | `data.rs`: endpoint indexes, independent hop cursors, reset, current record, properties |
| `src/graph/relationship_reference.ts` | `reference.rs`: reuse another Link's live hop record |
| `src/graph/relationship_match_collector.ts` | `match_collector.rs`: match stack, single/multiple values, start/end bindings, cycle detection |
| `RelationshipScope` in `relationship.ts` | `scope.rs` and Component claim/release: shared MATCH uniqueness scope |
| `src/graph/hops.ts` | `hops.rs`: min/max configuration, including the `-1` unbounded marker |
| TS record storage and primitive comparisons | `object.rs`: LinkObject, LinkRecord and Polars operations |

`Relationship` is named **Link** here. TS `left_id`, `right_id`, `_type` map
to our `source`, `target`, `kind` columns. Rightward traversal is Outgoing;
leftward traversal is Incoming. `_graph`, `_leftGraph`, `_rightGraph` retain
their FlowQuery meanings. Traversal never reverses stored endpoints.

For each row, [Link](object.rs) uses a string `_type` when present and
falls back to `kind` when it is null or absent. Type selection leaves the
stored `kind` available for projection. The [mixed type test](../base_frame/virtual_tests.rs)
covers `of_types`, provider scans, endpoint expansion and Statement MATCH.

The Component retains its existing deferred BaseFrame stage (`GDSLazyFrame`).
LinkObject owns materialized records, identity/endpoint indexes and Polars
selection/evaluation. `find` materializes the stage once on first use unless
LinkData was supplied explicitly. This is an in-memory cursor, not a provider
or a second graph database. Link persistence still stores the deferred plan;
query configuration, bindings, frames, scope and cursor state are transient.

A graph Link's property table backs an ordered `LinkColumn`. Each
`LinkValue` exposes an identity, directed endpoints, and properties.
`Link::collect_column` reads that vector from a graph computation or from
the candidates already loaded for MATCH. The standalone Link Driver saves
the deferred computation in `computation` and a materialized Link column in
`properties` when one is attached. Managed Path Frames can also save a
materialized Link column with a Pattern.

## Implemented boundary

Component getters/setters mirror identifier, type(s), graph, properties,
hops, source, target and direction. It supports `current_record`, frame
binding/clearing, property/namespace/type checks, match push/pop, end-node
binding, explicit value override and shared AST value access. Source/target
Nodes are owned Component values with mutable access; shared AST tree wiring
is still pending.

`find(id, hop, origin)` advances candidate rows using an endpoint cursor,
applies constraints and binds one candidate. Repeated calls advance; call
`reset` to start over. It does **not** execute FQ's recursive async generator.
The Path Pattern driver now resumes target-Node candidates and performs
claim/release across fixed hops and variable hop ranges. A zero-hop match in
a range binds the Link to null. The minimum controls when property checks
begin. Graph, type and uniqueness checks also apply to earlier Links, which
remain in the Path evidence. General AST continuation remains pending.
Explicit claim/release and match-stack operations are available as well.

LinkReference reads the referenced Link's current record at the requested
hop without scanning data. As in the current FQ source, it checks endpoint
origin but does not compare the passed node ID. Its target continuation is
also pending. It composes a base Link and uses Rc/RefCell for the live
reference, as NodeReference does; this query-local wrapper is not persisted.

## Remaining parity gaps

- Identity-free definition rows and their whole-row uniqueness keys. Current
  cursor input requires non-null string `id`, `source`, `target`; duplicate
  IDs are allowed there. KnowledgeGraph construction still requires unique IDs.
- Exact separation of graph user properties from metadata, including reserved
  property names, graph/virtual-source annotations and flat result formatting.
- Live Path traversal uses [provider expansion and prefetch](../base_frame/FLOWQUERY-SOURCE-PARITY.md#variable-length-provider-reads).
  Streaming individual pages through the cursor remains open.
- Write-clause `createdRecord` behavior and full expression evaluation through
  the AST. Current constraints use the same primitive Polars equality policy
  as Node; JS object identity semantics are not implemented.

Scope keys cover namespace, actual type and string identity. Registering
multiple Links or a multi-hop Link enables uniqueness checks, following FQ.
[Fixed-hop MATCH](../base_frame/gql_match.rs) checks the same fields within
a chain. A Link’s own graph determines its identity. Its `_leftGraph` and
`_rightGraph` overrides determine where to find its stored endpoints.
The match collector keeps row provenance and scalar/array binding shape in
Rust types rather than constructing JS records.

Upstream MIT attribution is retained in `../node/FLOWQUERY-LICENSE`.
