import { expect, it } from 'vitest';
import { Experiment } from '@model/experiment';
import { gqlLesson } from '@model/gql-lesson';
import { modelGraphName } from '@organon/model/sdsl/analytics-sml';
import { RecognitionStudy, draftMatrix } from '@organon/model/sdsl/recognition';

const study = RecognitionStudy.parse({
  test: 'trim', rules: { lowercase: 'on', strip_period: 'off', trim: 'vary' },
  tokens: [{ token: 'a', spelling: ' Apple ', expected: 'apple' }],
});

function server() {
  const calls: string[] = [];
  const preview = structuredClone(gqlLesson.preview);
  const task = preview.task!;
  preview.graph = { name: modelGraphName, nodes: 1, links: 0 };
  Object.assign(task, { graphName: modelGraphName, nodeCount: 1, relationshipCount: 0 });
  task.gdsl.components![0].component = 'analytics.sml';
  const order = ['trim', 'trimmed', 'cased', 'candidate', 'correct'];
  const trials = draftMatrix(study).map(t => ({ ...t, admitted: order }));
  task.modelReview = {
    model: 'recognition', order, links: [], revision: null,
    features: order.map(name => ({ name, modality: 'Necessary', ground: 'mark', downstream: [] })),
    experiment: { study, unit: 'token', controls: ['spelling', 'expected'], response: 'correct', trials },
  };
  const experiment = {
    study, publishedTrial: 1, factor: 'trim', verdict: 'Refuted',
    comparisons: [{ token: 'a', from: 0, to: 1, changed: true }],
    effects: [{ factors: ['trim'], estimate: 1 }],
    observations: [[{ token: 'a', candidate: ' apple ', correct: false }], [{ token: 'a', candidate: 'apple', correct: true }]],
  };
  const rows = {
    analysis: 'metaframe.sml.stage', artifactIds: ['metaframe.sml.stage'], input: null,
    frame: 'MetaFrame', rowCount: 1, facts: { mode: 'Fit', admitted: 5, refused: 0 }, experiment,
  };
  const model = new Experiment({ name: 'test', async run({ input }) {
    const call = input as Record<string, unknown>;
    calls.push(String(call.op));
    const replies: Record<string, unknown> = {
      graphExists: { exists: true }, preview,
      evaluate: { proof: { programForm: {
        run_report: { linkedFormId: preview.linkedFormId, terminalDisposition: 'succeeded' },
        task_job_receipt: { jobId: 'study', succeeded: true, pipelineOutputs: [{ component: 'analytics.sml', rows }] },
      } } },
    };
    return { ok: true, output: replies[String(call.op)] };
  } });
  return { model, calls, trials, experiment };
}

it('checks the crossing before evaluation and never accepts a client graph or rule expression', async () => {
  const { model, calls, trials } = server();
  const input = { study, action: 'evaluate' };
  await expect(model.execute({ ...input, graphName: 'private' })).rejects.toThrow();
  await expect(model.execute({ ...input, study: { ...study, expr: 'extra' } })).rejects.toThrow();
  expect(calls).toEqual([]);
  trials[1].settings.trim = false;
  await expect(model.execute(input)).rejects.toThrow('requested design');
  expect(calls).toEqual(['graphExists', 'preview']);
});

it('rejects a stale observation or a comparison that disagrees with its two responses', async () => {
  const { model, experiment } = server();
  const input = { study, action: 'evaluate' };
  expect((await model.execute(input)).receipt?.experiment).toEqual(experiment);
  experiment.comparisons[0].changed = false;
  await expect(model.execute(input)).rejects.toThrow('evidence');
  experiment.comparisons[0].changed = true;
  experiment.observations[1][0].token = 'other';
  await expect(model.execute(input)).rejects.toThrow('evidence');
});
