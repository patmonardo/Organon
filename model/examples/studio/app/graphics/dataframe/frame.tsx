'use client';

import clsx from 'clsx';
import { useState, type ReactNode } from 'react';
import { TableCellsIcon } from '@heroicons/react/24/outline';

import type { Cell, Profile } from '@sdk/sdsl/dataframe/schema';

type Field = Pick<Profile[number], 'name' | 'dtype'>;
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
  field: Profile[number];
  children: ReactNode;
}) {
  return <div className="min-w-0 space-y-2 rounded-lg bg-slate-50 p-4 text-sm" aria-live="polite">
    <h3 className="font-semibold">Series · {field.name} <code className="font-normal text-slate-600">{field.dtype}</code></h3>
    <p>{field.distinct} distinct · {field.nulls} {field.nulls === 1 ? 'null' : 'nulls'}</p>
    {children}
  </div>;
}

// Describe the selected Series from the displayed rows, excluding nulls.
function SeriesStats({ field, rows }: { field: Field; rows: FrameProps['rows'] }) {
  const values = rows.map(row => row[field.name]).filter(value => value !== null);
  if (!values.length) return null;
  if (field.dtype === 'bool') {
    const count = values.filter(Boolean).length;
    return <p>{count} true · {values.length - count} false</p>;
  }
  if (field.dtype === 'str') {
    const lengths = values.map(value => Array.from(String(value)).length);
    return <p>Length · min {Math.min(...lengths)} · max {Math.max(...lengths)}</p>;
  }
  const numbers = values.filter(value => typeof value === 'number');
  if (numbers.length !== values.length) return null;
  const mean = numbers.reduce((total, value) => total + value, 0) / numbers.length;
  return <p className="tabular-nums">Min {Math.min(...numbers)}{Number.isFinite(mean) && <> · Mean {Number(mean.toPrecision(8))}</>} · Max {Math.max(...numbers)}</p>;
}

export function FrameInspector({ frame, title, trace, describe }: {
  frame: { columns: Profile; rows: FrameProps['rows'] }; title: string;
  trace?: (row: number) => ReactNode;
  describe?: boolean;
}) {
  const [[i, j], select] = useState([0, 0]);
  const { columns, rows } = frame;
  const field = columns[j] ?? columns[0];
  const row = rows[i] ?? rows[0];
  return <div className="space-y-4">
    <div className="flex items-center justify-between gap-2">
      <h3 className="flex items-center gap-2 text-sm font-semibold"><TableCellsIcon className="size-4" />{title}</h3>
      <span className="text-xs text-slate-500">{rows.length} {rows.length === 1 ? 'row' : 'rows'} × {columns.length} {columns.length === 1 ? 'column' : 'columns'}</span>
    </div>
    <div className="max-h-72 overflow-auto">
      <FrameTable label={title} rows={rows} columns={columns} index={i} column={j} select={(a, b) => select([a, b])} />
    </div>
    {row && trace?.(i)}
    {row ? <SeriesDetails field={field}>
      {describe && <SeriesStats field={field} rows={rows} />}
      <p className="break-words border-t border-slate-200 pt-2 font-mono">Row {i + 1} · {JSON.stringify(row[field.name])}</p>
    </SeriesDetails> : <p className="text-sm text-slate-600">No rows in this DataFrame.</p>}
  </div>;
}
