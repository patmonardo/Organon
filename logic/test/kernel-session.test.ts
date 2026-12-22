import { expect, it, vi } from 'vitest';
import { PureFormSchema, formCall, createLogicApi, mockKernel, recordKernel, replayKernel, type KernelRunRequest } from '../src';

const input = {
  user: { username: 'test' }, databaseId: 'test', graphName: 'graph',
  program: { gdsl: { name: 'form.program' }, morph: { patterns: ['algo.pagerank'] } },
  opInputs: { pagerank: { maxIterations: 6 } }, mode: 'mutate',
};

it('routes one Program through Absolute Logic without discarding GDSL extensions', async () => {
  const respond = vi.fn(() => ({ ok: true, output: null }));
  const logic = createLogicApi(mockKernel(respond));
  for (const op of ['preview', 'evaluate'] as const) {
    await logic.form[op]({ ...input, op: 'unexpected', facade: 'unexpected' });
    expect(respond).toHaveBeenLastCalledWith({
      model: { id: 'gds.form_eval.' + op }, input: { ...input, facade: 'form_eval', op },
    });
  }
  await expect(logic.form.preview({ ...input, program: { morph: { patterns: [] } } })).rejects.toThrow();
  expect(respond).toHaveBeenCalledTimes(2);
});

it('replays matching JSON in order, retaining refusals and keeping mismatches recoverable', async () => {
  const port = recordKernel(mockKernel(() => ({ ok: false, error: { message: 'No graph' } })));
  const call = structuredClone(input);
  const result = await createLogicApi(port).form.preview(call);
  call.program.morph.patterns.push('form.return');
  const events = port.trace();
  expect(events.map(e => e.kind)).toEqual(['kernel.run.request', 'kernel.run.result']);
  expect(events.every(e => e.meta?.mode === 'mock')).toBe(true);
  const replay = replayKernel(JSON.parse(JSON.stringify(events)));
  const { form } = createLogicApi(replay);
  await expect(form.preview(call)).rejects.toThrow(/mismatch/);
  await expect(form.evaluate(input)).rejects.toThrow(/mismatch/);
  expect(replay.remaining).toBe(1);
  const { mode, ...rest } = input;
  expect(await form.preview({ mode, ...rest })).toEqual(result);
  expect(replay.remaining).toBe(0);
  await expect(form.preview(input)).rejects.toThrow(/exhausted/);
  expect(() => replayKernel(events.slice(1))).toThrow(/paired/);
  events[0].payload = { model: { id: 'other' }, input };
  expect(() => replayKernel(events)).toThrow(/Inconsistent/);
});

it('keeps submission order across concurrent calls and refuses incomplete recordings', async () => {
  const request = (id: string): KernelRunRequest => ({ model: { id }, input: { op: id } });
  let finish!: () => void;
  const pause = new Promise<void>(resolve => { finish = resolve; });
  const port = recordKernel(mockKernel(async ({ model }) => {
    if (model.id === 'first') await pause;
    return { ok: true, output: model.id };
  }));
  const first = port.run(request('first'));
  await port.run(request('second'));
  expect(() => port.trace()).toThrow(/Incomplete/);
  finish();
  await first;
  const replay = replayKernel(port.trace());
  expect(await replay.run(request('first'))).toEqual({ ok: true, output: 'first' });
  expect(await replay.run(request('second'))).toEqual({ ok: true, output: 'second' });
  await expect(mockKernel(() => ({ ok: false })).run(request('bad'))).rejects.toThrow();
});

it('keeps the PureForm principle inspectable apart from the Program bindings', () => {
  const principle = {
    shape: { required_fields: ['email'] },
    context: { conditions: ['normalized'] },
    morph: { patterns: ['form.return'] },
  };
  const program = { ...principle, gdsl: { name: 'form.program' }, sdsl: [{ name: 'MVC' }] };
  const call = formCall('preview', { user: input.user, databaseId: input.databaseId, program });
  expect(call.program).toEqual(program);
  expect(PureFormSchema.parse(call.program)).toEqual(principle);
  expect(() => formCall('evaluate', { ...input, graphName: '' })).toThrow();
});
