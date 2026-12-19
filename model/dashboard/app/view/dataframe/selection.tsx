'use client';

import { useState } from 'react';
import { FunnelIcon } from '@heroicons/react/24/outline';
import type { SelectionStudy } from '@data/schema/dataframe';
import { FrameTable } from './frame';

const comparisons = {
  gt_eq: ['≥', 'at least'], gt: ['>', 'more than'], eq: ['=', 'exactly'],
  neq: ['≠', 'a count other than'], lt: ['<', 'fewer than'], lt_eq: ['≤', 'at most'],
} as const;
type Method = keyof typeof comparisons;
type Action = 'filter' | 'remove';
const columns = [{ name: 'rolls', dtype: 'i64' }, { name: 'mask', dtype: 'bool' }];
const choice = 'min-w-10 rounded-lg bg-slate-800 px-3 py-2 text-sm font-medium hover:bg-slate-700 aria-pressed:bg-teal-300 aria-pressed:text-slate-950';
const panel = 'min-w-0 rounded-xl border border-slate-200 bg-white p-4';
const number = new Intl.NumberFormat('en-US', { maximumFractionDigits: 2 });

export function SelectionLesson({ data }: { data: SelectionStudy }) {
  const [method, setMethod] = useState<Method>('gt_eq');
  const [threshold, setThreshold] = useState(14);
  const [action, setAction] = useState<Action>('filter');
  const [[index, column], select] = useState([0, 1]);
  const sample = data.cases.find(c => c.threshold === threshold && c.method === method)!;
  const result = sample[action];
  const rows = data.rolls.map((rolls, i) => ({ rolls, mask: sample.mask[i] }));
  const positions = result.included.map(batch => data.batches.indexOf(batch));
  const verdict = sample.mask[index];
  const [symbol, phrase] = comparisons[method];
  const metrics = [
    ['Rows', result.rows, 'len()'],
    ['Known counts', result.known, 'count()'],
    ['Total rolls', result.total, 'sum()'],
    ['Mean per known batch', result.average === null ? '—' : number.format(result.average), 'mean()'],
  ];
  const code = [
    'let rolls = batches.column("rolls")?;',
    'let mask = rolls.' + method + '(' + threshold + '_i64)?;',
    'let selected = batches.' + action + '(&mask)?;',
    'let summary = selected.select(&[',
    '    len().alias("rows"), col("rolls").count().alias("known"),',
    '    col("rolls").sum().alias("total"), col("rolls").mean().alias("average"),',
    '])?;',
  ].join('\n');

  return <div className="space-y-4">
    <section className="rounded-2xl bg-slate-950 p-5 text-white sm:p-6">
      <p className="flex items-center gap-2 text-xs font-semibold tracking-widest text-teal-300 uppercase">
        <FunnelIcon className="size-4" /> At the bakery · Six batches
      </p>
      <h2 className="my-3 text-xl font-medium tracking-tight sm:text-2xl">
        Which batches had {phrase} {threshold}{method === 'neq' ? '' : ' rolls'}?
      </h2>
      <div className="flex flex-wrap gap-x-6 gap-y-3">
        <div role="group" aria-label="Comparison" className="flex flex-wrap gap-1.5">
          {(Object.keys(comparisons) as Method[]).map(key =>
            <button key={key} type="button" className={choice} onClick={() => setMethod(key)}
              aria-label={comparisons[key][1]} title={comparisons[key][1]} aria-pressed={key === method}>
              {comparisons[key][0]}
            </button>)}
        </div>
        <div role="group" aria-label="Rolls per batch" className="flex gap-1.5">
          {[14, 30].map(n => <button type="button" key={n} className={choice} onClick={() => setThreshold(n)}
            aria-pressed={n === threshold}>{n} rolls</button>)}
        </div>
        <div role="group" aria-label="Row selection" className="flex gap-1.5">
          <button type="button" className={choice} aria-pressed={action === 'filter'} onClick={() => setAction('filter')}>Keep matches</button>
          <button type="button" className={choice} aria-pressed={action === 'remove'} onClick={() => setAction('remove')}>Remove matches</button>
        </div>
      </div>
    </section>

    <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-[1.1fr_1fr_0.8fr]">
      <section className={panel}>
        <h3 className="font-semibold">1 · Compare each batch</h3>
        <p className="my-2 text-sm text-slate-600">The mask records each answer. Select a cell to follow that batch.</p>
        <FrameTable label="Batch comparisons" columns={columns} rows={rows} rowLabels={data.batches} rowHeading="Batch"
          index={index} column={column} select={(i, j) => select([i, j])} />
      </section>
      <section className={panel}>
        <h3 className="font-semibold">2 · {action === 'filter' ? 'Keep matches' : 'Remove matches'}</h3>
        <p className="my-2 text-sm text-slate-600">{action === 'filter'
          ? 'filter keeps only rows marked true. An unknown count falls out.'
          : 'remove drops only rows marked true. An unknown count stays in.'}</p>
        {result.rows === 0 ? <p className="rounded-lg bg-slate-50 p-4 text-sm">No batches match this comparison.</p> :
          <FrameTable label="Selected batches" columns={columns.slice(0, 1)} rows={positions.map(i => rows[i])}
            rowLabels={result.included} rowHeading="Batch" index={positions.indexOf(index)} column={0}
            select={i => select([positions[i], 0])} />}
      </section>
      <section className={panel + ' md:col-span-2 xl:col-span-1'} aria-live="polite">
        <h3 className="font-semibold">3 · Summarize</h3>
        <dl className="my-2 grid gap-2 sm:grid-cols-2 xl:grid-cols-1">
          {metrics.map(([label, value, method]) => <div key={label} className="flex items-center justify-between gap-2 border-b border-slate-100 py-1.5">
            <dt className="text-sm">{label}<code className="block text-xs text-slate-500">{method}</code></dt>
            <dd className="text-xl font-semibold tabular-nums">{value}</dd>
          </div>)}
        </dl>
        <p className="text-sm text-slate-600">{result.known === 0
          ? 'No known counts remain. The sum is zero and the mean is undefined.'
          : 'The mean divides the total by the number of known counts. Missing counts contribute nothing to either number.'}</p>
      </section>
    </div>

    <section aria-live="polite" className="rounded-xl bg-blue-50 px-4 py-3 text-sm text-blue-950">
      <strong>{data.batches[index]} · </strong>
      {verdict === null ? 'The count is missing, so the comparison is unknown.'
        : data.rolls[index] + ' ' + symbol + ' ' + threshold + ' is ' + verdict + '.'}
      {' '}{positions.includes(index) ? 'This batch stays in the result.' : 'This batch leaves the result.'}
    </section>
    <section className="min-w-0 rounded-xl bg-slate-900 p-4 text-sm text-white">
      <h3 className="font-medium">In Rust</h3>
      <pre className="my-3 overflow-x-auto text-xs leading-6 text-teal-200"><code>{code}</code></pre>
      <p>On a LazyFrame, express the same choice before collecting the rows.</p>
      <pre className="my-3 overflow-x-auto text-xs leading-6 text-teal-200"><code>{'batches.lazy().' + action +
        '(col("rolls").' + method + '(lit(' + threshold + '_i64))).collect_frame()?'}</code></pre>
      <p className="text-xs text-slate-300">Recorded by GDS with Polars {data.engine} · <code>dataframe_selection</code></p>
    </section>
  </div>;
}
