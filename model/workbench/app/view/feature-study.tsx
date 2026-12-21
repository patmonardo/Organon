'use client';

import { FeatureCheck } from './sml';
import { useState } from 'react';
import Link from 'next/link';
import clsx from 'clsx';
import { ArrowLeftIcon, ArrowPathIcon, ArrowRightIcon, CodeBracketIcon } from '@heroicons/react/24/outline';
import { featureCase, featureRow, type FeatureName, type FeatureRun, type FeatureStudy } from '@data/schema/feature-study';
import type { lesson as exemplar, exercise as reading } from '@model/feature-study';

// The positions are layout. The recording supplies the arrows and their states.
const nodes = {
  double: { x: 75, y: 64 },
  quad: { x: 270, y: 64 },
  plus: { x: 75, y: 228 },
  report: { x: 465, y: 146 },
};

function Network({ study, run, row, change }: {
  study: FeatureStudy; run: FeatureRun; row: ReturnType<typeof featureRow>; change: (feature: FeatureName) => void;
}) {
  return <div role="group" aria-label="Select a Feature to change its unit"
    className="relative mx-auto aspect-[540/292] w-full max-w-xl [container-type:inline-size]">
    <svg viewBox="0 0 540 292" aria-hidden="true" className="absolute inset-0 size-full">
      {study.links.map(({ feature, provider }) => {
        const from = nodes[provider];
        const to = nodes[feature];
        const x = from.x + 69;
        const end = to.x - 71;
        const y = to.y + (to.y === from.y ? 0 : from.y < to.y ? -22 : 22);
        const middle = (x + end) / 2;
        const active = run.admitted.includes(provider);
        return <g key={provider + feature} fill="none" strokeWidth="3" strokeLinecap="round" strokeLinejoin="round"
          stroke={active ? '#5eead4' : '#fdb66c'}>
          <path d={`M${x} ${from.y} C${middle} ${from.y} ${middle} ${y} ${end} ${y}`} strokeDasharray={active ? undefined : '6 7'} />
          <path d={`M${end - 9} ${y - 7} l9 7 -9 7`} />
        </g>;
      })}
    </svg>
    {study.order.map(feature => {
      const { x, y } = nodes[feature];
      const { left, right } = run.proposal.features.find(f => f.name === feature)!;
      const formula = left === right ? left + ' × 2' : left + ' + ' + right;
      const conflict = feature === run.conflict;
      const active = run.admitted.includes(feature);
      return <button type="button" key={feature} onClick={() => change(feature)}
        aria-pressed={conflict} style={{ left: x / 540 * 100 + '%', top: y / 292 * 100 + '%' }}
        className={clsx('absolute flex h-[38%] w-[26%] -translate-x-1/2 -translate-y-1/2 flex-col items-center justify-center rounded-[3cqw] border transition-colors hover:ring-2 hover:ring-white focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-white',
          active ? 'border-teal-300 bg-[#113b46] text-teal-200' : conflict ? 'border-rose-200 bg-rose-200 text-rose-950' : 'border-dashed border-amber-300 bg-[#382e32] text-amber-200')}>
        <span className={clsx('text-[clamp(13px,4cqw,21px)] font-semibold', !conflict && 'text-white')}>{feature}</span>
        <span className="text-[clamp(10px,3cqw,16px)]">{formula}</span>
        <span className="mt-[1cqw] text-[clamp(9px,2.6cqw,13px)] font-semibold uppercase tracking-wider">
          {active ? 'Gives ' + row[feature] : conflict ? 'Conflict' : 'Blocked'}
        </span>
      </button>;
    })}
  </div>;
}

