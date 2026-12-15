import { mkdtemp, rm } from 'node:fs/promises';
import { createServer } from 'node:net';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { once } from 'node:events';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { JobController } from './jobs';

let directory: string;
beforeEach(async () => {
  directory = await mkdtemp(join(tmpdir(), 'organon-'));
  vi.stubEnv('ORGANON_TASK_SOCKET', join(directory, 'jobs.sock'));
});
afterEach(async () => {
  vi.unstubAllEnvs();
  await rm(directory, { force: true, recursive: true });
});

const job = {
  id: 'job-1', owner: 'example', task: 'pagerank', stage: 'compute',
  state: 'running', stopRequested: false, calls: 0,
  events: [{ sequence: 0, atMs: 0, observation: { event: 'job_begun' } }],
};
const snapshot = {
  ok: true, op: 'task.snapshot', data: { pid: 17, omitted: 0, version: 1, jobs: [job] },
};

async function serve(value: unknown) {
  const server = createServer(socket => socket.end(JSON.stringify(value)));
  server.listen(process.env.ORGANON_TASK_SOCKET);
  await once(server, 'listening');
  return server;
}

it('reads the same execution as a validated snapshot and observed Agent fact', async () => {
  const server = await serve(snapshot);
  try {
    const response = await JobController.snapshot();
    expect(response.headers.get('Cache-Control')).toBe('no-store');
    expect(await response.json()).toEqual(snapshot);
    const agent = await (await JobController.snapshot('agent')).json();
    expect(agent.context.facts).toMatchObject([
      { id: 'task.JobStatus:17/job-1', provenance: 'observed', value: job },
    ]);
  } finally {
    server.close();
  }
});

it('distinguishes a missing daemon from an empty job table', async () => {
  expect((await JobController.snapshot()).status).toBe(503);
  const server = await serve({ ...snapshot, data: { ...snapshot.data, jobs: [] } });
  try {
    const response = await JobController.snapshot();
    expect(response.status).toBe(200);
    expect((await response.json()).data.jobs).toEqual([]);
  } finally {
    server.close();
  }
});

it('rejects an unknown job state without exposing the response', async () => {
  const server = await serve({ ...snapshot, data: { ...snapshot.data, jobs: [{ ...job, state: 'unknown' }] } });
  try {
    const response = await JobController.snapshot();
    expect(response.status).toBe(502);
    expect((await response.json()).error.code).toBe('INVALID_SNAPSHOT');
  } finally {
    server.close();
  }
});
