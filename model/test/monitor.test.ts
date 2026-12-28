import { describe, expect, it, vi } from 'vitest';
import { createFormService } from '@organon/logic';
import { activeMonitor, connectMonitor, localHost, StudioMonitor } from '../examples/studio/app/server/monitor';
import { studioApi } from '../examples/studio/app/server/plugin-api';
import { operations } from '../examples/studio/plugin-api';
import { watchWidget, watchesEvent } from '../examples/studio/app/data/directory/widgets';
import { observeCall } from '../examples/studio/app/data/monitor/frame-observation';
import { activitySelection, widgetActivity, type Activity } from '../examples/studio/app/data/monitor/widget-activity';

const scope = { user: { username: 'tester' }, databaseId: 'demo' };

it('watches instrumented Widgets and matches Server Actions by their declared event', () => {
  expect(watchWidget('path')).toBeUndefined();
  expect(watchWidget('logicframe.tokenize')?.id).toBe('tokens');
  expect(watchesEvent('tokens', 'tokens', 'Select token')).toBe(true);
  expect(watchesEvent('logicframe.tokenize', 'tokens', 'Tokenize')).toBe(true);
  expect(watchesEvent('logicframe.tokenize', 'tokens', 'Select token')).toBe(false);
  expect(watchesEvent('logicframe.tokenize', 'dhatu', 'Check study')).toBe(false);
  expect(watchesEvent('tokens', 'dhatu', 'Check study')).toBe(false);
  expect(watchesEvent('', 'tokens', 'Select token')).toBe(true);
});

it('applies a Catalog watch before recording and Pause, including shared contracts', async () => {
  const run = vi.fn(async () => ({ ok: true, output: { entries: [] } }));
  const wire = new StudioMonitor({ name: 'test', mode: 'live', run });
  const port = wire.liveKernel();
  const form = createFormService(port);
  const api = studioApi({ monitor: wire });
  await expect(api.monitor.control({ command: 'watch', key: 'analytics.query' }))
    .resolves.toMatchObject({ watch: 'analytics.query' });
  expect(() => wire.control('watch', 'monitor.state')).toThrow(/contract/);
  wire.control('pause');
  expect(() => wire.control('watch', '')).toThrow(/Resume/);
  await form.catalog(scope);
  const preview = { model: { id: 'gds.form_eval.preview' }, input: { ...scope, facade: 'form_eval', op: 'preview' } };
  await port.run({ ...preview, input: { ...preview.input, op: 'catalog' } });
  expect(wire.state().calls).toEqual([]);
  const pending = port.run(preview);
  expect(wire.state().calls).toMatchObject([{ model: 'gds.form_eval.preview', status: 'held' }]);
  expect(run).toHaveBeenCalledTimes(2);
  wire.control('resume');
  await pending;
  wire.control('watch', '');
  await form.catalog(scope);
  expect(wire.state().calls.map(c => c.model)).toEqual(['gds.form_eval.preview', 'gds.form_eval.catalog']);
});

it('keeps Widget actions in submission order across late completions, clearing and rotation', () => {
  const pending: Activity = { id: 'a', widget: 'tokens', event: 'Tokenize', detail: '',
    kind: 'RPC', started: 0, controller: 'LogicFrameController.tokenize', status: 'pending' };
  const second = widgetActivity([pending], { type: 'start', entry: { ...pending, id: 'b' } });
  const finish = { type: 'finish', id: 'a', elapsed: 50, ok: false } as const;
  const done = widgetActivity(second, finish);
  expect(done).toMatchObject([{ id: 'b', status: 'pending' }, { id: 'a', status: 'failed', elapsed: 50 }]);
  expect(widgetActivity(widgetActivity(second, { type: 'clear' }), finish)).toEqual([]);
  let history = done;
  for (let i = 0; i < 64; i++) history = widgetActivity(history, { type: 'start', entry: {
    id: String(i), widget: 'tokens', kind: 'Local', event: 'Select', detail: '', started: i,
  } });
  expect(history).toHaveLength(64);
  expect(widgetActivity(history, finish)).toEqual(history);
});