function Output({ run, selected, inspect }: { run: FeatureRun; selected: number; inspect: (i: number) => void }) {
  return <section className="min-w-0 rounded-xl border border-slate-200 p-4 sm:p-5">
    <h2 className="font-semibold">What reached the table?</h2>
    <p className="mb-4 mt-1 text-sm text-slate-600">Select an input value to follow it through the graph.</p>
    <div className="overflow-x-auto">
      <table className="w-full text-center font-mono text-xs sm:text-sm">
        <caption className="sr-only">Recorded output</caption>
        <thead><tr>{run.columns.map(c =>
          <th scope="col" key={c.name} className="bg-slate-100 px-1.5 py-3 font-medium first:rounded-l-lg last:rounded-r-lg">{c.name}</th>)}</tr></thead>
        <tbody>{run.columns[0].values.map((value, index) => <tr key={index}
          className={clsx('border-b border-slate-100', selected === index && 'bg-teal-50')}>
          <th scope="row" className="py-1">
            <button type="button" aria-label={'Follow input ' + value} aria-pressed={selected === index} onClick={() => inspect(index)}
              className="size-9 rounded-lg text-blue-700 ring-1 ring-inset ring-slate-200 hover:bg-blue-50 aria-pressed:bg-teal-800 aria-pressed:text-white">
              {value}
            </button>
          </th>
          {run.columns.slice(1).map(c => <td key={c.name} className="font-semibold text-teal-800">{c.values[index]}</td>)}
        </tr>)}</tbody>
      </table>
    </div>
    <p className="mt-4 text-sm text-slate-600">{run.conflict
      ? 'A refused Feature produces no column. The remaining columns keep all three rows.'
      : 'Follow both branches. The report adds the results of quad and plus.'}</p>
  </section>;
}

function Grounds({ study, run }: { study: FeatureStudy; run: FeatureRun }) {
  return <section className="min-w-0 rounded-xl border border-slate-200 p-4 sm:p-5">
    <h2 className="font-semibold">What did the Plan predict?</h2>
    <p className="mb-4 mt-1 text-sm leading-6 text-slate-600">{!run.conflict
      ? 'Every mark agrees with the Model. Choose a Feature above to try a conflicting mark.'
      : run.downstream.length
        ? <>Losing <strong>{run.conflict}</strong> would also block <strong>{run.downstream.join(' and ')}</strong>.</>
        : <>No other Feature needs <strong>{run.conflict}</strong>. The refusal stops here.</>}</p>
    <ol className="space-y-3 text-sm">
      {study.order.map(feature => {
        const refusal = run.refusals.find(r => r.feature === feature);
        const providers = study.links.filter(l => l.feature === feature);
        const missing = run.blockedBy[feature];
        return <li key={feature} className="flex flex-wrap items-baseline justify-between gap-1.5">
          <code className="font-semibold">{feature}</code>
          <span className={clsx('rounded-md px-2 py-1 text-xs font-medium',
            !refusal ? 'bg-teal-50 text-teal-800' : missing ? 'bg-amber-50 text-amber-900' : 'bg-rose-50 text-rose-900')}>
            {missing ? 'Needs ' + missing : refusal ? 'Conflicting unit' :
              'Reads ' + (providers.map(l => l.column).join(' and ') || 'value')}
          </span>
        </li>;
      })}
    </ol>
    {run.refusals.length > 0 && <details className="mt-4 border-t pt-3 text-sm">
      <summary className="cursor-pointer font-medium text-blue-700">Read the Kernel’s grounds</summary>
      {run.refusals.toSorted((a, b) => study.order.indexOf(a.feature) - study.order.indexOf(b.feature))
        .map(r => <p key={r.feature} className="mt-3 leading-6"><strong>{r.feature}</strong> · {r.ground}</p>)}
    </details>}
  </section>;
}

