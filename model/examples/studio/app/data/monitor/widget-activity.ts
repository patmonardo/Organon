// Browser-only summaries. The Kernel Monitor owns the request and response.
export type Activity = {
  id: string;
  widget: string;
  event: string;
  detail: string;
  started: number;
} & ({ kind: 'Local' } | {
  kind: 'RPC';
  controller: string;
  status: 'pending' | 'returned' | 'failed';
  elapsed?: number;
});

export type ActivityChange =
  | { type: 'start'; entry: Activity }
  | { type: 'finish'; id: string; ok: boolean; elapsed: number }
  | { type: 'clear' };

export const activityLimit = 64;

export function widgetActivity(entries: readonly Activity[], change: ActivityChange): Activity[] {
  switch (change.type) {
    case 'clear': return [];
    case 'start': return [change.entry, ...entries.slice(0, activityLimit - 1)];
    case 'finish':
      // Completing an older action must never reorder events or undo Clear.
      return entries.map(entry => entry.id === change.id && entry.kind === 'RPC'
        ? { ...entry, elapsed: change.elapsed, status: change.ok ? 'returned' : 'failed' }
        : entry);
  }
}

// Follow the newest event when a selection expires. Only an RPC can own Kernel calls.
export function activitySelection<Call extends { activityId?: string }>(
  events: readonly Activity[], calls: readonly Call[], selected: string,
) {
  const current = events.find(event => event.id === selected) ?? events[0];
  const exchanges = current?.kind === 'RPC' ? calls.filter(call => call.activityId === current.id) : [];
  const rpc = events.filter(event => event.kind === 'RPC').length;
  return { current, exchanges, rpc, local: events.length - rpc };
}
