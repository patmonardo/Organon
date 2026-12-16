import { expect, it } from 'vitest';
import { GqlModel } from '@model/gql';
import { gqlLesson } from '@model/gql-lesson';
import { GqlReceiptSchema } from '@organon/model/sdsl/analytics-gql';

const input = { graph: null, query: gqlLesson.query, action: 'preview' };
const callsFor = (preview: unknown = gqlLesson.preview) => {
  const calls: Record<string, unknown>[] = [];
  const model = new GqlModel({ name: 'test', async run({ input }) {
    const call = input as Record<string, unknown>;
    calls.push(call);
    const response: Record<string, unknown> = {
      graphExists: { exists: false }, put: {}, preview, listGraphs: { entries: [] },
      evaluate: { proof: { programForm: {
        run_report: { linkedFormId: gqlLesson.preview.linkedFormId, terminalDisposition: 'succeeded' },
        task_job_receipt: { jobId: 'abc', succeeded: true,
          pipelineOutputs: [{ component: 'analytics.gql', rows: gqlLesson.receipt }] },
      } } },
    };
    return { ok: true, output: response[String(call.op)] };
  } });
  return { calls, model };
};

it('submits only a typed Form in the isolated sample scope', async () => {
  const { calls, model } = callsFor();
  const result = await model.execute(input);
  expect(result.receipt).toBeUndefined();
  expect(calls.map(c => c.op)).toEqual(['graphExists', 'put', 'preview']);
  expect(calls[2]).toMatchObject({ facade: 'form_eval', databaseId: 'algorithm-sample',
    program: { morph: { patterns: ['shell.analytics.gql','form.return'] } },
    opInputs: { 'analytics.gql': { query: input.query } },
  });
  expect(await model.execute({ ...input, action: 'evaluate' })).toMatchObject({ jobId: 'abc', receipt: gqlLesson.receipt });
  expect(calls.slice(-2).map(c => c.op)).toEqual(['preview','evaluate']);
});

it('rejects extra capabilities, missing catalog graphs and mismatched plans', async () => {
  const { calls, model } = callsFor({ ...gqlLesson.preview, task: null });
  await expect(model.execute({ ...input, workflow: 'unknown' })).rejects.toThrow();
  expect(calls).toHaveLength(0);
  await expect(model.execute({ ...input, graph: 'missing' })).rejects.toThrow('Graph unavailable');
  await expect(model.execute({ ...input, action: 'evaluate' })).rejects.toThrow();
  expect(calls.some(c => c.op === 'evaluate')).toBe(false);
  expect(GqlReceiptSchema.safeParse({ ...gqlLesson.receipt, result: { ...gqlLesson.receipt.result, truncated: true } }).success).toBe(false);
});
