import { expect, it, vi } from 'vitest';
import { GdsTsjsonRequestSchema, mockFormKernel, type KernelRunRequest } from '@organon/logic';
import lesson from '../../gds/fixtures/collections/shell/shell_oculus_gql.json';
import { inspectorReads } from '../examples/studio/app/api.generated';
import { StudioMonitor } from '../examples/studio/app/server/monitor';
import { studioApi } from '../examples/studio/app/server/plugin-api';
import { exampleGraph } from '../examples/studio/operation-graph';

const graphName = 'studio-inline';
const graph = { ...exampleGraph, relationshipTypes: ['CITES'] };
const rank = { graph, dampingFactor: 0.85, maxIterations: 20 };
const result = { nodeCount: 5, scores: [1, 1, 1, 1, 1], ranIterations: 20, didConverge: false };
const output = { graphName, algorithm: 'pagerank', mode: 'stream', configuration: {}, result };

it('holds the algorithm and its exact selected graph together for inspection and replay', async () => {
  const monitor = new StudioMonitor();
  const run = vi.fn(async () => ({ ok: true, output }));
  const api = studioApi({ monitor, kernel: { name: 'test', mode: 'live', run } });
  const reads = inspectorReads(api);
  for (const id of ['algorithms.pageRank', 'algorithms.degreeCentrality', 'algorithms.wcc', 'analytics.preview', 'analytics.query']) {
    expect(reads.has(id)).toBe(true);
  }
  monitor.control('pause');
  const pending = reads.get('algorithms.pageRank')!(rank);
  const [held] = monitor.state().calls;
  expect(held).toMatchObject({ status: 'held', model: 'gds.algorithms.pagerank' });
  const request = monitor.detail(held.key)!.run.request;
  expect(GdsTsjsonRequestSchema.parse(request.input)).toMatchObject({
    facade: 'algorithms', op: 'pagerank', mode: 'stream', graphName,
    config: { dampingFactor: 0.85, maxIterations: 20 },
  });
  expect(request.params?.snapshot).toEqual({
    nodes: graph.snapshot.nodes, relationships: graph.snapshot.relationships.filter(e => e.type === 'CITES'),
  });
  expect(run).not.toHaveBeenCalled();
  monitor.control('step');
  expect(await pending).toMatchObject({ ok: true, output, source: { port: 'test', mode: 'live' } });
  monitor.control('resume');
  expect(await monitor.control('replay', held.key)).toEqual({ ok: true, output });
  expect(run).toHaveBeenCalledOnce();
});

it('keeps dispatch and scope private and refuses mismatched node results', async () => {
  const run = vi.fn(async () => ({ ok: true, output: { ...output, result: { ...result, scores: [1] } } }));
  const api = studioApi({ kernel: { name: 'test', run } });
  for (const extra of [{ mode: 'mutate' }, { graphName }, { maxIterations: -1 }, { dampingFactor: 2 }]) {
    await expect(api.algorithms.pageRank.fromJson({ ...rank, ...extra })).rejects.toThrow();
  }
  await expect(api.analytics.query.fromJson({ graph, query: lesson.query, opInputs: {} })).rejects.toThrow();
  await expect(studioApi({ host: 'example.org' }).algorithms.wcc({ graph })).rejects.toThrow(/localhost/);
  expect(run).not.toHaveBeenCalled();
  await expect(api.algorithms.pageRank(rank)).rejects.toThrow(/per input node/);
});

const analysis = { graph: { snapshot: lesson.snapshot, relationshipTypes: [] }, query: lesson.query };
const preview = {
  ...lesson.preview, graph: { ...lesson.preview.graph, name: graphName },
  task: { ...lesson.preview.task, graphName },
};
function evaluation(linkedFormId: string, stage?: unknown) {
  return { graphName, proof: { programForm: {
    run_report: { linkedFormId, terminalDisposition: 'succeeded' },
    task_job_receipt: {
      jobId: 'job', succeeded: true, pipelineOutputs: [
        { component: 'analytics.gql', rows: lesson.receipt },
        ...(stage ? [{ component: 'analytics.sml', rows: stage }] : []),
      ],
    },
  } } };
}

it('checks the analytic plan before evaluation and preserves graph and projection evidence', async () => {
  const run = vi.fn(async ({ model, input, params }: KernelRunRequest) => {
    expect(params?.snapshot).toEqual(lesson.snapshot);
    expect(input).toMatchObject({
      graphName, program: { morph: { patterns: ['shell.analytics.gql', 'form.return'] } },
      opInputs: { 'analytics.gql': { query: lesson.query } },
    });
    return { ok: true, output: model.id === 'gds.form_eval.preview' ? preview : evaluation(preview.linkedFormId) };
  });
  const api = studioApi({ kernel: { name: 'test', mode: 'mock', run } });
  expect(await api.analytics.query(analysis)).toMatchObject({
    ok: true, source: { mode: 'mock' }, output: { preview, jobId: 'job', receipt: { result: lesson.receipt.result } },
  });
  expect(run.mock.calls.map(([request]) => request.model.id)).toEqual(['gds.form_eval.preview', 'gds.form_eval.evaluate']);
});

it('stops on a missing SML step, refused plan or changed evaluation', async () => {
  const evaluate = vi.fn(() => ({ ok: true, output: evaluation('changed') }));
  const api = studioApi({ kernel: mockFormKernel('test', { preview: { ok: true, output: preview }, evaluate }) });
  await expect(api.analytics.query({ ...analysis, unit: 'both' })).rejects.toThrow(/plan changed/);
  expect(evaluate).not.toHaveBeenCalled();
  await expect(api.analytics.query(analysis)).rejects.toThrow(/changed after preview/);
  const error = { code: 'INVALID_REQUEST', message: 'Invalid query' };
  const refused = studioApi({ kernel: mockFormKernel('test', { preview: { ok: false, error } }) });
  expect(await refused.analytics.query(analysis)).toMatchObject({ ok: false, error });
});

it('keeps an SML refusal alongside the admitted values and rejects misaligned rows', async () => {
  const plan = {
    ...preview, task: { ...preview.task, gdsl: {
      version: 1, componentCount: 2, components: [
        ...preview.task.gdsl.components,
        { index: 1, component: 'analytics.sml', intension: 'analytic', mode: 'stream', requires: [0] },
      ],
    } },
  };
  const refusals = [{ feature: 'bytes', reason: 'contradicts-essence', ground: 'Conflicting unit' }];
  const evaluate = (rowCount: number) => {
    const rows = {
      analysis: 'metaframe.sml.stage', input: 'baseframe.gql.matches', frame: 'MetaFrame',
      artifactIds: ['metaframe.sml.stage'], rowCount, facts: { mode: 'Fit', admitted: 1, refused: 1 },
      result: {
        order: ['chars', 'bytes'], admitted: ['chars'], refusals, links: [], truncated: false,
        columns: [{ name: 'chars', values: Array(rowCount).fill(1) }],
      },
    };
    const output = evaluation(plan.linkedFormId, rows);
    const kernel = mockFormKernel('test', { preview: { ok: true, output: plan }, evaluate: { ok: true, output } });
    return studioApi({ kernel }).analytics.query({ ...analysis, unit: 'both' });
  };
  expect(await evaluate(5)).toMatchObject({
    ok: true, output: { stage: { result: { admitted: ['chars'], refusals } } },
  });
  await expect(evaluate(4)).rejects.toThrow(/does not match the GQL rows/);
});
