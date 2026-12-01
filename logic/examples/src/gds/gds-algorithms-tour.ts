/**
 * Example: every algorithm the kernel offers, in every mode it offers.
 *
 * The tour asks the kernel which algorithms exist (`algorithms.list()`), so it
 * never goes stale: a new algorithm joins the tour by being cataloged. It puts
 * one small graph that carries what the algorithms read (relationship weights,
 * coordinates, scores, feature vectors, communities, a sanctioned flag), runs
 * each algorithm in each of its modes through the Agent's client, and prints
 * one line per run.
 *
 * Run with `tsx src/gds/gds-algorithms-tour.ts [algorithm]` (from logic/examples).
 */

/// <reference types="node" />

import { createAbsoluteFormClient } from '@absolute/core';

import { exampleSession, openKernelSession } from './_tsjson';

/** The graph: a small weighted road map with something for every algorithm. */
const SNAPSHOT = {
  nodes: [0, 1, 2, 3, 4, 5],
  relationships: [
    { type: 'ROAD', source: 0, target: 1, properties: { weight: 1.0 } },
    { type: 'ROAD', source: 1, target: 2, properties: { weight: 2.0 } },
    { type: 'ROAD', source: 2, target: 3, properties: { weight: 1.0 } },
    { type: 'ROAD', source: 0, target: 4, properties: { weight: 4.0 } },
    { type: 'ROAD', source: 4, target: 3, properties: { weight: 1.0 } },
    { type: 'ROAD', source: 3, target: 5, properties: { weight: 2.0 } },
    { type: 'ROAD', source: 1, target: 4, properties: { weight: 1.5 } },
  ],
  nodeProperties: {
    latitude: [37.78, 37.79, 37.8, 37.81, 37.785, 37.82],
    longitude: [-122.42, -122.41, -122.4, -122.39, -122.425, -122.38],
    score: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
    features: [
      [1.0, 0.0],
      [0.9, 0.1],
      [0.8, 0.2],
      [0.1, 0.9],
      [0.0, 1.0],
      [0.2, 0.8],
    ],
    community: [0, 0, 0, 1, 1, 1],
    sanctioned: [1, 0, 0, 0, 0, 0],
  },
};

/** The settings an algorithm cannot run without on this graph. */
const REQUIRED: Record<string, Record<string, unknown>> = {
  astar: { sourceNode: 0, targetNode: 3, latitudeProperty: 'latitude', longitudeProperty: 'longitude' },
  bellman_ford: { sourceNode: 0 },
  delta_stepping: { sourceNode: 0 },
  dijkstra: { sourceNode: 0, targetNodes: [3] },
  yens: { sourceNode: 0, targetNode: 3 },
  spanning_tree: { sourceNode: 0 },
  kspanningtree: { sourceNode: 0, k: 3 },
  steiner_tree: { sourceNode: 0, targetNodes: [3, 5] },
  conductance: { communityProperty: 'community' },
  modularity: { communityProperty: 'community' },
  indirect_exposure: { sanctionedProperty: 'sanctioned' },
  kmeans: { nodeProperty: 'features', k: 2 },
  knn: { nodeProperty: 'features', topK: 2 },
  filteredknn: { nodeProperty: 'features', topK: 2 },
  scale_properties: { nodeProperties: ['score'] },
  hashgnn: { generateFeatures: { dimension: 8, densityLevel: 2 } },
  to_undirected: { relationshipType: 'ROAD', mutateRelationshipType: 'ROAD_BOTH', mutateGraphName: 'tour-undirected' },
  collapse_path: { pathTemplates: [['ROAD', 'ROAD']] },
};

/** A short account of a result: its keys, and the length of any list. */
function summarize(result: unknown): string {
  if (!result || typeof result !== 'object') return String(result);
  return Object.entries(result as Record<string, unknown>)
    .slice(0, 4)
    .map(([key, value]) => (Array.isArray(value) ? `${key}[${value.length}]` : key))
    .join(', ');
}

export async function algorithmsTour(only?: string): Promise<void> {
  const kernel = openKernelSession();
  const gds = createAbsoluteFormClient(kernel, exampleSession);
  const graphName = `tour-${Date.now()}`;
  await gds.graphStore.put(graphName, SNAPSHOT);

  const algorithms = (await gds.algorithms.list()).filter(
    (algorithm) => !only || algorithm.name === only,
  );
  let failures = 0;
  for (const algorithm of algorithms) {
    for (const mode of algorithm.modes) {
      const config = { ...REQUIRED[algorithm.name] };
      if (mode === 'mutate') config.mutateProperty = `${algorithm.name}_out`;
      try {
        const run = await gds.algorithms.run({ algorithm: algorithm.name, mode, graphName, config });
        console.log(`ok    ${algorithm.name.padEnd(26)} ${mode.padEnd(7)} ${summarize(run.result)}`);
      } catch (error) {
        failures += 1;
        console.log(`FAIL  ${algorithm.name.padEnd(26)} ${mode.padEnd(7)} ${(error as Error).message.slice(0, 140)}`);
      }
    }
  }
  console.log(`\n${algorithms.length} algorithms, ${failures} failed run(s).`);
  kernel.close();
}

if (import.meta.url === `file://${process.argv[1]}`) {
  await algorithmsTour(process.argv[2]);
}
