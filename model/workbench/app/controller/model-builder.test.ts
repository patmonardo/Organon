import { expect, it } from 'vitest';
import { featureForm, ModelDraft, modelGraphName, type ModelReview } from '@organon/model/sdsl/analytics-sml';
import { ModelBuilder } from '@model/model-builder';
import { gqlLesson } from '@model/gql-lesson';

const model = ModelDraft.parse({
  kind: 'features', values: [5], schema: { units: ['count'], sorts: ['Count'] },
  features: [{ name: 'notes', left: 'value', right: -2, unit: 'count', provides: 'Count' }],
});
const review: ModelReview = {
  model: 'counts', order: ['notes'], links: [], revision: null,
  features: [{ name: 'notes', modality: 'Necessary', ground: 'From the Kernel', downstream: [] }],
};

function server(includeReview = true) {
  const calls: Record<string, unknown>[] = [];
  const preview = structuredClone(gqlLesson.preview);
  const task = preview.task!;
  Object.assign(task, { graphName: modelGraphName, nodeCount: 1, relationshipCount: 0 });
  preview.graph = { name: modelGraphName, nodes: 1, links: 0 };
  task.gdsl.components![0].component = 'analytics.sml';
  if (includeReview) task.modelReview = review;
  const stage = {
    analysis: 'metaframe.sml.stage', artifactIds: ['metaframe.sml.stage'], input: null,
    frame: 'MetaFrame', rowCount: 1, facts: { mode: 'Fit', admitted: 1, refused: 0 },
    result: { order: ['notes'], admitted: ['notes'], links: [], refusals: [], truncated: false,
      columns: [{ name: 'value', values: [5] }, { name: 'notes', values: [3] }] },
  };
  const builder = new ModelBuilder({ name: 'test', async run({ input }) {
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
  return { calls, builder, stage };
}

it('submits a standalone Model in a fixed scope and returns only the preview until Fit', async () => {
  const { calls, builder, stage } = server();
  const result = await builder.execute({ action: 'preview', model });
  expect(result.preview.task?.modelReview).toEqual(review);
  expect(result.stage).toBeUndefined();
  expect(calls.map(c => c.op)).toEqual(['graphExists', 'put', 'preview']);
  expect(calls[1]).toMatchObject({ databaseId: 'algorithm-sample', snapshot: { nodes: [0], relationships: [] } });
  expect(calls[2]).toMatchObject(featureForm(modelGraphName, model, 'preview'));
  const fit = await builder.execute({ action: 'evaluate', model });
  expect(fit.stage).toEqual(stage);
  expect(calls.at(-1)).toMatchObject(featureForm(modelGraphName, model, 'evaluate'));
  stage.result.columns[0].values = [7];
  await expect(builder.execute({ action: 'evaluate', model })).rejects.toThrow('differs');
});

it('rejects client-selected authority, extra instructions and an old Kernel before evaluation', async () => {
  const { calls, builder } = server(false);
  for (const request of [
    { model, graph: 'users' }, { model: { ...model, order: ['notes'] } },
    { model: { ...model, features: [{ ...model.features[0], expr: 'raw' }] } },
    { model: { ...model, values: [2 ** 31] } },
  ]) await expect(builder.execute({ ...request, action: 'evaluate' })).rejects.toThrow();
  expect(calls).toHaveLength(0);
  await expect(builder.execute({ model, action: 'evaluate' })).rejects.toThrow('Model review');
  expect(calls.map(c => c.op)).not.toContain('evaluate');
});

it('checks the SML → GQL dependency and preserves nullable stage columns', async () => {
  const calls: Record<string, unknown>[] = [];
  const preview = structuredClone(gqlLesson.preview);
  preview.graph = { name: modelGraphName, nodes: 1, links: 0 };
  const task = preview.task!;
  Object.assign(task, { graphName: modelGraphName, nodeCount: 1, relationshipCount: 0 });
  task.modelReview = { ...review, graph: {
    nodes: [['Feature', ['name', 'ground']]], links: [], common: ['id'], linkFields: ['kind'], maxLinks: 3, maxFields: 8,
  } };
  task.gdsl.componentCount = 2;
  const components = task.gdsl.components!;
  components[0].component = 'analytics.sml';
  components.push({ ...components[0], index: 1, component: 'analytics.gql', requires: [] });
  const { stage } = server();
  const result = {
    source: 'metaframe.sml.stage', columns: [{ name: 'a.ground', values: [null] }], rowCount: 1, truncated: false,
  };
  const receipt = { workflow: 'baseframe.gql', pluginId: 'graphframe.gql', judgment: 'admitted',
    summary: 'MATCH', mediationTrace: [], artifactIds: ['baseframe.gql.matches'], result };
  const builder = new ModelBuilder({ name: 'test', async run({ input }) {
    const call = input as Record<string, unknown>;
    calls.push(call);
    const replies: Record<string, unknown> = {
      graphExists: { exists: true }, preview,
      evaluate: { proof: { programForm: {
        run_report: { linkedFormId: preview.linkedFormId, terminalDisposition: 'succeeded' },
        task_job_receipt: { jobId: 'stage', succeeded: true, pipelineOutputs: [
          { component: 'analytics.sml', rows: stage }, { component: 'analytics.gql', rows: receipt },
        ] },
      } } },
    };
    return { ok: true, output: replies[String(call.op)] };
  } });
  const query = 'MATCH (a:Feature) RETURN a.ground';
  await expect(builder.execute({ model, query, source: 'other-job', action: 'evaluate' })).rejects.toThrow();
  expect(calls).toHaveLength(0);
  await expect(builder.execute({ model, query, action: 'evaluate' })).rejects.toThrow('Shell plan');
  expect(calls.map(c => c.op)).not.toContain('evaluate');
  components[1].requires = [0];
  const run = await builder.execute({ model, query, action: 'evaluate' });
  expect(run.receipt?.result).toEqual(result);
  expect(calls.at(-1)).toMatchObject({
    program: { morph: { patterns: ['shell.analytics.sml', 'shell.analytics.gql', 'form.return'] } },
    opInputs: { 'analytics.sml': { model }, 'analytics.gql': { source: result.source, query } },
  });
  result.rowCount = 2;
  await expect(builder.execute({ model, query, action: 'evaluate' })).rejects.toThrow();
});