export function FeatureInvestigation({ study, lesson, exercise, graphName }: {
  graphName?: string;
  study: FeatureStudy; lesson: typeof exemplar; exercise: typeof reading;
}) {
  const [key, choose] = useState('double');
  const [index, inspect] = useState(1);
  const run = featureCase(study, key)!;
  const row = featureRow(run, index);
  return <main className="mx-auto max-w-6xl space-y-5 text-slate-900 [overflow-wrap:anywhere]">
    <header className="flex flex-wrap items-center justify-between gap-2 text-sm font-medium text-blue-700">
      <Link href="/doctrine" className="inline-flex items-center gap-2 hover:underline">
        <ArrowLeftIcon className="size-4" />Doctrine
      </Link>
      <Link href="/doctrine?view=model" className="hover:underline">Build a Model →</Link>
      {graphName && <Link href="/analytics/gql?study=features" className="hover:underline">Query the Feature graph →</Link>}
      <a href={'/doctrine/features/context?conflict=' + key + '&input=' + row.value} className="inline-flex items-center gap-2 hover:underline">
        <CodeBracketIcon className="size-5" />Agent evidence
      </a>
    </header>
    <div className="grid items-center gap-4 rounded-2xl bg-[#101d36] p-4 text-white sm:p-7 xl:grid-cols-[.82fr_1.18fr]">
      <div>
        <p className="text-xs font-semibold uppercase tracking-widest text-teal-300">MetaFrame · Exemplar 038 · Recording</p>
        <h1 className="mt-3 text-3xl font-semibold tracking-tight sm:text-4xl">{exercise.question}</h1>
        <p className="mt-3 text-sm leading-6 text-slate-200">Each Feature should produce a count. Select one to mark it in seconds instead. Follow the arrows from each column to the Feature that reads it.</p>
        <div className="mt-4 flex flex-wrap items-center gap-3">
          <button type="button" onClick={() => choose('none')} disabled={!run.conflict}
            className="inline-flex items-center gap-2 rounded-lg bg-white px-3 py-2 text-sm font-semibold text-blue-950 hover:bg-teal-100 disabled:bg-slate-300">
            <ArrowPathIcon className="size-4" />Restore all
          </button>
          <span aria-live="polite" aria-atomic="true" className="text-sm text-teal-200">
            Input {row.value} · {run.admitted.length} of {study.order.length} admitted
          </span>
        </div>
      </div>
      <div className="bg-[radial-gradient(ellipse_at_center,#243958,transparent_75%)]">
        <Network study={study} run={run} row={row} change={choose} />
      </div>
    </div>
    {graphName ? <FeatureCheck graphName={graphName} key={key} recorded={run} study={study} /> :
      <p className="text-sm text-slate-600">Start <code>pnpm --filter dashboard-v4 workbench</code> to compare this recording with a live MetaFrame.</p>}
    <div className="grid gap-4 lg:grid-cols-2">
      <Grounds study={study} run={run} />
      <Output run={run} selected={index} inspect={inspect} />
    </div>
    <section className="space-y-3 border-t pt-5 text-sm">
      <h2 className="text-lg font-semibold">Why does the order change?</h2>
      <dl className="space-y-2">
        {([['Written', study.authored], ['Planned', study.order]] as const).map(([label, sequence]) =>
          <div key={label} className="flex flex-wrap gap-2">
            <dt className="w-16 py-1 text-slate-600">{label}</dt>
            <dd className="flex flex-wrap gap-2">{sequence.map(name =>
              <code key={name} className={clsx('rounded px-2 py-1 text-xs', name === 'quad' ? 'bg-violet-100 text-violet-800' : 'bg-slate-100')}>{name}</code>)}</dd>
          </div>)}
      </dl>
      <p className="max-w-3xl leading-6">We wrote <code>quad</code> first. It has to wait for <code>double</code>. The Plan can start with <code>plus</code> because it reads the original input.</p>
      <p className="max-w-3xl leading-6">{lesson.principle}</p>
      <details>
        <summary className="cursor-pointer font-medium text-blue-700">Exemplar 038 · Doctrine Markdown</summary>
        <pre tabIndex={0} className="mt-3 max-h-96 overflow-auto whitespace-pre-wrap rounded-lg bg-slate-50 p-4 text-xs leading-5">{lesson.text}</pre>
      </details>
      <p className="text-xs text-slate-600">Five Rust recordings · Replay the example from the Organon root</p>
      <code className="block rounded-lg bg-slate-100 p-3">cargo run --locked -p gds --example {exercise.example}</code>
      <Link href="/doctrine/documents" className="inline-flex items-center gap-2 font-medium text-blue-700 hover:underline">
        Compare a refused Feature with an open conclusion <ArrowRightIcon className="size-4" />
      </Link>
    </section>
  </main>;
}
