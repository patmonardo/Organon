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

export function widgetActivity(entries: Activity[], change: ActivityChange): Activity[] {
  switch (change.type) {
    case 'clear': return [];
    case 'start': return [change.entry, ...entries.slice(0, 63)];
    case 'finish':
      // Completing an older action must never reorder events or undo Clear.
      return entries.map(entry => entry.id === change.id && entry.kind === 'RPC'
        ? { ...entry, elapsed: change.elapsed, status: change.ok ? 'returned' : 'failed' }
        : entry);
  }
}
