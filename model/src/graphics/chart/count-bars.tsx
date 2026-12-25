'use client';

// A controlled view of counts. Ordering, selection and the meaning of a click
// belong to the caller. A count of zero still has a selectable, labelled row.
export type CountBar<K extends string = string> = { id: K; label: string; count: number };

export function CountBars<K extends string>({ label, items, selected, onSelect }: {
  label: string;
  items: readonly CountBar<K>[];
  selected?: K;
  onSelect: (id: K) => void;
}) {
  const max = items.reduce((n, item) => Math.max(n, item.count), 1);
  return <div role="group" aria-label={label} className="space-y-1">
    {items.map(({ id, label, count }) =>
      <button key={id} type="button" aria-pressed={id === selected} onClick={() => onSelect(id)}
        className="relative flex w-full items-baseline justify-between gap-2 rounded-md px-2.5 py-1.5 text-left text-sm hover:ring-1 hover:ring-teal-500 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-700 aria-pressed:ring-2 aria-pressed:ring-teal-700">
        <span aria-hidden className="absolute inset-y-0 left-0 rounded-md bg-teal-100" style={{ width: count / max * 100 + '%' }} />
        <span className="relative min-w-0 font-medium text-teal-950 [overflow-wrap:anywhere]">{label}</span>
        <span className="relative tabular-nums text-teal-900">{count.toLocaleString('en-US')}</span>
      </button>)}
  </div>;
}
