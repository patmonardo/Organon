import { z } from 'zod';
import type { Idea } from '../../src/sdsl/idea';
import { Program } from '../../src/sdsl/graphframe';
import { agentResult, inspectorRead } from '../../src/sdsl/plugin-api';
import { exampleGraph as graph } from './operation-graph';

export const algorithms = {
  kind: 'specialized',
  section: 'Operations',
  id: 'algorithms',
  controller: 'AlgorithmsController',
  name: 'Algorithms',
  route: '/algorithms',
} satisfies Idea['components'][number];

const input = z.strictObject({ graph: Program });
const reply = z.object({
  graphName: z.literal('studio-inline'), mode: z.literal('stream'),
  configuration: z.record(z.string(), z.json()),
});
const result = z.object({ nodeCount: z.int().positive() });
export const algorithmResults = {
  pageRank: reply.extend({ algorithm: z.literal('pagerank'), result: result.extend({
    scores: z.array(z.number()), ranIterations: z.int().nonnegative(), didConverge: z.boolean(),
  }) }),
  degreeCentrality: reply.extend({ algorithm: z.literal('degree_centrality'), result: result.extend({
    centralities: z.array(z.number()),
  }) }),
  wcc: reply.extend({ algorithm: z.literal('wcc'), result: result.extend({
    components: z.array(z.int()), componentCount: z.int().positive(),
  }) }),
};

export const algorithmsOperations = {
  pageRank: inspectorRead('Kernel', 'Score nodes by PageRank and inspect convergence.',
    input.extend({ maxIterations: z.int().min(1).max(1000), dampingFactor: z.number().gt(0).lt(1) }),
    agentResult(algorithmResults.pageRank), { graph, maxIterations: 20, dampingFactor: 0.85 }),
  degreeCentrality: inspectorRead('Kernel', 'Measure degree in the chosen direction.',
    input.extend({ orientation: z.enum(['natural', 'reverse', 'undirected']) }),
    agentResult(algorithmResults.degreeCentrality), { graph, orientation: 'natural' }),
  wcc: inspectorRead('Kernel', 'Find weakly connected components, including isolated nodes.',
    input, agentResult(algorithmResults.wcc), { graph }),
};
