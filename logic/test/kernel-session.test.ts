import { expect, it, vi } from 'vitest';
import {
  PureFormSchema, formCall, createLogicApi, KernelMonitor, mockFormKernel,
  gdsApplicationOperationId, kernelApplicationAddress, mockKernel, recordKernel, replayKernel, type KernelRunRequest,
} from '../src';

const input = {
  user: { username: 'test' }, databaseId: 'test', graphName: 'graph',
  program: { gdsl: { name: 'form.program' }, morph: { patterns: ['algo.pagerank'] } },
  opInputs: { pagerank: { maxIterations: 6 } }, mode: 'mutate',
};

it('preserves the entire operation under a single application name', () => {
  const input = { facade: 'collections', op: 'language.tokenize' };
  const model = { id: gdsApplicationOperationId(input) };
  expect(model.id).toBe('gds.collections.language.tokenize');
  expect(kernelApplicationAddress({ model, input })).toEqual(input);
  for (const address of [
    { facade: 'collections.language', op: 'tokenize' },
    { facade: 'collections', op: 'languageTokenize' },
    { facade: 'collections', op: 'tokenize' },
  ]) expect(kernelApplicationAddress({ model, input: address })).toBeUndefined();
});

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

it('controls admission without changing the Form service or dispatching a cancelled write', async () => {
  const write = vi.fn(() => ({ ok: true, output: 'saved' }));
  const port = mockFormKernel('catalog study', {
    preview: (call, occurrence) => ({ ok: true, output: [call.program.morph.patterns, occurrence] }),
    saveCatalog: write,
  });
  const { kernel, form } = createLogicApi(new KernelMonitor(port));
  const transitions: string[] = [];
  const unsubscribe = kernel.subscribe(run => {
    transitions.push(run.runId + ':' + run.status);
    run.request.model.id = 'changed by observer';
  });
  kernel.pause();
  const proposal = structuredClone(input);
  const first = form.preview(proposal);
  const second = form.saveCatalog(input);
  const third = form.preview(input);
  proposal.program.morph.patterns.length = 0;
  expect(kernel.history({ status: 'held' })).toHaveLength(3);
  expect(kernel.history({ modelId: 'gds.form_eval.preview' })).toHaveLength(2);
  expect(kernel.step()).toBe('1');
  expect(kernel.paused).toBe(true);
  expect(await first).toEqual({ ok: true, output: [['algo.pagerank'], 1] });
  expect(kernel.trace('1')).toHaveLength(2);
  expect(() => kernel.trace()).toThrow(/Incomplete/);
  expect(() => kernel.clear()).toThrow(/Incomplete/);
  expect(kernel.cancel('1')).toBe(false);
  expect(kernel.cancel('2', 'Keep catalog unchanged')).toBe(true);
  await expect(second).rejects.toThrow('Keep catalog unchanged');
  expect(write).not.toHaveBeenCalled();
  kernel.resume();
  expect(kernel.paused).toBe(false);
  expect(await third).toEqual({ ok: true, output: [['algo.pagerank'], 2] });
  expect(transitions).toEqual([
    '1:held', '2:held', '3:held', '1:running', '1:returned',
    '2:cancelled', '3:running', '3:returned',
  ]);
  const cancelled = kernel.history({ status: 'cancelled' })[0];
  expect(cancelled).not.toHaveProperty('startedAt');
  await expect(createLogicApi(replayKernel(kernel.trace('2'))).form.saveCatalog(input))
    .rejects.toThrow('Keep catalog unchanged');
  unsubscribe();
  kernel.clear();
  expect(kernel.history()).toEqual([]);
  await form.preview(input);
  expect(kernel.history()[0].runId).toBe('4');
  expect(transitions).toHaveLength(8);
});

it('preserves authored origin through repeated replay and refuses unhandled operations', async () => {
  const original = recordKernel(mockFormKernel('missing graph', {
    evaluate: { ok: false, error: { code: 'MISSING' } },
  }));
  const logic = createLogicApi(original);
  await expect(logic.form.catalog(input)).rejects.toThrow(/Unscripted.*catalog/);
  await expect(logic.form.evaluate(input)).resolves.toMatchObject({ ok: false });
  expect(original.history().map(run => run.status)).toEqual(['threw', 'refused']);
  let trace = original.trace();
  for (let i = 0; i < 2; i++) {
    const replay = replayKernel(JSON.parse(JSON.stringify(trace)));
    const monitor = recordKernel(replay);
    const { form } = createLogicApi(monitor);
    await expect(form.catalog(input)).rejects.toThrow(/Unscripted.*catalog/);
    await expect(form.evaluate(input)).resolves.toEqual({ ok: false, error: { code: 'MISSING' } });
    expect(replay.remaining).toBe(0);
    expect(monitor.history()[1]).toMatchObject({
      mode: 'replay', status: 'refused',
      origin: { mode: 'mock', port: 'missing graph', traceId: original.traceId, runId: '2' },
    });
    trace = monitor.trace();
  }
});

it('records thrown errors separately from replies and snapshots each side of a live port', async () => {
  const output = { values: [1, 2] };
  const error = new Error('transport closed');
  const kernel = recordKernel({
    name: 'test transport', mode: 'live',
    async run(request) {
      if (request.model.id === 'fail') throw error;
      request.model.id = 'changed by adapter';
      return { ok: true, output };
    },
  });
  const request = { model: { id: 'lookup' }, input: { name: 'dataset' } };
  kernel.subscribe(() => { throw new Error('broken display'); });
  kernel.subscribe(async () => { throw new Error('broken async display'); });
  await expect(kernel.run({ model: { id: 'fail' }, input: {} })).rejects.toBe(error);
  await kernel.run(request);
  expect(kernel.observerFailures).toBe(8);
  output.values.push(3);
  kernel.history()[1].request.model.id = 'changed by caller';
  expect(kernel.history()[1]).toMatchObject({
    request, result: { ok: true, output: { values: [1, 2] } }, mode: 'live',
  });
  const trace = kernel.trace();
  expect(trace[1].kind).toBe('kernel.run.exception');
  expect(trace[1].payload).not.toHaveProperty('result');
  const replay = replayKernel(trace);
  await expect(replay.run({ model: { id: 'fail' }, input: {} })).rejects.toThrow('transport closed');
  expect(await replay.run(request)).toEqual({ ok: true, output: { values: [1, 2] } });
  trace[1].meta!.mode = 'mock';
  expect(() => replayKernel(trace)).toThrow(/Inconsistent/);
});

it('exposes running work and permits independent inspection when another call is pending', async () => {
  let finish!: () => void;
  const gate = new Promise<void>(resolve => { finish = resolve; });
  const kernel = recordKernel(mockKernel(async ({ model }) => {
    if (model.id === 'wait') await gate;
    return { ok: true };
  }));
  const pending = kernel.run({ model: { id: 'wait' }, input: null });
  kernel.pause();
  expect(kernel.history()[0].status).toBe('running');
  expect(kernel.cancel('1')).toBe(false);
  const second = kernel.run({ model: { id: 'done' }, input: null });
  kernel.step();
  await second;
  expect(kernel.trace('2')[1].meta?.status).toBe('returned');
  finish();
  await pending;
  expect(kernel.trace().map(e => e.meta?.runId)).toEqual(['1', '1', '2', '2']);
});
