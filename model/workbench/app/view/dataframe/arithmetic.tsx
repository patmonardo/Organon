'use client';

import { useState } from 'react';
import { TableCellsIcon } from '@heroicons/react/24/outline';
import type { ArithmeticStudy, NumericColumn } from '@data/schema/dataframe';
import { FrameTable, SeriesDetails } from './frame';

const operations = {
  floordiv: ['//', 'Full bags', 'How many bags can we fill?', 'Rolls per bag', 'Full bags'],
  rem: ['%', 'Leftovers', 'How many rolls are left over?', 'Rolls per bag', 'Loose rolls'],
  div: ['÷', 'Divide', 'How many bags, including fractions?', 'Rolls per bag', 'Bags'],
  add: ['+', 'Add', 'What if we bake a few more?', 'Extra rolls', 'Total rolls'],
  sub: ['−', 'Subtract', 'How many rolls remain after sales?', 'Rolls sold', 'Rolls remaining'],
  mul: ['×', 'Multiply', 'How many rolls in several batches?', 'Batches', 'Total rolls'],
} as const;
type Operation = keyof typeof operations;
const modes = {
  series: ['One column', 'Series', 'Use just the plain rolls. Pair each day with its own number.'],
  scalar: ['One number', 'Frame and scalar', 'Use the same number for every cell, across both varieties and all three days.'],
  broadcast: ['One per day', 'Frame and Series', 'Use one number per day for both varieties. This is called broadcasting.'],
  paired: ['Two tables', 'Frame and Frame', 'Pair the first column with the first, then the second with the second. Rows pair by position too.'],
} as const;
type Mode = keyof typeof modes;
const days = ['Mon', 'Tue', 'Wed'];

function Sample({ title, columns, index, column, select }: {
  title: string; columns: NumericColumn[]; index: number; column: number;
  select: (row: number, column: number) => void;
}) {
  const rows = days.map((_, i) => Object.fromEntries(columns.map(c => [c.name, c.values[i]])));
  return <section className="min-w-0 rounded-xl border border-slate-200 bg-white p-3 sm:p-4">
    <h3 className="mb-3 text-sm font-semibold">{title}</h3>
    <FrameTable label={title} columns={columns} rows={rows} rowLabels={days} rowHeading="Day"
      index={index} column={column} select={select} />
  </section>;
}

