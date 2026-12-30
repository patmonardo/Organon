import { readFileSync } from 'node:fs';
import { expect, it, vi } from 'vitest';
import { ComponentMoments, componentCellOf, GdsCollectionsOperations, mockKernel, recordKernel, replayKernel } from '@organon/logic';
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

function cellOf(name: string) {
  const cell = componentCellOf(name)!;
  return { ...cell, moments: ComponentMoments.map((moment, i) => ({
    name: moment, coordinate: cell.coordinate + 'AUM'[i], question: 'Which marks?', tables: [] as string[],
  })) };
}

it('routes all nine Component collectors independently of the Frame collectors', async () => {
  const owners = {
    BaseFrame: ['node', 'link', 'path'],
    MetaFrame: ['model', 'feature', 'plan'],
    LogicFrame: ['corpus', 'language', 'logic'],
  };
  const run = vi.fn((request: { model: { id: string } }) => {
    const name = request.model.id.split('.')[2];
    const frame = Object.keys(owners).find(k => owners[k as keyof typeof owners].includes(name));
    return { ok: true, output: { type: 'component', name, frame, ...cellOf(name), objectIndex: null, tables: [] } };
  });
  const { baseframe, metaframe, logicframe } = createAgentApi(mockKernel(run)).collections;
  for (const component of [baseframe.node, baseframe.link, baseframe.path, metaframe.model,
    metaframe.feature, metaframe.plan, logicframe.corpus, logicframe.language, logicframe.logic]) {
    await expect(component.collect({ ...scope, program: { field: 'unknown' } })).resolves.toMatchObject({ ok: true });
  }
  expect(run.mock.calls.map(([call]) => call.model.id)).toEqual(Object.values(owners).flat()
    .map(owner => 'gds.collections.' + owner + '.collect'));
});

it('checks the Component owner, table and projection against the submitted program', async () => {
  const feature = { type: 'component', frame: 'MetaFrame', name: 'feature', ...cellOf('feature'), objectIndex: null,
    tables: [{ name: 'dependencies', optional: false, open: false, columns: [['node', 'str'], ['above', 'str']] }] };
  const collect = (output: unknown) => createAgentApi(mockKernel(() => ({ ok: true, output })))
    .collections.metaframe.feature.collect;
  const program = { table: 'dependencies', field: 'above' };
  await expect(collect(feature)({ ...scope, program })).resolves.toMatchObject({ ok: true, output: feature });
  await expect(collect({ ...feature, name: 'plan' })({ ...scope, program })).rejects.toThrow(/owner/);
  await expect(collect(feature)({ ...scope, program: { field: 'invalid' } })).rejects.toThrow(/selection/);
  const input = DF.tbl_def({ node: DF.str(['b']), above: DF.str(['a']) });
  await expect(collect(feature)({ ...scope, program: { input } })).rejects.toThrow(/table/);
  await expect(collect(feature)({ ...scope, program: { ...program, input } })).rejects.toThrow(/data/);
});

it('checks the selected moment, both Component axes and the tables in the response', async () => {
  const cell = cellOf('corpus');
  const output = { type: 'component', name: 'corpus', frame: 'LogicFrame', ...cell,
    objectIndex: null, tables: [{ name: 'annotations', optional: false, open: false, columns: [] }],
    moments: [{ ...cell.moments[1], tables: ['annotations'] }] };
  const collect = (result: unknown) => createAgentApi(mockKernel(() => ({ ok: true, output: result })))
    .collections.logicframe.corpus.collect({ ...scope, program: { moment: 'judgment' } });
  await expect(collect(output)).resolves.toMatchObject({ ok: true, output: {
    frameAxis: ['node', 'model', 'corpus'], componentAxis: ['corpus', 'language', 'logic'],
    moments: [{ name: 'judgment', coordinate: 'MAU' }],
  } });
  await expect(collect({ ...output, componentAxis: cell.frameAxis })).rejects.toThrow(/coordinates/);
  for (const moments of [cell.moments, [cell.moments[1]], [{ ...output.moments[0], coordinate: 'UUU' }]]) {
    await expect(collect({ ...output, moments })).rejects.toThrow(/moment/);
  }
});
