'use client';

import { useState } from 'react';
import { ArrowDownIcon, ArrowUpRightIcon } from '@heroicons/react/24/outline';
import type { ReferralStudy } from '@model/referral-study';

export function ReferralPlanStudy({ study, panel = false }: { study: ReferralStudy; panel?: boolean }) {
  const [mode, choose] = useState<keyof ReferralStudy['cases']>('mutate');
  const current = study.cases[mode];
  const waits = current.requires.length > 0;
  return <section id="referral-plans" aria-label="Referral plan study"
    className="min-w-0 scroll-mt-4 space-y-4 text-sm leading-6 text-slate-900">
    <div>
      <p className="text-xs font-semibold uppercase tracking-widest text-blue-700">Recorded AppFrame previews</p>
      <h3 className="mt-2 text-xl font-semibold">{study.title}</h3>
      <p className="mt-2 text-slate-700">{study.principle}</p>
    </div>
    <div className="space-y-3 rounded-xl bg-slate-950 p-4 text-white">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <span className="text-xs font-medium text-slate-300">PageRank mode</span>
        <div role="group" aria-label="Recorded PageRank mode" className="flex rounded-lg bg-slate-800 p-1">
          {(['mutate', 'stream'] as const).map(value => <button key={value} type="button"
            aria-pressed={mode === value} onClick={() => choose(value)}
            className="rounded-md px-3 py-1 font-mono text-xs text-slate-200 hover:text-white aria-pressed:bg-white aria-pressed:text-blue-900">
            {value}
          </button>)}
        </div>
      </div>
      <div aria-live="polite" className="rounded-lg border border-slate-700 bg-slate-900 p-3">
        <div className="flex flex-wrap items-center justify-between gap-1">
          <strong>1 · PageRank</strong>
          <span className="text-xs text-sky-200">{mode === 'mutate' ? 'Writes rank' : 'Streams scores'}</span>
        </div>
        <div className="my-2 flex items-center gap-2 text-xs text-teal-200">
          {waits ? <ArrowDownIcon className="size-4" /> : <span className="w-4 border-t border-dashed" />}
          {waits ? 'WCC requires step 1' : 'No dependency'}
        </div>
        <div className="flex flex-wrap items-center justify-between gap-1">
          <strong>2 · WCC</strong>
          <code className="text-xs text-sky-200">requires = {JSON.stringify(current.requires)}</code>
        </div>
      </div>
      <p className="text-slate-200">{current.explanation}</p>
    </div>
    <details>
      <summary className="cursor-pointer font-medium text-blue-700">Inspect request and compiled plan</summary>
      <p className="mt-2 text-slate-700">The Kernel counts from zero. In the editor, <code>requires = [0]</code> means step 1 must finish first.</p>
      <pre tabIndex={0} className="mt-2 max-h-72 overflow-auto rounded-lg bg-slate-100 p-3 text-xs leading-5">
        {JSON.stringify({ request: current.request, gdsl: current.gdsl }, null, 2)}
      </pre>
      <p className="mt-2 break-all font-mono text-xs text-slate-500">gds/{study.fixture}</p>
      <p className="mt-1 break-all font-mono text-xs text-slate-500">gds/{study.reference}</p>
    </details>
    <p><strong>Try it yourself. </strong>{study.exercise}</p>
    {panel && <a href="/doctrine/shell?component=wcc#referral-plans" target="_blank" rel="noopener"
      className="inline-flex items-center gap-2 font-medium text-blue-700 hover:underline">
      Compare plans in Shell <ArrowUpRightIcon className="size-4" /><span className="sr-only"> (new tab)</span>
    </a>}
  </section>;
}
