'use client';

import { useState } from 'react';
import { TagIcon } from '@heroicons/react/24/outline';
import type { LabelStudy } from '@data/schema/dataframe';
import { FrameTable } from './frame';

const steps = [
  ['raw', 'As entered', 'Each batch has a handwritten label. Spaces, capitals and accents can change which labels count together.'],
  ['trimmed', 'Trim spaces', 'Remove whitespace at the edges. The spaces around “Rye” disappear. Capitals still matter.'],
  ['lower', 'Lowercase', 'All three rye labels now match. Compare batches 4 and 5. Why are there still two groups for café?'],
  ['normalized', 'Normalize', 'Unicode NFC combines the e and its accent into é. The two café labels now count together.'],
] as const;
const fields = [
  { name: 'label', dtype: 'str' }, { name: 'chars', dtype: 'u32' }, { name: 'bytes', dtype: 'u32' },
];
const show = (label: string | null) => label === null ? null : '“' + label + '”';

export function LabelLesson({ data }: { data: LabelStudy }) {
  const [step, setStep] = useState(2);
  const [[row, column], select] = useState([4, 0]);
  const [key, , description] = steps[step];
  const { rows, groups, distinct } = data[key];
  const selected = rows[row];
  const code = [
    'let labels = batches.column("label")?;',
    step >= 1 && 'let labels = labels.str().strip_whitespace()?;',
    step >= 2 && 'let labels = labels.str().to_lowercase()?;',
    step >= 3 && 'let labels = labels.str().normalize(UnicodeForm::NFC)?;',
    'let counts = labels.value_counts(false, false, "batches", false)?;',
  ].filter(Boolean).join('\n');

  return <div className="space-y-4">
    <section className="rounded-2xl bg-slate-950 p-5 text-white sm:p-6">
      <p className="flex items-center gap-2 text-xs font-semibold tracking-widest text-teal-300 uppercase">
        <TagIcon className="size-4" /> At the bakery · Six labels
      </p>
      <h2 className="my-3 text-xl font-medium tracking-tight sm:text-2xl">Which labels belong together?</h2>
      <div role="group" aria-label="Cleaning stage" className="flex flex-wrap gap-2">
        {steps.map(([id, title], i) => <button type="button" key={id} onClick={() => setStep(i)} aria-pressed={step === i}
          className="rounded-lg bg-slate-800 px-3 py-2 text-sm font-medium hover:bg-slate-700 aria-pressed:bg-teal-300 aria-pressed:text-slate-950">
          <span aria-hidden="true" className="mr-2 font-mono">{i + 1}</span>{title}
        </button>)}
      </div>
      <p className="mt-4 text-sm leading-5 text-slate-200" aria-live="polite">{description}</p>
    </section>

    <section className="grid gap-3 lg:grid-cols-2">
      <div className="min-w-0 rounded-xl border border-slate-200 bg-white p-4">
        <h3 className="mb-3 font-semibold">One label per batch</h3>
        <FrameTable label="Batch labels" columns={fields} rows={rows.map(r => ({ ...r, label: show(r.label) }))}
          rowHeading="Batch" rowLabels={rows.map((_, i) => String(i + 1))}
          index={row} column={column} select={(i, j) => select([i, j])} />
      </div>
      <div className="min-w-0 rounded-xl border border-slate-200 bg-white p-4">
        <h3 className="flex justify-between gap-2 font-semibold">Batches per label
          <span className="text-sm font-medium text-slate-600">{distinct} groups</span>
        </h3>
        <div role="group" aria-label="Label counts" className="my-3 space-y-1">
          {groups.map(({ label, batches }) => {
            const first = rows.findIndex(r => r.label === label);
            const measurement = rows[first];
            return <button type="button" key={first} aria-pressed={label === selected.label}
              onClick={() => select([first, 0])}
              className="grid w-full grid-cols-[6rem_1fr_1.5rem] items-center gap-2 rounded-lg px-2 py-1.5 text-left text-sm hover:bg-slate-100 aria-pressed:bg-blue-50 aria-pressed:text-blue-800">
              <span className="whitespace-pre font-mono">{show(label) ?? <i>null</i>}</span>
              <span className="flex items-center gap-2">
                <span className="h-2.5 rounded-full bg-teal-500" style={{ width: (100 * batches / rows.length) + '%' }} />
                {label !== null && <span className="text-xs text-slate-600">{measurement.chars} chars</span>}
              </span>
              <strong className="text-right tabular-nums">{batches}</strong>
            </button>;
          })}
        </div>
        <p className="text-sm text-slate-600">Select a group to find its first batch. A missing label gets its own group.</p>
      </div>
    </section>

    <section className="grid gap-3 lg:grid-cols-2">
      <div className="min-w-0 space-y-2 rounded-xl bg-blue-50 p-4 text-sm text-blue-950" aria-live="polite">
        <h3 className="font-semibold">Batch {row + 1} · {show(data.raw.rows[row].label) ?? 'Missing label'}</h3>
        {selected.label === null ? <p>The label stays null at every step. Its length is unknown.</p> : <>
          <p>{selected.chars} Unicode characters · {selected.bytes} UTF-8 bytes</p>
          <div className="flex flex-wrap gap-1.5">
            {Array.from(selected.label, (char, i) => <span key={i} className="rounded-md bg-white p-2 text-center">
              <span className="block text-lg">{char === ' ' ? '␣' : char === '\u0301' ? '◌́' : char}</span>
              <code className="text-xs">U+{char.codePointAt(0)!.toString(16).toUpperCase().padStart(4, '0')}</code>
            </span>)}
          </div>
          <p>Each box shows one Unicode code point. A combining accent can share a visible letter with the character before it.</p>
        </>}
      </div>
      <div className="min-w-0 rounded-xl bg-slate-900 p-4 text-sm text-white">
        <h3 className="font-medium">In Rust</h3>
        <pre className="my-3 overflow-x-auto text-xs leading-6 text-teal-200"><code>{code}</code></pre>
        <p className="text-xs text-slate-300">Recorded by GDS with Polars {data.engine} · <code>dataframe_labels</code></p>
      </div>
    </section>
  </div>;
}