export function ArithmeticLesson({ data }: { data: ArithmeticStudy }) {
  const [operation, setOperation] = useState<Operation>('floordiv');
  const [mode, setMode] = useState<Mode>('broadcast');
  const [[index, column], setCell] = useState([0, 0]);
  const [symbol, , question, operand, result] = operations[operation];
  const left = mode === 'series' ? [data.rolls[0]] : data.rolls;
  const right = mode === 'paired' ? data.sizes : [{ ...data.sizes[0], name: 'daily' }];
  const rightIndex = mode === 'paired' ? column : 0;
  const output = data.results[operation][mode];
  const selected = output[column];
  const a = left[column].values[index];
  const b = mode === 'scalar' ? data.fixed : right[rightIndex].values[index];
  const answer = selected.values[index];
  const equation = days[index] + ' · ' + String(a) + ' ' + symbol + ' ' + b + ' = ' + String(answer);
  const select = (i: number, j: number) => setCell([i, j]);
  const method = mode === 'paired' ? operation + '_df' : operation;
  const rhs = mode === 'scalar' ? data.fixed + '_f64' : mode === 'paired' ? '&sizes' : '&daily';
  const code = [
    mode === 'series' && 'let plain = rolls.column("plain")?;',
    (mode === 'series' || mode === 'broadcast') && 'let daily = sizes.column("plain")?;',
    'let result = ' + (mode === 'series' ? 'plain' : 'rolls') + '.' + method + '(' + rhs + ')?;',
  ].filter(Boolean).join('\n');
  return <div className="space-y-5">
    <section className="rounded-2xl bg-slate-950 p-5 text-white sm:p-6">
      <p className="flex items-center gap-2 text-xs font-semibold tracking-widest text-teal-300 uppercase">
        <TableCellsIcon className="size-4" /> At the bakery · Three days
      </p>
      <h2 className="my-3 text-xl font-medium tracking-tight sm:text-2xl">{question}</h2>
      <div role="group" aria-label="Calculation" className="flex flex-wrap gap-2">
        {(Object.keys(operations) as Operation[]).map(key =>
          <button key={key} type="button" onClick={() => setOperation(key)} aria-pressed={operation === key}
            className="rounded-lg bg-slate-800 px-3 py-2 text-sm font-medium hover:bg-slate-700 aria-pressed:bg-teal-300 aria-pressed:text-slate-950">
            <span aria-hidden="true" className="mr-2 font-mono">{operations[key][0]}</span>{operations[key][1]}
          </button>)}
      </div>
    </section>

    <section aria-label="Operands" className="space-y-3">
      <div role="group" aria-label="How to pair the values" className="grid grid-cols-2 gap-2 lg:grid-cols-4">
        {(Object.keys(modes) as Mode[]).map(key =>
          <button key={key} type="button" aria-pressed={mode === key}
            onClick={() => { setMode(key); if (key === 'series') select(index, 0); }}
            className="rounded-xl border border-slate-200 px-3 py-2.5 text-left hover:border-blue-400 aria-pressed:border-blue-600 aria-pressed:bg-blue-50 aria-pressed:text-blue-800">
            <span className="block text-sm font-semibold">{modes[key][0]}</span>
            <span className="text-xs text-slate-600">{modes[key][1]}</span>
          </button>)}
      </div>
      <p className="text-sm leading-6 text-slate-600">{modes[mode][2]} Select any cell to follow it.</p>
      <div className="sticky top-0 z-10 rounded-lg bg-blue-700 px-3 py-2 text-sm font-medium text-white lg:hidden" aria-hidden="true">
        {selected.name} · {equation}
      </div>
      <div className="grid items-stretch gap-2 lg:grid-cols-[1fr_auto_1fr_auto_1fr]">
        <Sample title="Rolls baked" columns={left} index={index} column={column} select={select} />
        <span aria-hidden="true" className="place-self-center font-mono text-xl text-slate-500">{symbol}</span>
        {mode === 'scalar'
          ? <div className="flex flex-col items-center justify-center gap-1 rounded-xl border border-slate-200 p-4">
              <h3 className="text-sm font-semibold">{operand}</h3>
              <span className="text-3xl font-semibold text-blue-700">{data.fixed}</span>
              <span className="text-xs text-slate-600">Same for every cell</span>
            </div>
          : <Sample title={operand} columns={right} index={index} column={rightIndex}
              select={(i, j) => select(i, mode === 'paired' ? j : column)} />}
        <span aria-hidden="true" className="place-self-center font-mono text-xl text-slate-500">=</span>
        <Sample title={result} columns={output} index={index} column={column} select={select} />
      </div>
    </section>

    <section className="grid gap-3 lg:grid-cols-2">
      <SeriesDetails field={{ ...selected, distinct: new Set(selected.values).size,
        nulls: selected.values.filter(v => v === null).length }}>
        <p className="border-t border-slate-200 pt-2 text-base font-semibold text-blue-800">
          {equation}
        </p>
        <p>{a === null ? 'Wednesday’s seeded roll count is missing. A null input leaves the result unknown. It does not mean zero.'
          : operation === 'floordiv' || operation === 'rem'
            ? 'Pack ' + a + ' rolls in bags of ' + b + '. That gives ' + data.results.floordiv[mode][column].values[index] +
              ' full bags and ' + data.results.rem[mode][column].values[index] + ' left over.'
            : operation === 'div' ? 'These columns use f64, a number type that keeps fractions. Choose Full bags to count only complete bags.'
              : result + ' for ' + selected.name + ' on ' + days[index] + ' · ' + answer}</p>
      </SeriesDetails>
      <div className="min-w-0 rounded-xl bg-slate-900 p-4 text-sm text-white">
        <h3 className="font-medium">In Rust</h3>
        <pre className="my-3 overflow-x-auto text-xs leading-6 text-teal-200"><code>{code}</code></pre>
        <p className="text-xs leading-5 text-slate-300">Recorded by GDS with Polars {data.engine} · <code>dataframe_arithmetic</code></p>
      </div>
    </section>
  </div>;
}
