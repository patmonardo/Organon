import { readFileSync } from 'node:fs';
import { expect, it, vi } from 'vitest';
import { GdsCollectionsOperations, mockKernel, recordKernel, replayKernel } from '@organon/logic';
import { createAgentApi, DF, BF, MF, LF, GF } from '../src';
import { collectionsRouterSource } from '../src/generator/agent';
import { operations } from '../examples/studio/plugin-api';

const scope = { user: { username: 'designer' }, databaseId: 'studio' };

it('keeps the Rust Frame routes, Agent methods and Studio schemas on the same declarations', () => {
  const file = new URL('../../gds/src/applications/collections/direct/mod.rs', import.meta.url);
  expect(readFileSync(file, 'utf8')).toBe(collectionsRouterSource());
  const { collections } = createAgentApi(mockKernel(() => ({ ok: false })));
  expect(Object.keys(collections)).toEqual(Object.keys(GdsCollectionsOperations));
  const sdk = { dataframe: DF, baseframe: BF, metaframe: MF, logicframe: LF, graphframe: GF };
  for (const key of Object.keys(collections) as (keyof typeof collections)[]) {
    const raw = GdsCollectionsOperations[key];
    const { Program, Collect } = sdk[key];
    // The SDK can refine the whole program. Every wire field still comes from Logic.
    expect(Collect.call.shape.op).toBe(raw.call.shape.op);
    expect(Collect.result).toBe(raw.result);
    expect(Collect.call.shape.program).toBe(Program);
    expect(Object.keys(Program.shape)).toEqual(Object.keys(raw.call.shape.program.shape));
    for (const [field, schema] of Object.entries(raw.call.shape.program.shape)) {
      expect(Reflect.get(Program.shape, field)).toBe(schema);
    }
    expect(operations[key].collect.request).toBe(Program);
    expect(operations[key].compile.response).toBe(Program);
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
    model: { id: 'gds.collections.dataframe.collect' },
    input: { ...scope, user: { ...scope.user, isAdmin: false }, facade: 'collections', op: 'dataframe.collect', program },
  }));
  expect(result).toMatchObject({ ok: true, output, source: { mode: 'mock' } });
  const replay = createAgentApi(replayKernel(recorder.trace())).collections;
  expect(await replay.dataframe.collect({ ...scope, program })).toMatchObject({
    ok: true, output, source: { mode: 'replay' },
  });
  expect(run).toHaveBeenCalledOnce();
});

it('routes reusable Language calls and checks UTF-8 spans and the start category', async () => {
  const { language } = createAgentApi(mockKernel(({ model }) => {
    if (model.id === 'gds.collections.language.tokenize') {
      return { ok: true, output: { tokens: [{ text: 'Ça', start: 1, end: 4 }] } };
    }
    return { ok: true, output: { readings: [{ features: { TYPE: 'Name' }, tree: '(Name Ça)' }] } };
  })).collections.logicframe;
  const tokenize = (text: string) => language.tokenize({ ...scope, program: { text } });
  const parse = (grammar: string) => language.parse({ ...scope, program: { grammar, tokens: ['Ça'] } });
  await expect(tokenize(' Ça')).resolves.toMatchObject({ ok: true });
  await expect(tokenize(' Ça!')).rejects.toThrow(/omit/);
  await expect(tokenize(' Xa!')).rejects.toThrow(/spans/);
  await expect(parse("Name -> 'Ça'")).resolves.toMatchObject({ ok: true });
  await expect(parse("Other -> 'Ça'")).rejects.toThrow(/category/);
});

it('checks Corpus word positions against each document, including identical source texts', async () => {
  const run = (positions: number[][]) => {
    const { corpus } = createAgentApi(mockKernel(() => ({
      ok: true, output: { terms: ['ça'], positions },
    }))).collections.logicframe;
    return corpus.wordIndex({ ...scope, program: { documents: ['Ça', 'Ça'] } });
  };
  await expect(run([[0, 0, 3], [0, 0, 3]])).resolves.toMatchObject({ ok: true });
  await expect(run([[0, 0, 3]])).rejects.toThrow(/rows/);
  await expect(run([[0, 0, 3], []])).rejects.toThrow(/omitted/);
  await expect(run([[0, 0, 2], [0, 0, 3]])).rejects.toThrow(/span/);
  await expect(run([[0, 0, 3, 0, 0, 3], [0, 0, 3]])).rejects.toThrow(/span/);
});
