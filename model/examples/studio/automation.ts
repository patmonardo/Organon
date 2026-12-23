import { z } from 'zod';
import type { Idea } from '../../src/sdsl/idea';
import { gqlProjectionLimit } from '../../src/sdsl/analytics-gql';
import { Program as Graph } from '../../src/sdsl/graphframe';
import { Program as Frame } from '../../src/sdsl/dataframe/schema';
import { inspectorRead } from '../../src/sdsl/plugin-api';
import { exampleGraph, selectedGraph } from './operation-graph';
import { algorithmsOperations } from './algorithms';
import { analyticsOperations } from './analytics';

export const automation = {
  kind: 'specialized',
  section: 'Operations',
  id: 'automation',
  controller: 'AutomationController',
  name: 'Automation',
  route: '/automation',
} satisfies Idea['components'][number];

export const Task = z.strictObject({
  graph: Graph,
  direction: z.enum(['incoming', 'outgoing']),
  evidence: z.enum(['auto', 'relationships']),
});
export type Task = z.infer<typeof Task>;

// A workflow binds the same GF program to two independent observations.
// Only the final step consumes their results. No executable source crosses the wire.
const steps = z.tuple([
  z.strictObject({
    method: z.literal('algorithms.degreeCentrality'),
    orientation: algorithmsOperations.degreeCentrality.request.shape.orientation.exclude(['undirected']),
  }),
  z.discriminatedUnion('method', [
    z.strictObject({ method: z.literal('analytics.query'), query: analyticsOperations.query.request.shape.query }),
    z.strictObject({ method: z.literal('graphframe.collect'), field: z.enum(['sourceNodeId', 'targetNodeId']) }),
  ]),
  z.strictObject({ method: z.literal('dataframe.compile') }),
]);

export function generateAutomation(task: Task) {
  const incoming = task.direction === 'incoming';
  const count = selectedGraph(task.graph).relationships.length;
  const stream = task.evidence === 'relationships' || count > gqlProjectionLimit;
  const reason = task.evidence === 'relationships' ? 'You selected the full GraphFrame stream.'
    : stream ? `GQL returns at most ${gqlProjectionLimit} values. Use the full stream for all ${count} links.`
    : `The selection fits within the GQL limit of ${gqlProjectionLimit} values. Read one endpoint per link.`;
  return {
    task, reason,
    steps: steps.parse([
      { method: 'algorithms.degreeCentrality', orientation: incoming ? 'reverse' : 'natural' },
      stream
        ? { method: 'graphframe.collect', field: incoming ? 'targetNodeId' : 'sourceNodeId' }
        : { method: 'analytics.query', query: 'MATCH (a)-->(b) RETURN ' + (incoming ? 'b.id' : 'a.id') },
      { method: 'dataframe.compile' },
    ]),
  };
}

// Validate the selected methods and their arguments together, including on
// a pasted TSJSON plan. A changed task needs a fresh derivation.
export const Plan = z.strictObject({ task: Task, reason: z.string(), steps }).refine(plan => {
  const expected = generateAutomation(plan.task);
  return plan.reason === expected.reason && JSON.stringify(plan.steps) === JSON.stringify(expected.steps);
}, 'Regenerate the plan for this graph, direction and evidence source.');
export type Plan = z.infer<typeof Plan>;

const source = algorithmsOperations.degreeCentrality.response.options[0].shape.source;
const report = z.discriminatedUnion('ok', [
  z.object({
    ok: z.literal(true), degreeSource: source, evidenceSource: source, jobId: z.string().optional(),
    differences: z.int().nonnegative(), script: z.string(), frame: Frame,
  }),
  z.object({ ok: z.literal(false), method: z.string(), error: z.object({ message: z.string() }) }),
]);

const example: Task = { graph: exampleGraph, direction: 'incoming', evidence: 'auto' };
export const automationGenerator = inspectorRead('Studio', 'Generate a degree check from a GraphFrame and a direction.',
  Task, Plan, example);
export const automationOperations = {
  run: inspectorRead('Studio', 'Compare degree with observed link counts and compile the comparison as a DataFrame.',
    Plan, report, generateAutomation(example)),
};