it('selects only the calls belonging to the selected Widget action', () => {
  const local: Activity = { kind: 'Local', id: 'a', widget: 'tokens', event: 'Select', detail: '', started: 2 };
  const remote: Activity = { kind: 'RPC', id: 'b', widget: 'tokens', event: 'Tokenize', detail: '', started: 1,
    controller: 'LogicFrameController.tokenize', status: 'returned' };
  const events = [local, remote];
  const calls = [{ activityId: 'b', key: '1' }, { activityId: 'a', key: '2' }, { activityId: 'b', key: '3' }];
  expect(activitySelection(events, calls, 'b')).toEqual({
    current: remote, exchanges: [calls[0], calls[2]], rpc: 1, local: 1,
  });
  expect(activitySelection(events, calls, 'expired')).toEqual({ current: local, exchanges: [], rpc: 1, local: 1 });
  expect(activitySelection([], calls, 'b').exchanges).toEqual([]);
});

it('observes a recorded call without dispatching it or treating a pending request as a result', () => {
  const op = 'language.tokenize';
  const request = { model: { id: 'gds.collections.' + op }, input: {
    ...scope, facade: 'collections', op, program: { text: 'café' },
  } };
  const run = { port: 'test', mode: 'replay' as const, runId: '1', submittedAt: 0, request };
  expect(observeCall({ ...run, status: 'held' })).toMatchObject({ methods: ['logicframe.tokenize'], facts: [] });
  const result = { ok: true, output: { tokens: [{ text: 'café', start: 0, end: 5 }] } };
  expect(observeCall({ ...run, status: 'returned', finishedAt: 1, result })?.facts).toEqual([['Returned tokens', '1']]);
  expect(observeCall({ ...run, status: 'held', request: { ...request, model: { id: 'other' } } })).toBeUndefined();
  expect(observeCall({ ...run, status: 'held', request: {
    ...request, model: { id: 'gds.collections.language.parse' },
  } })).toBeUndefined();
});

it('correlates concurrent actions independently and keeps their labels out of requests and replay', async () => {
  const monitor = new StudioMonitor({ name: 'test', mode: 'live', run: async () => ({ ok: true, output: { entries: [] } }) });
  const ids = [crypto.randomUUID(), crypto.randomUUID()];
  const form = (id: string) => createFormService(monitor.liveKernel(undefined, id)).catalog(scope);
  await Promise.all([form(ids[0]), form(ids[1]), form('invalid')]);
  const calls = monitor.state().calls;
  expect(calls.map(c => c.activityId)).toEqual([...ids, undefined]);
  expect(JSON.stringify(monitor.detail(calls[0].key))).not.toContain(ids[0]);
  await monitor.control('replay', calls[0].key);
  expect(monitor.state().calls.at(-1)?.activityId).toBeUndefined();
});

