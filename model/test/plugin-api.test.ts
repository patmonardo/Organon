import { readFileSync } from 'node:fs';
import { expect, it, vi } from 'vitest';
import { z } from 'zod';
import { mockKernel, recordKernel, replayKernel } from '@organon/logic';
import { componentSources } from '../src/generator/application/idea';
import { apiName, bindOperation, operation, registerPlugins } from '../src/sdsl/plugin-api';
import { generator } from '../examples/studio/generator';
import { operations } from '../examples/studio/plugin-api';
import { inspectorReads } from '../examples/studio/app/api.generated';
import { application } from '../examples/studio/app/components';
import { StudioMonitor } from '../examples/studio/app/model/monitor';
import { studioApi } from '../examples/studio/app/model/plugin-api';
import response from '../../gds/fixtures/collections/form/form_pureform_shell_dispatch/02-form-response.json';

it('describes and validates every registered operation from the same API that Studio displays', async () => {
  const api = studioApi();
  const items = await api.generator.list({});
  expect(Object.keys(operations)).toEqual(application.components.map(c => c.id));
  expect(Object.keys(api)).toEqual(Object.keys(operations).map(apiName));
  expect(items.length).toBe(Object.values(operations).flatMap(Object.keys).length);
  for (const item of items) {
    const schemas = await api.generator.describe({ operation: item.id });
    expect(schemas.request).toHaveProperty('$schema');
    expect(schemas.response).toHaveProperty('$schema');
    expect(await api.generator.validate({ operation: item.id, payload: item.example })).toMatchObject({ valid: true });
  }
  const source = readFileSync(new URL('../examples/studio/app/api.generated.ts', import.meta.url), 'utf8');
  expect(source.slice(source.indexOf('\n') + 1)).toBe(await api.generator.source({}));
});

it('rejects incomplete inventories, invalid examples and ambiguous TypeScript names', () => {
  const idea = { id: 'studio', name: 'Studio', components: [generator] };
  expect(() => componentSources(idea, { api: {} })).toThrow(/Missing Plugin API/);
  expect(() => componentSources(idea, { api: operations })).toThrow(/Uninstalled Plugin API/);
  expect(() => registerPlugins({ 'frame-1': operations.shell, frame1: operations.shell })).toThrow(/duplicate/);
  expect(() => registerPlugins({ empty: {} })).toThrow(/Empty/);
  expect(() => registerPlugins({ shell: { read: { ...operations.shell.operations, example: { name: 1 } } } })).toThrow();
});

it('runs Zod checks before dispatch and rejects malformed responses', async () => {
  const schema = operation('Test', 'Echo an integer', z.int(), z.int(), 1);
  const handle = vi.fn(async () => 1.5);
  const call = bindOperation(schema, handle);
  await expect(call.fromJson('1')).rejects.toThrow();
  expect(handle).not.toHaveBeenCalled();
  await expect(call(1)).rejects.toThrow();
  expect(handle).toHaveBeenCalledOnce();
});

it('keeps browser reads explicit and validates without sending writes or controls', async () => {
  const monitor = new StudioMonitor();
  const api = studioApi({ monitor });
  const reads = inspectorReads(api);
  expect(reads.has('shell.operations')).toBe(true);
  expect(reads.has('dataframe.selection')).toBe(true);
  for (const name of ['suppliers.remove', 'formCatalog.saveCatalog', 'formCatalog.evaluate', 'monitor.control']) {
    expect(reads.has(name)).toBe(false);
  }
  expect(await api.generator.validate({ operation: 'monitor.control', payload: { command: 'pause' } }))
    .toMatchObject({ valid: true });
  expect(await api.monitor.state({})).toMatchObject({ paused: false });
  expect(await api.monitor.control({ command: 'pause' })).toMatchObject({ paused: true });
  expect(await reads.get('monitor.state')!({})).toMatchObject({ paused: true });
  expect(await api.generator.validate({ operation: 'shell.operations', payload: { name: 3 } }))
    .toMatchObject({ valid: false, issues: [{ path: 'name' }] });
  await expect(api.generator.describe({ operation: '__proto__' })).rejects.toThrow(/Unknown/);
});

it('uses the Record declaration for Supplier validation without opening a database', async () => {
  const { generator } = studioApi();
  const payload = { name: '  Acme ', email: 'A@example.org', address: '' };
  expect(await generator.validate({ operation: 'suppliers.create', payload })).toEqual({
    valid: true, value: { ...payload, name: 'Acme', email: 'a@example.org' },
  });
  expect(await generator.validate({ operation: 'suppliers.create', payload: { ...payload, id: 'injected' } }))
    .toMatchObject({ valid: false });
});

it('routes the GDSL request through the Agent and preserves its source and projection on replay', async () => {
  const port = recordKernel(mockKernel(() => ({ ok: true, output: response.data })));
  const api = studioApi({ kernel: port });
  const example = { ...operations['form-catalog'].evaluate.example, metadata: { source: 'test' } };
  expect(await api.generator.validate({ operation: 'formCatalog.evaluate', payload: example }))
    .toEqual({ valid: true, value: example });
  await expect(api.formCatalog.evaluate.fromJson({ ...example, graphName: null })).rejects.toThrow();
  expect(port.history()).toEqual([]);
  const result = await api.formCatalog.evaluate(example);
  expect(result).toMatchObject({ source: { mode: 'mock' }, ok: true, output: { run_report: { returnJudgment: null } } });
  expect(port.history()[0].request.input).toEqual(example);
  const replay = studioApi({ kernel: replayKernel(port.trace()) });
  expect(await replay.formCatalog.evaluate(example)).toEqual({ ...result, source: { port: 'replay', mode: 'replay' } });
  await expect(studioApi().formCatalog.evaluate(example)).rejects.toThrow(/Kernel port/);
});
