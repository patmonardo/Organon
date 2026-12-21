import { afterEach, expect, it, vi } from 'vitest';
import { JobModel } from '@model/jobs';
import { GET } from '../(controller)/workbench/status/route';

const host = '127.0.0.1:3001';
const read = (name = host) => GET(new Request('http://' + name + '/workbench/status', { headers: { host: name } }));

afterEach(() => {
  vi.unstubAllEnvs();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

it('checks the server and the job socket independently without exposing their credentials or records', async () => {
  vi.stubEnv('ORGANON_APP_TOKEN', 'local-test');
  vi.stubEnv('ORGANON_APP_PORT', '8081');
  const fetch = vi.fn(async () => Response.json({ ok: true, op: 'version', data: { crate: 'gds', version: '0.2' } }));
  vi.stubGlobal('fetch', fetch);
  const snapshot = vi.spyOn(JobModel, 'snapshot').mockResolvedValue({
    ok: true, op: 'task.snapshot', data: {
      version: 1, pid: 12, omitted: 0, jobs: [
        { id: 'one', owner: 'private', task: 'sample', state: 'running', calls: 0, stage: null, stopRequested: false, events: [] },
      ],
    },
  });
  const response = await read();
  expect(response.headers.get('cache-control')).toBe('no-store');
  expect(await response.json()).toEqual({ kernel: 'connected', jobs: { active: 1, omitted: 0 } });
  expect(fetch).toHaveBeenCalledWith('http://127.0.0.1:8081/v0.3/version', expect.objectContaining({ method: 'GET' }));
  snapshot.mockRejectedValue(new Error('no socket'));
  expect(await (await read()).json()).toEqual({ kernel: 'connected', jobs: null });
  fetch.mockRejectedValue(new Error('connection refused'));
  expect(await (await read()).json()).toEqual({ kernel: 'unavailable', jobs: null });
});

it('skips local connections for a remote host', async () => {
  const socket = vi.spyOn(JobModel, 'snapshot');
  const fetch = vi.fn();
  vi.stubGlobal('fetch', fetch);
  vi.stubEnv('ORGANON_APP_TOKEN', 'local-test');
  expect(await (await read('remote.example')).json()).toEqual({ kernel: 'unconfigured', jobs: null });
  expect(socket).not.toHaveBeenCalled();
  expect(fetch).not.toHaveBeenCalled();
});

it('reports scoped resources and retained job outcomes independently in the session view', async () => {
  vi.stubEnv('ORGANON_APP_TOKEN', 'local-test');
  const session = async () => (await GET(new Request('http://' + host + '/workbench/status?view=session', {
    headers: { host },
  }))).json();
  let datasetSource = 'saved';
  const fetch = vi.fn(async (url: string) => url.endsWith('/version')
    ? Response.json({ ok: true, op: 'version', data: { crate: 'gds', version: '0.2' } })
    : Response.json({ ok: true, op: 'catalog', data: { version: 1, datasetSource, entries: [
      { type: 'operation', name: 'pagerank', operator: 'algo.pagerank', kind: 'algorithm', intension: null, modes: ['stream'], defaults: {} },
      ...(datasetSource === 'saved' ? [{ type: 'dataset', name: 'private', format: 'Parquet', columnCount: 7 }] : []),
      { type: 'graph', name: 'private', nodeCount: 4, relationshipCount: 3 },
      { type: 'model', name: 'groups', family: 'node_classification' },
    ] } }));
  vi.stubGlobal('fetch', fetch);
  const job = { owner: 'private', task: 'sample', stage: null, stopRequested: false, events: [] };
  const snapshot = vi.spyOn(JobModel, 'snapshot').mockResolvedValue({
    ok: true, op: 'task.snapshot', data: {
      version: 1, pid: 12, omitted: 2, jobs: [
        { ...job, id: 'two', state: 'running', calls: 0, gdsl: { version: 1, componentCount: 1, components: [
          { index: 0, component: 'pagerank', mode: 'stream', intension: null, requires: [] },
        ] } },
        { ...job, id: 'one', state: 'failed', calls: 3 },
      ],
    },
  });
  const result = await session();
  expect(result).toEqual({
    kernel: 'connected', version: '0.2',
    catalog: { algorithms: 1, analytic: 0, synthetic: 0, components: 0, graphs: 1, datasets: 1, recipes: 0, models: 1 },
    jobs: { active: 1, omitted: 2, succeeded: 0, failed: 1, canceled: 0, calls: 3,
      latest: { id: 'two', state: 'running', plan: ['pagerank'] } },
  });
  snapshot.mockRejectedValueOnce(new Error('no socket'));
  expect(await session()).toEqual({ ...result, jobs: null });
  datasetSource = 'unavailable';
  expect(await session()).toEqual({ ...result, catalog: { ...result.catalog, datasets: null } });
  fetch.mockRejectedValue(new Error('no server'));
  expect(await session()).toEqual({ kernel: 'unavailable', version: null, catalog: null, jobs: result.jobs });
});
