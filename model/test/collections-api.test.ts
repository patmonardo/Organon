import { readFileSync } from 'node:fs';
import { expect, it, vi } from 'vitest';
import { GdsCollectionsOperations, mockKernel, recordKernel, replayKernel } from '@organon/logic';
import { createAgentApi, DF } from '../src';
import { collectionsRouterSource } from '../src/generator/agent';
import { operations } from '../examples/studio/plugin-api';

const scope = { user: { username: 'designer' }, databaseId: 'studio' };

it('keeps the Rust Frame routes, Agent methods and Studio schemas on the same declarations', () => {
  const file = new URL('../../gds/src/applications/collections/direct/mod.rs', import.meta.url);
  expect(readFileSync(file, 'utf8')).toBe(collectionsRouterSource());
  const { collections } = createAgentApi(mockKernel(() => ({ ok: false })));
  expect(Object.keys(collections)).toEqual(Object.keys(GdsCollectionsOperations));
  for (const key of Object.keys(collections) as (keyof typeof collections)[]) {
    const { call } = GdsCollectionsOperations[key];
    expect(operations[key].collect.request).toBe(call.shape.program);
    expect(operations[key].compile.response).toBe(call.shape.program);
  }
});

it('binds the scope and validates the program before sending a DirectCollect request', async () => {
  const program = DF.tbl_def({ score: DF.i64([8]) });
  const output = {
    columns: [{ name: 'score', dtype: 'i64', distinct: 1, nulls: 0 }],
    rows: [{ score: 8 }],
    plan: { authored: 'DF', optimized: 'DF' },
  };
  const run = vi.fn(() => ({ ok: true, output }));
  const recorder = recordKernel(mockKernel(run));
  const { dataframe } = createAgentApi(recorder).collections;
  await expect(dataframe.collect({ ...scope, program: { columns: [], steps: [] } })).rejects.toThrow();
  expect(run).not.toHaveBeenCalled();
  const result = await dataframe.collect({ ...scope, program });
  expect(run).toHaveBeenCalledWith(expect.objectContaining({
    model: { id: 'gds.collections.dataframeCollect' },
    input: { ...scope, user: { ...scope.user, isAdmin: false }, facade: 'collections', op: 'dataframeCollect', program },
  }));
  expect(result).toMatchObject({ ok: true, output, source: { mode: 'mock' } });
  const replay = createAgentApi(replayKernel(recorder.trace())).collections;
  expect(await replay.dataframe.collect({ ...scope, program })).toMatchObject({
    ok: true, output, source: { mode: 'replay' },
  });
  expect(run).toHaveBeenCalledOnce();
});
