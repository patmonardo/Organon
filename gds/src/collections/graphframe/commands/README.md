# GraphFrame commands

[GraphFrame](../frame.rs) supplies eager methods alongside its existing lazy
plans. A Rust caller can create a frame, transform it and inspect both versions
without a server. The [Collections adapter](../../../applications/collections/graph/mod.rs)
resolves names and publishes completed frames. The [Form adapter](../../../applications/form/graphs.rs)
handles discovery and removal of named graphs.

## Use a frame directly

```rust
use gds::collections::graphframe::GraphFrame;
use gds::types::graph_store::DatabaseId;
use serde_json::json;

let links = GraphFrame::from_snapshot("links", &DatabaseId::new("demo"), &json!({
    "nodes": [10, 20], "nodeProperties": {"rank": [1, 2]},
    "relationships": [{"source": 10, "target": 20, "type": "LINK"}]
})).unwrap();
let (next, removed) = links.drop_node_properties(&["rank".into()], true).unwrap();
assert_eq!(removed, 1);
assert_eq!(next.stream_relationships(&[]).unwrap().len(), 1);
assert_eq!(links.stream_node_properties(&["rank".into()], &[], false).unwrap().len(), 2);
```

Streams respect selected relationship types. Whole-graph edits reject partial
views. [Tests](tests.rs) check that a successor leaves the source intact.

## Use the Agent client

The [Zod registry](../../../../../logic/src/schema/graphframe.ts) separates the
command from the user and database supplied by the [Logic client](../../../../../logic/src/absolute/core/gds-link.client.ts).
Keep the same server session for all calls.

```ts
import { createAbsoluteFormClient } from '@organon/logic';

const client = createAbsoluteFormClient(port, {
  user: { username: 'designer' }, databaseId: 'demo',
});
await client.graphFrame({
  op: 'graphPut', graphName: 'links',
  snapshot: { nodes: [10, 20], relationships: [{ source: 10, target: 20, type: 'LINK' }] },
});
const rows = import { createAbsoluteFormClient } from '@organon/logic';

const client = createAbsoluteFormClient(port, {
  user: { username: 'designer' }, databaseId: 'demo',
});
await client.graphFrame({ op: 'streamRelationships', graphName: 'links' });
const names = await client.graphCatalog({ op: 'listGraphs' });
```

| Owner | Wire operations | Behavior |
| --- | --- | --- |
| [Construction](snapshot.rs) | `graphPut` | Build a graph from a snapshot and publish it by name |
| [Projection](projection.rs) | `generateGraph`, `sampleGraph`, `subGraphProject`, `estimateNativeProject` | Create and publish a graph. Native projection publishes despite its inherited name. Subgraph projection uses seeded sampling and does not evaluate Cypher filters. |
| [Estimation](projection.rs) | `estimateCommonNeighbourAwareRandomWalk` | Estimate memory from node and relationship counts |
| [Streaming](stream.rs) | `streamRelationships`, `streamNodeProperties`, `streamRelationshipProperties`, `streamGraphProperty` | Return materialized rows |
| [Transformation](mutate.rs) | `dropNodeProperties`, `dropGraphProperty`, `dropRelationships` | Replace the named graph with the successor |
| [Label estimate](mutate.rs) | `mutateLabel` | Count all nodes after a basic filter check. Labels remain unchanged. |
| [Write counts](write.rs) | `writeNodeLabel`, `writeNodeProperties`, `writeRelationshipProperties`, `writeRelationships` | Report counts without sending data to an external database |
| [Form Catalog](../../../applications/form/graphs.rs) | `graphExists`, `listGraphs`, `graphMemoryUsage`, `dropGraph`, `dropGraphs` | Inspect or remove named graph resources |

The first 18 commands use `collections`. The five Form Catalog commands use
`form_eval`. Cypher projection and file or database export remain unsupported.
