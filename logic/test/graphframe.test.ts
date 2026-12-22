import { expect, it } from 'vitest';
import {
  createAbsoluteFormClient, GdsApplicationCallSchema, GraphFrameCommands,
  FormGraphCommands, type KernelRunRequest,
} from '../src';

const scope = { user: { username: 'designer' }, databaseId: 'demo' };

it('registers GraphFrame commands separately from Form catalog operations', () => {
  for (const group of [GraphFrameCommands, FormGraphCommands]) {
    for (const [name, schema] of Object.entries(group)) expect(schema.shape.op.value).toBe(name);
  }
  const valid = (facade: string, op: string) => GdsApplicationCallSchema.safeParse({
    ...scope, facade, op, graphName: 'links', nodeProperties: ['rank'],
  }).success;
  expect(valid('collections', 'streamNodeProperties')).toBe(true);
  expect(valid('form_eval', 'streamNodeProperties')).toBe(false);
  expect(valid('form_eval', 'dropGraph')).toBe(true);
  expect(valid('collections', 'dropGraph')).toBe(false);
  expect(valid('graph_store_catalog', 'dropGraph')).toBe(true);
});

it('keeps scope with the Agent and submits validated commands to the Kernel port', async () => {
  const requests: KernelRunRequest[] = [];
  const client = createAbsoluteFormClient({
    name: 'fixture', async run(request) {
      requests.push(request);
      return { ok: true, output: { graphName: 'links', exists: true } };
    },
  }, scope);
  const command = { op: 'sampleGraph' as const, graphName: 'links', samplingConfig: { sampleRatio: 0.5 } };
  await client.graphFrame({ ...command, ...{ user: { username: 'other' } } });
  await client.graphStoreCatalog.graphExists('links');
  expect(requests[0]).toMatchObject({
    model: { id: 'gds.collections.sampleGraph' }, input: { ...scope, ...command },
  });
  expect(requests[1].model.id).toBe('gds.form_eval.graphExists');
  expect(() => client.graphFrame({ ...command, samplingConfig: { sampleRatio: 2 } })).toThrow();
  expect(requests).toHaveLength(2);
});
