import { readFileSync } from 'node:fs';
import { expect, it, vi } from 'vitest';
import { z } from 'zod';
import { mockKernel, recordKernel, replayKernel } from '@organon/logic';
import { componentSources } from '../src/generator/application/idea';
import { apiName, bindOperation, operation, registerPlugins } from '../src/sdsl/plugin-api';
import { pluginApiSource } from '../src/generator/plugin-api';
import { shell } from '../examples/studio/shell';
import { operations } from '../examples/studio/plugin-api';
import { inspectorReads } from '../examples/studio/app/api.generated';
import { application } from '../examples/studio/app/components';
import { StudioMonitor } from '../examples/studio/app/server/monitor';
import { studioApi } from '../examples/studio/app/server/plugin-api';
import response from '../../gds/fixtures/collections/form/form_pureform_shell_dispatch/02-form-response.json';

it('keeps registered contracts, examples and generated methods aligned with installed Plugins', () => {
  const api = studioApi();
  expect(Object.keys(operations)).toEqual(application.components.map(c => c.id));
  expect(Object.keys(api)).toEqual(Object.keys(operations).map(apiName));
  expect(api).not.toHaveProperty('generator');
  for (const [plugin, methods] of Object.entries(operations)) {
    for (const [name, contract] of Object.entries(methods)) {
      expect(api).toHaveProperty([apiName(plugin), name, 'fromJson'], expect.any(Function));
      expect(z.toJSONSchema(contract.request, { io: 'input' })).toHaveProperty('$schema');
      expect(z.toJSONSchema(contract.response, { io: 'input' })).toHaveProperty('$schema');
      expect(contract.request.safeParse(contract.example).success).toBe(true);
    }
  }
  const source = readFileSync(new URL('../examples/studio/app/api.generated.ts', import.meta.url), 'utf8');
  expect(source.slice(source.indexOf('\n') + 1)).toBe(pluginApiSource(operations));
});

it('rejects incomplete inventories, invalid examples and ambiguous TypeScript names', () => {
  const idea = { id: 'studio', name: 'Studio', components: [shell] };
  expect(() => componentSources(idea, { api: {} })).toThrow(/Missing Plugin API/);
  expect(() => componentSources(idea, { api: operations })).toThrow(/Uninstalled Plugin API/);
  for (const id of ['supplier-dashboard', 'frame1', 'Frame', 'supplierDashboard', 'supplier_dashboard']) {
    expect(() => registerPlugins({ [id]: operations.shell })).toThrow(/Invalid/);
  }
  expect(() => registerPlugins({ empty: {} })).toThrow(/Empty/);
  expect(() => registerPlugins({ shell: { read: { ...operations.shell.operations, example: { name: 1 } } } })).toThrow();
});

it('generates local pages under their owner and protects the shared local namespace', () => {
  const child = { id: 'study', name: 'Study' };
  const generate = (...components: typeof child[]) => componentSources({
    id: 'studio', name: 'Studio', components: [{ ...shell, components }],
  }, { api: { shell: operations.shell } });
  const files = generate(child, { id: 'notes', name: 'Notes' });
  expect(files['app/(controller)/shell/study/page.ts']).toContain('ShellController.study(');
  expect(files['app/(controller)/shell/notes/page.ts']).toContain('ShellController.notes(');
  expect(files['app/model/study.ts']).toBeUndefined();
  expect(() => generate(child, child)).toThrow(/Duplicate/);
  expect(() => generate({ ...child, id: 'operations' })).toThrow(/share a Directory name/);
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

it('keeps inspector reads explicit and validates without sending writes or controls', async () => {
  const monitor = new StudioMonitor();
  const api = studioApi({ monitor });
  const reads = inspectorReads(api);
  expect(reads.has('shell.operations')).toBe(true);
  expect(reads.has('dataframe.selection')).toBe(true);
  for (const name of ['suppliers.remove', 'catalog.saveCatalog', 'catalog.evaluate', 'monitor.control']) {
    expect(reads.has(name)).toBe(false);
  }
  expect(operations.monitor.control.request.safeParse({ command: 'pause' }).success).toBe(true);
  expect(await api.monitor.state({})).toMatchObject({ paused: false });
  expect(await api.monitor.control({ command: 'pause' })).toMatchObject({ paused: true });
  expect(await reads.get('monitor.state')!({})).toMatchObject({ paused: true });
  await expect(api.shell.operations.fromJson({ name: 3 })).rejects.toMatchObject({ issues: [{ path: ['name'] }] });
});

it('uses the Record declaration for Supplier validation without opening a database', () => {
  const { request } = operations.suppliers.create;
  const payload = { name: '  Acme ', email: 'A@example.org', address: '' };
  expect(request.parse(payload)).toEqual({ ...payload, name: 'Acme', email: 'a@example.org' });
  expect(request.safeParse({ ...payload, id: 'injected' }).success).toBe(false);
});

it('routes the GDSL request through the Agent and preserves its source and projection on replay', async () => {
  const port = recordKernel(mockKernel(() => ({ ok: true, output: response.data })));
  const api = studioApi({ kernel: port });
  const example = { ...operations.catalog.evaluate.example, metadata: { source: 'test' } };
  await expect(api.catalog.evaluate.fromJson({ ...example, graphName: null })).rejects.toThrow();
  expect(port.history()).toEqual([]);
  const result = await api.catalog.evaluate(example);
  expect(result).toMatchObject({ source: { mode: 'mock' }, ok: true, output: { run_report: { returnJudgment: null } } });
  expect(port.history()[0].request.input).toEqual(example);
  const replay = studioApi({ kernel: replayKernel(port.trace()) });
  expect(await replay.catalog.evaluate(example)).toEqual({ ...result, source: { port: 'replay', mode: 'replay' } });
  await expect(studioApi().catalog.evaluate(example)).rejects.toThrow(/Kernel port/);
});
