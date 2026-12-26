import { expect, it, vi } from 'vitest';
import { type KernelRunRequest } from '@organon/logic';
import { inspectorReads } from '../examples/studio/app/api.generated';
import { studioApi } from '../examples/studio/app/server/plugin-api';
import { automationOperations } from '../examples/studio/automation';

const task = automationOperations.generate.example;

it('generates a workflow from the task without dispatching or trusting arbitrary calls', async () => {
  const run = vi.fn(async () => ({ ok: false, error: { message: 'Unexpected dispatch' } }));
  const api = studioApi({ kernel: { name: 'test', run } });
  const reads = inspectorReads(api);
  expect(reads.has('automation.run')).toBe(true);
  const plan = await api.automation.generate(task);
  expect(await reads.get('automation.generate')!(task)).toEqual(plan);
  expect(plan.steps).toEqual([
    { method: 'algorithms.degreeCentrality', orientation: 'reverse' },
    { method: 'analytics.query', query: 'MATCH (a)-->(b) RETURN b.id' },
    { method: 'dataframe.compile' },
  ]);
  const [degree, query, frame] = plan.steps;
  for (const steps of [
    [degree, { ...query, query: 'MATCH (a)-->(b) RETURN a.id' }, frame],
    [degree, query, { method: 'suppliers.remove' }],
    [degree, query, { ...frame, script: 'arbitrary' }],
    [{ ...degree, orientation: 'natural' }, query, frame],
  ]) {
    await expect(api.automation.run.fromJson({ ...plan, steps })).rejects.toThrow();
  }
  expect(run).not.toHaveBeenCalled();
});

it('chooses a complete evidence source after the GF selection and respects an explicit stream', async () => {
  const api = studioApi();
  const edge = { source: 42, target: 7, type: 'A' };
  const snapshot = {
    nodes: [42, 7, 3], relationships: [...Array(100).fill(edge), { ...edge, type: 'B' }],
  };
  const propose = (relationshipTypes: string[]) => api.automation.generate({
    ...task, direction: 'outgoing', graph: { snapshot, relationshipTypes },
  });
  const small = await propose(['A']);
  expect(small.steps[0].orientation).toBe('natural');
  expect(small.steps[1]).toEqual({ method: 'analytics.query', query: 'MATCH (a)-->(b) RETURN a.id' });
  const large = await propose(['*']);
  expect(large.steps[1]).toEqual({ method: 'graphframe.collect', field: 'sourceNodeId' });
  expect(large.reason).toContain('100');
  const forced = await api.automation.generate({ ...task, evidence: 'relationships' });
  expect(forced.steps[1]).toEqual({ method: 'graphframe.collect', field: 'targetNodeId' });
});

it('composes live Plugin bindings, retains disagreements and compiles a reusable typed frame', async () => {
  const edge = { source: 42, target: 7, type: 'A' };
  const graph = { snapshot: { nodes: [42, 7, 3], relationships: [edge, edge] }, relationshipTypes: [] };
  const run = vi.fn(async ({ model }: KernelRunRequest) => {
    if (model.id === 'gds.algorithms.degree_centrality') return { ok: true, output: {
      algorithm: 'degree_centrality', mode: 'stream', graphName: 'studio-inline', configuration: {},
      result: { nodeCount: 3, centralities: [0, 1, 0] },
    } };
    const row = { sourceNodeId: 42, targetNodeId: 7, relationshipType: 'A' };
    return { ok: true, output: { nodeCount: 3, rows: [row, row] } };
  });
  const api = studioApi({ kernel: { name: 'test', mode: 'mock', run } });
  const plan = await api.automation.generate({ ...task, graph, evidence: 'relationships' });
  const answer = await api.automation.run(plan);
  expect(run.mock.calls.map(([call]) => call.model.id)).toEqual([
    'gds.algorithms.degree_centrality', 'gds.collections.graphframe.collect',
  ]);
  expect(run.mock.calls[0][0].params?.snapshot).toEqual(graph.snapshot);
  expect(run.mock.calls[1][0].input).toMatchObject({ program: graph });
  if (!answer.ok) throw new Error('Expected a comparison');
  expect(answer.differences).toBe(1);
  expect(answer.frame.columns.map(c => c.values)).toEqual([[42, 7, 3], [0, 1, 0], [0, 2, 0], [true, false, true]]);
  expect(await api.dataframe.compile({ script: answer.script })).toEqual(answer.frame);
});

it('stops at a refused operation and names the failed step', async () => {
  const run = vi.fn(async () => ({ ok: false, error: { message: 'Canceled' } }));
  const api = studioApi({ kernel: { name: 'test', run } });
  const plan = await api.automation.generate(task);
  expect(await api.automation.run(plan)).toEqual({
    ok: false, method: 'algorithms.degreeCentrality', error: { message: 'Canceled' },
  });
  expect(run).toHaveBeenCalledOnce();
});
