import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { mockKernel, recordKernel, replayKernel } from '@organon/logic';
import response from '../../gds/fixtures.old/collections/form/form_pureform_shell_dispatch/02-form-response.json';
import { createAgentApi } from '../src';
import { agentLibrarySource } from '../src/generator/agent';

const input = {
  user: { username: 'test' }, databaseId: 'test', graphName: 'graph',
  program: { morph: { patterns: ['algo.pagerank'] } },
};

it('ships the TypeScript Agent methods generated from Absolute Logic', () => {
  expect(readFileSync(new URL('../src/sdsl/agent.generated.ts', import.meta.url), 'utf8'))
    .toBe(agentLibrarySource());
});

it('projects the same typed Form on mock and replay, with distinct sources', async () => {
  const recorder = recordKernel(mockKernel(({ model }) => {
    expect(model.id).toBe('gds.form_eval.evaluate');
    return { ok: true, output: response.data };
  }));
  const result = await createAgentApi(recorder).form.evaluate(input);
  expect(result.source.mode).toBe('mock');
  if (!result.ok) throw result.error;
  expect(result.output.run_report).toMatchObject({ returnJudgment: null });
  expect(result.output).not.toHaveProperty('apply');
  const replay = await createAgentApi(replayKernel(recorder.trace())).form.evaluate(input);
  expect(replay).toEqual({ ...result, source: { mode: 'replay', port: 'replay' } });
});

it('distinguishes Kernel errors from invalid responses and accepts graph-free previews', async () => {
  const { graphName, ...program } = input;
  const refusal = { ok: false, error: { code: 'MISSING', message: 'No graph' } };
  const agent = createAgentApi(mockKernel(() => refusal));
  expect(await agent.form.preview(program)).toEqual({ ...refusal, source: { mode: 'mock', port: 'mock' } });
  const invalid = createAgentApi(mockKernel(() => ({ ok: true, output: response.data })));
  await expect(invalid.form.preview(program)).rejects.toThrow();
});
