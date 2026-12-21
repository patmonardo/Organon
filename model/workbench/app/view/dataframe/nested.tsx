'use client';

import { useState } from 'react';
import { ShoppingBagIcon } from '@heroicons/react/24/outline';
import type { NestedStudy } from '@data/schema/dataframe';
import { FrameTable } from './frame';

const steps = [
  ['List', 'An order can hold any number of rolls. Even an empty list belongs to a row.'],
  ['Array', 'Count plain rolls first and seeded rolls second. Every order now has two positions, just like the price list.'],
  ['Struct', 'Give each count a name and add the total. The whole receipt fits in one cell.'],
  ['Unnest', 'Open the receipt into three columns. Every order keeps its place in the table.'],
] as const;
const columns = [
  [{ name: 'items', dtype: 'list[str]' }],
  [{ name: 'counts', dtype: 'array[u32, 2]' }],
  [{ name: 'receipt', dtype: 'struct[3]' }],
  ['plain', 'seeded', 'total'].map(name => ({ name, dtype: 'u32' })),
];
const list = (values: (string | number)[]) => '[' + values.join(', ') + ']';

export function NestedLesson({ data }: { data: NestedStudy }) {
  const [step, setStep] = useState(0);
  const [[row, column], select] = useState([0, 0]);
  const { rows, prices } = data;
  const { items, counts, receipt } = rows[row];
  const table = rows.map(order => {
    const { plain, seeded, total } = order.receipt;
    return {
      items: list(order.items), counts: list(order.counts),
      receipt: '{plain: ' + plain + ', seeded: ' + seeded + ', total: ' + total + '}',
      plain, seeded, total,
    };
  });
  const code = [
    'let items = orders.column("items")?;',
    ['let plain = items.list().count_matches("plain")?;',
      'let seeded = items.list().count_matches("seeded")?;',
      'let counts = orders.select(&[',
      '    concat_arr(&[lit(plain), lit(seeded)])?.alias("counts")',
      '])?.column("counts")?;'].join('\n'),
    ['let prices = GDSSeries::from("prices", &[' + prices[0] + '_u32, ' + prices[1] + '][..])',
      '    .reshape(&[1, 2])?;',
      'let total = counts.arr().dot(&prices)?;',
      'let receipt = counts.arr()',
      '    .to_struct_named(&["plain", "seeded"])?',
      '    .struct_().with_fields(vec![lit(total).alias("total")])?',
      '    .alias("receipt");'].join('\n'),
    'let table = receipt.struct_().unnest()?;',
  ];

  return <div className="space-y-4">
    <section className="rounded-2xl bg-slate-950 p-5 text-white sm:p-6">
      <p className="flex items-center gap-2 text-xs font-semibold tracking-widest text-teal-300 uppercase">
        <ShoppingBagIcon className="size-4" /> At the bakery · Customer orders
      </p>
      <h2 className="my-3 text-xl font-medium tracking-tight sm:text-2xl">How much does each order cost?</h2>
      <div role="group" aria-label="Order shape" className="grid grid-cols-2 gap-2 sm:flex sm:flex-wrap">
        {steps.map(([title], i) => <button type="button" key={title}
          onClick={() => { setStep(i); select([row, 0]); }} aria-pressed={step === i}
          className="rounded-lg bg-slate-800 px-3 py-2 text-sm font-medium hover:bg-slate-700 aria-pressed:bg-teal-300 aria-pressed:text-slate-950">
          <span aria-hidden="true" className="mr-2 font-mono">{i + 1}</span>{title}
        </button>)}
      </div>
      <p className="mt-4 text-sm leading-5 text-slate-200" aria-live="polite">{steps[step][1]}</p>
    </section>
    <section className="grid gap-3 lg:grid-cols-2">
      <div className="min-w-0 rounded-xl border border-slate-200 bg-white p-4 [&_td_button]:text-balance max-sm:[&_td_button]:text-xs">
        <h3 className="mb-3 font-semibold">One row per order</h3>
        <FrameTable label="Bakery orders" columns={columns[step]} rows={table}
          rowHeading="Order" rowLabels={rows.map((_, i) => String(i + 1))}
          index={row} column={column} select={(i, j) => select([i, j])} />
      </div>
      <div className="min-w-0 space-y-3 rounded-xl border border-slate-200 bg-white p-4" aria-live="polite">
        <h3 className="flex justify-between font-semibold">Order {row + 1}
          <span className="text-sm font-medium text-slate-600">{items.length === 1 ? '1 roll' : items.length + ' rolls'}</span>
        </h3>
        <div className="grid grid-cols-2 gap-2">
          {['Plain', 'Seeded'].map((name, i) => <div key={name} className="rounded-lg bg-slate-50 p-3">
            <p className="text-sm text-slate-600">{name} · ${prices[i]} each</p>
            <p className="mt-1 font-mono text-xl">{counts[i]}</p>
          </div>)}
        </div>
        <p className="rounded-lg bg-teal-50 p-3 font-mono text-teal-950">
          {counts[0]} × ${prices[0]} + {counts[1]} × ${prices[1]} = <strong>${receipt.total}</strong>
        </p>
        <p className="text-sm text-slate-600">{items.length
          ? 'The dot product pairs each count with its price and adds the two amounts.'
          : 'An empty order has two known counts of zero. Its total is zero.'}</p>
      </div>
    </section>
    <section className="min-w-0 rounded-xl bg-slate-900 p-4 text-sm text-white">
      <h3 className="font-medium">In Rust · {steps[step][0]}</h3>
      <pre className="my-3 overflow-x-auto text-xs leading-6 text-teal-200"><code>{code[step]}</code></pre>
      <p className="text-xs text-slate-300">Recorded by GDS with Polars {data.engine} · <code>dataframe_nested</code> · Series and replayed Plan agree</p>
    </section>
  </div>;
}
