import { execFileSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { resolve } from 'node:path';
import { expect, it } from 'vitest';
import { BaseFrame, DataFrame, FrameComponentSchema, GraphFrame, LogicFrame, MetaFrame, Oculus,
  ComponentMoments, componentCellOf, GdsComponentCollectors, GdsCollectionsOperations,
  createLogicApi, formCall, frameIdeaOf } from '../src';

it('recovers the same Frame Idea through each of its three Components', () => {
  expect(BaseFrame.Idea).toBe(Oculus.a);
  expect(LogicFrame.Idea).toBe(Oculus.m);
  expect(MetaFrame.Idea).toBe(Oculus.u);
  for (const idea of Object.values(Oculus)) {
    for (const name of Object.values(idea.logic)) expect(frameIdeaOf(name)).toBe(idea);
  }
  expect(frameIdeaOf('history')).toBeUndefined();
  const feature = { type: 'component', frame: 'MetaFrame', name: 'feature', tables: [], objectIndex: null };
  expect(FrameComponentSchema.parse(feature)).toEqual(feature);
  expect(FrameComponentSchema.safeParse({ ...feature, frame: 'BaseFrame' }).success).toBe(false);
});

const cli = process.env.ORGANON_TSJSON_CLI || resolve('../target/debug/tsjson_cli');
function collectSession(moments: readonly (typeof ComponentMoments[number] | undefined)[]) {
  const requests = Object.entries(GdsComponentCollectors).flatMap(([name, operation]) =>
    moments.map(moment => ({
      name, moment, operation,
      call: operation.call.parse({
        facade: 'collections', op: name + '.collect', user: { username: 'studio' },
        databaseId: 'studio', program: moment ? { moment } : {},
      }),
    })));
  const input = requests.map(r => JSON.stringify(r.call)).join('\n') + '\n';
  const output = execFileSync(cli, ['--session'], { input, encoding: 'utf8', timeout: 15000 });
  const replies = output.trim().split('\n');
  expect(replies).toHaveLength(requests.length);
  return requests.map(({ name, moment, operation }, index) => {
    const reply = JSON.parse(replies[index]);
    expect(reply.ok).toBe(true);
    const result = operation.result.parse(reply.data);
    expect(result).toMatchObject({ ...componentCellOf(name), name });
    return { moment, result };
  });
}

it.skipIf(!existsSync(cli))('agrees with the Kernel catalog on all three triads in order', () => {
  const call = formCall('catalog', { user: { username: 'studio' }, databaseId: 'studio' });
  const reply = JSON.parse(execFileSync(cli, [], { encoding: 'utf8', input: JSON.stringify(call), timeout: 15000 }));
  expect(reply.ok).toBe(true);
  const components = FrameComponentSchema.array().parse(
    reply.data.entries.filter((entry: { type: string }) => entry.type === 'component'));
  const mf = components.filter(c => c.frame === 'MetaFrame').map(c => MetaFrame.Component.parse(c));
  expect(mf.map(c => c.tables.length)).toEqual([5, 4, 4]);
  const lf = components.filter(c => c.frame === 'LogicFrame').map(c => LogicFrame.Component.parse(c));
  expect(lf.map(c => c.tables.length)).toEqual([7, 13, 8]);
  expect(lf.map(c => c.tables[0].name)).toEqual(['corpus_spec', 'modules', 'logic_spec']);
  const collected = collectSession([undefined]);
  expect(collected.map(({ result }) => FrameComponentSchema.parse(result))).toEqual(components);
  for (const { result } of collected) {
    expect(result.moments.map(m => m.name)).toEqual(ComponentMoments);
  }
  expect(components.map(({ frame, name }) => [frame, name])).toEqual(Object.values(Oculus).flatMap(
    idea => Object.values(idea.logic).map(name => [idea.name, name])));
}, 20000);

it('exposes each raw collect contract at the Frame and in the Agent registry', () => {
  for (const frame of [DataFrame, BaseFrame, MetaFrame, LogicFrame, GraphFrame]) {
    const operation = frame.Collect;
    expect(operation.call.shape.program).toBe(frame.Program);
    expect(operation.result).toBe(frame.Result);
    expect(Object.values(GdsCollectionsOperations)).toContain(operation);
  }
});

it('routes a raw collection and checks the reply against the same operation', async () => {
  const program = { documents: ['a'], threshold: 0, formulas: ['exists x.Long(x)' as const] };
  const input = { user: { username: 'studio' }, databaseId: 'studio', program };
  const output = {
    rows: [{ id: 'doc/0', text: 'a', length: 1, long: true }],
    claims: [{ formula: program.formulas[0], truth: true }],
  };
  const api = createLogicApi({
    name: 'test',
    async run(request) {
      expect(request).toMatchObject({
        model: { id: 'gds.collections.logicframe.collect' },
        input: { ...input, facade: 'collections', op: 'logicframe.collect' },
      });
      return { ok: true, output };
    },
  });
  const reply = await api.collections(LogicFrame.Collect, input);
  expect(reply).toEqual({ ok: true, program, output });
  if (reply.ok) expect(reply.program).not.toBe(program);
  const broken = createLogicApi({ name: 'broken', run: async () => ({ ok: true, output: {} }) });
  await expect(broken.collections(LogicFrame.Collect, input)).rejects.toThrow();
});

it.skipIf(!existsSync(cli))('reads all 27 moment selections from the nine Direct Collect routes', () => {
  const points = new Set<string>();
  for (const { moment, result } of collectSession(ComponentMoments)) {
    expect(result.moments).toHaveLength(1);
    const [local] = result.moments;
    expect(local.name).toBe(moment);
    expect(local.coordinate).toBe(result.coordinate + 'AUM'[ComponentMoments.indexOf(local.name)]);
    expect(local.tables).toEqual(result.tables.map(t => t.name));
    points.add(local.coordinate);
  }
  expect(points.size).toBe(27);
}, 20000);
