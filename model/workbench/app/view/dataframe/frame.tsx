'use client';

import clsx from 'clsx';
import type { ReactNode } from 'react';

type Field = { name: string; dtype: string };
type Cell = string | number | boolean | null;
type FrameProps = {
  label: string;
  columns: readonly Field[];
  rows: readonly Record<string, Cell>[];
  rowLabels?: readonly string[];
  rowHeading?: string;
  index: number;
  column: number;
  select: (row: number, column: number) => void;
};

// The host owns selection. A graph trace and an arithmetic lesson can both
// follow a cell without this table knowing what either host does with it.
export function FrameTable({ label, columns, rows, rowLabels, rowHeading, index, column, select }: FrameProps) {
  return <div className="overflow-x-auto">
    <table aria-label={label} className="w-full text-left text-sm tabular-nums">
      <thead><tr>
        {rowLabels && <th scope="col" className="pr-2 text-xs font-medium text-slate-500">{rowHeading}</th>}
        {columns.map((field, j) => <th key={field.name} scope="col"
          className={clsx('px-2 pb-2 font-medium', j === column && 'text-blue-700')}>
          {field.name}<span className="block font-mono text-xs font-normal">{field.dtype}</span>
        </th>)}
      </tr></thead>
      <tbody>{rows.map((row, i) => <tr key={i} className={clsx('border-t border-slate-100', i === index && 'bg-blue-50')}>
        {rowLabels && <th scope="row" className="pr-2 text-xs font-medium text-slate-600">{rowLabels[i]}</th>}
        {columns.map(({ name }, j) => {
          const value = row[name];
          return <td key={name}>
            <button type="button" aria-label={name + ' ' + String(value) + ', row ' + (i + 1)}
              className="w-full rounded-md p-2 text-left font-mono hover:bg-blue-100 aria-pressed:bg-blue-700 aria-pressed:text-white"
              aria-pressed={i === index && j === column} onClick={() => select(i, j)}>
              {value === null ? <span className="italic">null</span> : String(value)}
            </button>
          </td>;
        })}
      </tr>)}</tbody>
    </table>
  </div>;
}

export function SeriesDetails({ field, children }: {
  field: Field & { distinct: number; nulls: number };
  children: ReactNode;
}) {
  return <div className="min-w-0 space-y-2 rounded-lg bg-slate-50 p-4 text-sm" aria-live="polite">
    <h3 className="font-semibold">Series · {field.name} <code className="font-normal text-slate-600">{field.dtype}</code></h3>
    <p>{field.distinct} distinct · {field.nulls} {field.nulls === 1 ? 'null' : 'nulls'}</p>
    {children}
  </div>;
}