describe('Monitor · Absolute Form', () => {
  it('holds a Form Catalog call until Step and replays the reply without another invocation', async () => {
    const output = { version: 1, entries: [{ type: 'model', name: 'sample', family: 'test' }] };
    const run = vi.fn(async () => ({ ok: true, output }));
    const monitor = new StudioMonitor();
    const activityId = crypto.randomUUID();
    const api = studioApi({ monitor, activityId, kernel: { name: 'test', mode: 'live', run } });
    monitor.control('pause');
    const pending = api.catalog.catalog.fromJson(operations.catalog.catalog.example);
    expect(run).not.toHaveBeenCalled();
    const [held] = monitor.state().calls;
    expect(held).toMatchObject({ activityId, status: 'held', api: 'Form Catalog', model: 'gds.form_eval.catalog' });
    monitor.control('step');
    await expect(pending).resolves.toMatchObject({ ok: true, output });
    expect(run).toHaveBeenCalledOnce();
    monitor.control('resume');
    await expect(monitor.control('replay', held.key)).resolves.toEqual({ ok: true, output });
    expect(run).toHaveBeenCalledOnce();
  });

  it('steps in submission order and publishes summaries before dispatch', async () => {
    const run = vi.fn(async () => ({ ok: true, output: { entries: [] } }));
    const wire = new StudioMonitor({ name: 'test', mode: 'live', run });
    const statuses: string[] = [];
    wire.subscribe(() => statuses.push(wire.state().calls.map(c => c.status).join(',')));
    const form = createFormService(wire.liveKernel());
    wire.control('pause');
    const first = form.catalog({ ...scope, databaseId: 'first' });
    const catalog = form.catalog(scope);
    const { calls, formMode } = wire.state();
    expect(formMode).toBe('Absolute Form');
    expect(calls.map(c => c.mode)).toEqual(['live', 'live']);
    expect(calls[0]).not.toHaveProperty('request');
    expect(wire.detail(calls[0].key)?.run.request.input).toMatchObject({ op: 'catalog', databaseId: 'first' });
    expect(wire.detail(calls[1].key)?.trace).toBeUndefined();
    expect(() => wire.control('clear')).toThrow(/pending/);
    wire.control('step');
    await first;
    expect(run).toHaveBeenCalledOnce();
    expect(wire.state().paused).toBe(true);
    expect(statuses).toContain('running,held');
    expect(statuses).toContain('returned,held');
    wire.control('resume');
    await catalog;
    expect(run).toHaveBeenCalledTimes(2);
    expect(wire.detail(calls[1].key)?.trace).toHaveLength(2);
    expect(wire.state().paused).toBe(false);
  });

  it('replays a refusal locally and traces an adapter exception separately', async () => {
    const refusal = { ok: false, error: { message: 'Scope unavailable' } };
    const run = vi.fn(async () => refusal).mockRejectedValueOnce(new Error('unreachable'));
    const wire = new StudioMonitor({ name: 'test', mode: 'live', run });
    const form = createFormService(wire.liveKernel());
    await expect(form.catalog(scope)).rejects.toThrow('unreachable');
    await form.catalog(scope);
    const [failed, refused] = wire.state().calls;
    expect(failed.status).toBe('threw');
    expect(() => wire.control('replay', failed.key)).toThrow();
    expect(refused.status).toBe('refused');
    expect(await wire.control('replay', refused.key)).toEqual(refusal);
    expect(run).toHaveBeenCalledTimes(2);
    expect(wire.state().calls[2]).toMatchObject({
      status: 'refused', mode: 'replay', origin: { mode: 'live', traceId: wire.detail(refused.key)?.run.traceId },
    });
  });

  it('cancels a selected request and keeps held requests during history rotation', async () => {
    const wire = new StudioMonitor({ name: 'test', run: async () => ({ ok: false, error: { message: 'Unavailable' } }) });
    const form = createFormService(wire.liveKernel());
    wire.control('pause');
    const pending = Array.from({ length: 32 }, () => form.catalog(scope));
    const [first, second] = wire.state().calls;
    await expect(form.catalog(scope)).rejects.toThrow(/pending/);
    wire.control('cancel', second.key);
    await expect(pending[1]).rejects.toThrow(/Cancelled/);
    expect(wire.detail(second.key)?.run.status).toBe('cancelled');
    const last = form.catalog(scope);
    expect(wire.detail(second.key)).toBeUndefined();
    expect(wire.detail(first.key)?.run.status).toBe('held');
    expect(wire.state().calls).toHaveLength(32);
    wire.control('resume');
    await Promise.all([pending[0], ...pending.slice(2), last]);
    wire.control('clear');
    expect(wire.state().calls).toEqual([]);
  });

  it('shares controls only within a connected browser and cancels on last disconnect', async () => {
    const first = connectMonitor(undefined, () => {});
    const second = connectMonitor(first.id, () => {});
    const separate = connectMonitor('unrecognized', () => {});
    expect(separate.id).not.toBe('unrecognized');
    const wire = first.session;
    wire.control('pause');
    const pending = createFormService(wire.liveKernel()).catalog(scope);
    first.close();
    expect(activeMonitor(first.id)).toBe(second.session);
    expect(second.session.state().paused).toBe(true);
    expect(separate.session.state().calls).toEqual([]);
    second.close();
    await expect(pending).rejects.toThrow(/disconnected/);
    expect(activeMonitor(first.id)).toBeUndefined();
    expect(wire.state().paused).toBe(false);
    separate.close();
  });

  it('only admits local Studio hosts', () => {
    expect(localHost('localhost:3001')).toBe(true);
    expect(localHost('127.0.0.1')).toBe(true);
    expect(localHost('localhost.example')).toBe(false);
    expect(localHost(null)).toBe(false);
  });
});
