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
