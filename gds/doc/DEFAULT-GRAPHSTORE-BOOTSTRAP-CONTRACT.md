# DefaultGraphStore Bootstrap Contract

## Status

`DefaultGraphStore` is the in-memory graph store for GDS algorithms and
procedures. Its relationship topology uses compressed sparse rows. The store
holds graph, node, and relationship properties through the existing Types API.

Layer: Kernel.

Target: empirical adequacy during algorithm development.

## Supported Contract

- Algorithms may share immutable snapshots through `Arc<DefaultGraphStore>`.
- Catalog property updates shallow-clone the current snapshot, apply the update,
  and atomically replace the catalog entry.
- Existing readers continue to observe their prior snapshot. New readers observe
  the replacement snapshot.
- Snapshot forks share `Arc`-backed ID maps, relationship topologies, and property
  values. Metadata maps, sets, and vectors are copied.
- Structural derivations may allocate new ID maps, topology, and projected property
  values. Their cost must remain explicit in the operation that requests them.
- Mutation metadata must report effects visible in the resulting catalog snapshot.

## Non-Goals

- Persistent graph mutations, transactions, crash recovery, and durable concurrent writes.
- Production memory accounting or HugeGraphStore-scale storage.
- Global NodeId type migration.

Operational code must not rely on `Arc::get_mut` for catalog mutation. Unique `Arc`
ownership is an incidental condition that normal readers invalidate.

## Node Identifier Discipline

- `OriginalNodeId(i64)` is the numeric identity supplied to the GDS store.
  `IdMap` converts between original and mapped IDs.
- `MappedNodeId(u64)` is the dense integer ID inside one graph. Use it for
  algorithm inputs, traversal state, and results. Convert to `usize` with a
  checked conversion when indexing storage. Use `RelationshipIndex` for edges.
- Dataset Node IDs are strings. `GraphSources` assigns numeric IDs to one
  projection and keeps the mapping to Dataset IDs for decoding results.
- BFS and Dijkstra accept typed source and target IDs and expose
  `stream_mapped()`. Their existing `stream()` rows contain raw mapped IDs.
- Node prediction Pipeline stream rows expose original IDs. Their builders
  map prediction IDs back through the graph before emitting rows.

## Persistence Boundary

`GraphStoreLoader` can load topology from Polars frames or verified Parquet
snapshots. Dataset `GraphSources` uses the same store constructor for its Node
and Link views. Mutations on the in-memory graph do not write back to the input
frames.

## Invariants

- **Empirical adequacy:** algorithm effects are directly testable in the latest
  catalog snapshot.
- **Reflexive consistency:** the loader records the source snapshot and catalog
  readers retain the graph version they acquired.
- **Dialectical mediation:** Dataset supplies the source graph and the store
  provides the graph view used by GDS procedures.
