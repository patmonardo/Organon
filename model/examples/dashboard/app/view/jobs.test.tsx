// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { JobsView } from './jobs';

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

function snapshot(pid: number) {
  return Response.json({
    ok: true, op: 'task.snapshot', data: { pid, omitted: 0, version: 1, jobs: [] },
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
