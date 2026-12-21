// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { JobsView } from './jobs';

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

function snapshot(pid: number, jobs: unknown[] = []) {
  return Response.json({
    ok: true, op: 'task.snapshot', data: { pid, omitted: 0, version: 1, jobs },
  });
}

it('freezes the confirmed snapshot even when a poll is in flight', async () => {
  const poll = Promise.withResolvers<Response>();
  const fetchSnapshot = vi.fn()
    .mockResolvedValueOnce(snapshot(17))
    .mockReturnValueOnce(poll.promise)
    .mockImplementation(() => Promise.resolve(snapshot(19)));
  vi.stubGlobal('fetch', fetchSnapshot);
  render(<JobsView />);
  await screen.findByText('TaskDaemon · PID 17');
  await waitFor(() => expect(fetchSnapshot).toHaveBeenCalledTimes(2), { timeout: 3000 });

  fireEvent.click(screen.getByRole('button', { name: 'Pause updates' }));
  poll.resolve(snapshot(18));
  expect(fetchSnapshot.mock.calls[1][1].signal.aborted).toBe(true);
  await screen.findByText('Paused');
  expect(screen.getByText('TaskDaemon · PID 17')).toBeTruthy();

  fireEvent.click(screen.getByRole('button', { name: 'Resume updates' }));
  await screen.findByText('TaskDaemon · PID 19');
});

it('shows the compiled order separately from observed calls and accepts older jobs', async () => {
  const job = {
    id: 'new', owner: 'example', task: 'graph', state: 'succeeded', stage: null,
    stopRequested: false, calls: 2, events: [],
  };
  const jobs = [{
    ...job,
    gdsl: {
      version: 1, componentCount: 2,
      components: [
        { index: 1, component: 'oculus.compile', mode: 'stream', intension: 'analytic', requires: [] },
        { index: 0, component: 'oculus.validate', mode: 'stream', intension: 'analytic', requires: [1] },
      ],
    },
    graphStore: {
      input: { nodes: 64, relationships: 0, estimatedBytes: 1024 },
      output: { nodes: 64, relationships: 0, estimatedBytes: 1536 },
    },
  }, { ...job, id: 'old', task: 'legacy' }];
  vi.stubGlobal('fetch', () => Promise.resolve(snapshot(17, jobs)));
  render(<JobsView />);
  const plan = await screen.findByRole('list', { name: 'Planned execution order' });
  expect(plan.children[0].textContent).toContain('#2oculus.compile');
  expect(plan.children[1].textContent).toContain('#1oculus.validate');
  expect(screen.getByText('stream · requires #2')).toBeTruthy();
  expect(screen.getByText('1 KiB')).toBeTruthy();
  expect(screen.getByText('1.5 KiB')).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: /legacy/ }));
  expect(screen.queryByText('Estimated graph memory')).toBeNull();
  fireEvent.change(screen.getByRole('searchbox'), { target: { value: 'oculus' } });
  expect(screen.getByText('oculus.compile')).toBeTruthy();
  expect(screen.queryByText('legacy')).toBeNull();
});
