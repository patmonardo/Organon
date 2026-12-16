import { describe, expect, it } from 'vitest';
import { AlgorithmModel } from '@model/algorithms';
import { exampleForm } from '@model/forms';
import { compileRequest, requestSchema, type Catalog, type WorkRequest } from '@data/schema/algorithms';
import recording from '@data/algorithm-examples.json';

const catalog: Catalog = {
  algorithms: [
    { name: 'pagerank', modes: ['stream', 'mutate'] },
    { name: 'wcc', modes: ['stream'] },
  ],
  graphs: [{ name: 'contact-referrals', nodeCount: 5, relationshipCount: 5 }],
};
const direct: WorkRequest = {
  graph: 'contact-referrals', action: 'direct',
  steps: [{ name: 'pagerank', mode: 'stream', settings: '{"maxIterations":50}' }],
};
const pipeline: WorkRequest = {
  graph: null, action: 'preview', steps: [
    { name: 'pagerank', mode: 'mutate', settings: '{"mutateProperty":"rank"}' },
    { name: 'wcc', mode: 'stream', settings: '{}' },
  ],
};

function mockModel(responses: Record<string, unknown> = {}) {
  const results: Record<string, unknown> = {
    list: catalog.algorithms, listGraphs: { entries: catalog.graphs },
    graphExists: { exists: false }, put: {}, pagerank: recording.direct,
    preview: recording.preview,
    evaluate: { proof: { programForm: {
      run_report: recording.pipeline.report, task_job_receipt: recording.pipeline.job,
    } } },
    ...responses,
  };
  const calls: Record<string, unknown>[] = [];
  const model = new AlgorithmModel({ name: 'test', async run({input}) {
    const call = input as Record<string, unknown>;
    calls.push(call);
    return { ok: true, output: results[String(call.op)] };
  } });
  return { model, calls };
}

describe('Algorithm workbench', () => {
  it('runs Direct Compute on a catalog graph without a Form or a write', async () => {
    const { model, calls } = mockModel();
    const result = await model.execute(direct);
    expect(result.kind).toBe('direct');
    expect(calls.map(c => c.op)).toEqual(['list', 'listGraphs', 'pagerank']);
    expect(calls[2]).toMatchObject({
      facade: 'algorithms', mode: 'stream', graphName: direct.graph, config: { maxIterations: 50 },
    });
  });

  it('seeds only the sample database and previews a graph without evaluating it', async () => {
    const { model, calls } = mockModel();
    await model.execute(pipeline);
    expect(calls.map(c => c.op)).toEqual(['list', 'listGraphs', 'graphExists', 'put', 'preview']);
    expect(calls[3]).toMatchObject({ databaseId: 'algorithm-sample', facade: 'graph_store' });
    expect(calls[4]).toMatchObject({
      facade: 'form_eval', program: { morph: { patterns: ['algo.pagerank', 'algo.wcc', 'form.return'] } },
      opInputs: { pagerank: { mutateProperty: 'rank', mode: 'mutate' }, wcc: { mode: 'stream' } },
    });
    expect(calls[4]).not.toHaveProperty('outputGraphName');
  });

  it('checks compilation again and retains both the job and Form judgment', async () => {
    const { model, calls } = mockModel({ graphExists: { exists: true } });
    const result = await model.execute({ ...pipeline, action: 'evaluate' });
    expect(calls.map(c => c.op)).toEqual(['list', 'listGraphs', 'graphExists', 'preview', 'evaluate']);
    expect(result).toMatchObject({ kind: 'evaluate', pipeline: {
      job: { state: 'succeeded' }, report: { returnJudgment: { satisfied: true } },
    } });
  });

  it('carries validated Form IR through a pipeline without exposing the host envelope', async () => {
    const { contract, linked_form, operation_receipts } = exampleForm;
    const { model } = mockModel({ evaluate: { proof: { programForm: {
      contract, linked_form, operation_receipts, apply: { owner: 'private-session' },
      run_report: recording.pipeline.report, task_job_receipt: recording.pipeline.job,
    } } } });
    const result = await model.execute({ ...pipeline, action: 'evaluate' });
    expect(result.kind === 'evaluate' && result.pipeline.ir).toEqual({ contract, linked_form, operation_receipts });
  });

  it('rejects a changed component plan before execution', async () => {
    const { model, calls } = mockModel({ preview: { ...recording.preview, task: null } });
    await expect(model.execute({ ...pipeline, action: 'evaluate' })).rejects.toThrow(/plan/);
    expect(calls.some(c => c.op === 'evaluate')).toBe(false);
  });

  it('keeps caller identity and dispatch out of browser control', () => {
    for (const extra of [{ user: { isAdmin: true } }, { databaseId: 'other' }, { facade: 'graph_store' }]) {
      expect(requestSchema.safeParse({ ...direct, ...extra }).success).toBe(false);
    }
    for (const step of [
      { mode: 'mutate' as const }, { name: 'other' }, { settings: '[]' }, { settings: '{' },
      { settings: '{"mode":"mutate"}' },
    ]) {
      expect(() => compileRequest({ ...direct, steps: [{ ...direct.steps[0], ...step }] }, catalog)).toThrow();
    }
    expect(() => compileRequest({ ...direct, graph: 'private' }, catalog)).toThrow(/Graph/);
    expect(() => compileRequest({ ...pipeline, steps: [...pipeline.steps, pipeline.steps[0]] }, catalog)).toThrow(/once/);
  });
});
