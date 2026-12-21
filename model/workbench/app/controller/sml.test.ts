import { expect, it } from 'vitest';
import { featureForm, SmlReceiptSchema } from '@organon/model/sdsl/analytics-sml';
import { featureGraph, study } from '@model/feature-study';
import { gqlLesson } from '@model/gql-lesson';
import { SmlModel } from '@model/sml';
import { GqlModel } from '@model/gql';

const example = study.cases.find(c => c.conflict === 'double')!;
const stage = {
  analysis: 'metaframe.sml.stage', artifactIds: ['metaframe.sml.stage'], input: null,
  frame: 'MetaFrame', rowCount: 3, facts: { mode: 'Fit', admitted: 1, refused: 3 },
  result: { ...example, order: study.order, links: study.links, truncated: false },
};

it('submits the proposal alone and checks the live stage against its Form', async () => {
  const calls: Record<string, unknown>[] = [];
  const preview = structuredClone(gqlLesson.preview);
  const task = preview.task!;
  task.graphName = featureGraph.name;
  task.nodeCount = featureGraph.nodeCount;
  task.relationshipCount = featureGraph.relationshipCount;
  preview.graph = { name: task.graphName, nodes: task.nodeCount, links: task.relationshipCount };
  task.gdsl.components![0].component = 'analytics.sml';
  const model = new SmlModel({ name: 'test', async run({ input }) {
    const call = input as Record<string, unknown>;
    calls.push(call);
    const replies: Record<string, unknown> = {
      graphExists: { exists: false }, put: {}, preview,
      evaluate: { proof: { programForm: {
        run_report: { linkedFormId: preview.linkedFormId, terminalDisposition: 'succeeded' },
        task_job_receipt: { jobId: 'fit', succeeded: true, pipelineOutputs: [{ component: 'analytics.sml', rows: stage }] },
      } } },
    };
    return { ok: true, output: replies[String(call.op)] };
  } });
  await expect(model.execute({ action: 'evaluate', conflict: 'double', analysis: 'admin' })).rejects.toThrow();
  await expect(model.execute({ action: 'preview', conflict: 'double', proposal: example.proposal })).rejects.toThrow();
  expect(calls).toHaveLength(0);
  const reply = await model.execute({ action: 'evaluate', conflict: 'double' });
  expect(calls[1]).toMatchObject({ snapshot: featureGraph.snapshot, databaseId: 'algorithm-sample' });
  expect(calls[2]).toMatchObject(featureForm(featureGraph.name, example.proposal, 'preview'));
  expect(calls[3].opInputs).toEqual({ 'analytics.sml': { model: example.proposal } });
  expect(JSON.stringify(calls[3])).not.toContain('refusals');
  expect(reply.stage?.result.columns).toEqual(example.columns);
  expect(reply.stage?.result.refusals).toEqual(example.refusals);
  expect(reply.jobId).toBe('fit');
});

it('requires the BaseFrame edge before running the two-step Form', async () => {
  const preview = structuredClone(gqlLesson.preview);
  const plan = preview.task!.gdsl;
  plan.componentCount = 2;
  plan.components!.push({ ...plan.components![0], index: 1, component: 'analytics.sml', requires: [] });
  const ops: string[] = [];
  const model = new GqlModel({ name: 'test', async run({ input }) {
    const op = (input as { op: string }).op;
    ops.push(op);
    return { ok: true, output: op === 'preview' ? preview : { exists: true } };
  } });
  const input = { graph: null, query: gqlLesson.query, unit: 'bytes' };
  await expect(model.execute({ ...input, action: 'evaluate' })).rejects.toThrow('Shell plan');
  expect(ops).toEqual(['graphExists', 'preview']);
  plan.components![1].requires = [0];
  expect(await model.execute({ ...input, action: 'preview' })).toEqual({ preview });
});

it('rejects a stage with missing decisions, dangling references or a short column', () => {
  for (const change of [
    { refusals: [] }, { links: [{ provider: 'absent', feature: 'report', column: 'absent' }] }, { columns: [{ name: 'value', values: [1] }] },
    { truncated: true }, { admitted: ['double'] },
  ]) {
    expect(SmlReceiptSchema.safeParse({ ...stage, result: { ...stage.result, ...change } }).success).toBe(false);
  }
});
