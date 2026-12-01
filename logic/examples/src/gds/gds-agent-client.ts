/**
 * Example: the Agent's GDS client, end to end.
 *
 * `createAbsoluteFormClient` is the typed client an Agent uses. Here it runs on
 * a kernel session (`openKernelSession`, one long-lived TSJSON process) and
 * exercises every call it offers:
 * put a weighted graph, inspect the catalog, list the algorithms, run a
 * weighted shortest path, mutate PageRank scores into the graph and read them
 * back, then drop the graph.
 *
 * Run with `tsx src/gds/gds-agent-client.ts` (from logic/examples).
 */

/// <reference types="node" />

import { createAbsoluteFormClient } from '@absolute/core';

import { exampleSession, openKernelSession } from './_tsjson';

export async function agentClientDemo(): Promise<void> {
  const kernel = openKernelSession();
  const gds = createAbsoluteFormClient(kernel, exampleSession);
  const graphName = `agent-roads-${Date.now()}`;

  // 0 -1.0-> 1 -2.0-> 3,  0 -5.0-> 2 -1.0-> 3
  const put = await gds.graphStore.put(graphName, {
    nodes: [0, 1, 2, 3],
    relationships: [
      { type: 'ROAD', source: 0, target: 1, properties: { weight: 1.0 } },
      { type: 'ROAD', source: 1, target: 3, properties: { weight: 2.0 } },
      { type: 'ROAD', source: 0, target: 2, properties: { weight: 5.0 } },
      { type: 'ROAD', source: 2, target: 3, properties: { weight: 1.0 } },
    ],
  });
  console.log('put:', put);

  const exists = await gds.graphStoreCatalog.graphExists(graphName);
  const listed = await gds.graphStoreCatalog.listGraphs({ graphName });
  const memory = await gds.graphStoreCatalog.graphMemoryUsage(graphName);
  console.log('exists:', exists.exists, '| listed:', listed.entries, '| memory:', memory.memoryUsage);

  const relationships = await gds.graphStoreCatalog.streamRelationships(graphName);
  const weights = await gds.graphStoreCatalog.streamRelationshipProperties(graphName, {
    relationshipProperties: ['weight'],
  });
  console.log('relationships:', relationships.results.length, '| weights:', weights.results.map((row) => row.propertyValue));

  const algorithms = await gds.algorithms.list();
  console.log(`algorithms: ${algorithms.length}, e.g.`, algorithms.slice(0, 3));

  const path = await gds.algorithms.run({
    algorithm: 'dijkstra',
    mode: 'stream',
    graphName,
    config: { sourceNode: 0, targetNodes: [3], relationshipWeightProperty: 'weight' },
  });
  console.log('dijkstra configuration:', path.configuration);
  console.log('dijkstra result:', JSON.stringify(path.result));

  const ranked = await gds.algorithms.run({
    algorithm: 'pagerank',
    mode: 'mutate',
    graphName,
    config: { mutateProperty: 'rank', maxIterations: 20 },
  });
  const ranks = await gds.graphStoreCatalog.streamNodeProperties(graphName, {
    nodeProperties: [ranked.mutateProperty ?? 'rank'],
  });
  console.log('pagerank wrote', ranked.mutateProperty, ':', ranks.results.map((row) => row.propertyValue));

  try {
    await gds.algorithms.run({
      algorithm: 'pagerank',
      mode: 'stream',
      graphName,
      config: { max_iterations: 20 },
    });
  } catch (error) {
    console.log('a misspelled setting is refused:', (error as Error).message);
  }

  const dropped = await gds.graphStoreCatalog.dropGraph(graphName);
  console.log('dropped:', dropped.dropped.map((entry) => entry.name));
  kernel.close();
}

if (import.meta.url === `file://${process.argv[1]}`) {
  await agentClientDemo();
}
