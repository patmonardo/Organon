'use client';

import { useState } from 'react';
import { CheckCircleIcon, CodeBracketIcon, ArrowRightIcon, ArrowLeftIcon } from '@heroicons/react/24/outline';
import clsx from 'clsx';
import type { Studies, Study } from '@data/schema/baseframe';
import type { doctrineReading } from '@model/doctrine';
import { DoctrineHelp } from './doctrine';

export const lessons = { walks: 'Token and Lemma', surprisal: 'Unigram surprisal' };
const panels = { query: 'GQL notation', authored: 'Authored plan', optimized: 'Optimized plan' };
export function Choices<T extends string>({ label, options, value, select }: {
  label: string; options: Record<T, string>; value: T; select: (option: T) => void;
}) {
  return <div role="group" aria-label={label} className="flex flex-wrap gap-1 rounded-lg bg-slate-100 p-1">
    {(Object.keys(options) as T[]).map(key =>
      <button key={key} type="button" aria-pressed={value === key} onClick={() => select(key)}
        className={clsx('rounded-md px-3 py-2 text-sm font-medium', value === key
          ? 'bg-white text-blue-700 shadow-sm' : 'text-slate-600 hover:text-slate-950')}>
        {options[key]}
      </button>)}
  </div>;
}

type Selection = { index: number; select: (index: number) => void };
const card = 'min-w-0 rounded-xl border border-slate-200 bg-white p-5';
const selected = 'border-blue-500 bg-blue-50 ring-1 ring-blue-500';
const idle = 'border-slate-200 bg-white hover:border-blue-400';

// The arrows show traversal. The graph stores all three relationships from Token to Lemma.
export function Walks({ data, index, select }: Selection & { data: Studies['walks'] }) {
  const row = data.rows[index];
  const token = data.nodes.find(n => n.id === row.token)!;
  const lemma = data.nodes.find(n => n.id === row.lemma)!;
  const other = data.links.find(l => l.source !== row.token)!;
  const secondToken = data.nodes.find(n => n.id === other.source)!;
  const links = [...data.links.filter(l => l.source === row.token), other];
  return <>
    <section className={card}>
      <h2 className="font-semibold">Walk through the graph</h2>
      <p className="mt-1 text-sm text-slate-600">Follow HAS_LEMMA out and back to the same Token.</p>
      <svg viewBox="0 0 420 212" role="img" className="mx-auto block w-full max-w-md"
        aria-label={token.form + ' to ' + lemma.form + ' via ' + row.first + ', back via ' + row.second}>
        {links.map((link, i) => {
          const out = link.id === row.first;
          const back = link.id === row.second;
          const color = out ? '#1d4ed8' : back ? '#0f766e' : '#94a3b8';
          const y = [32, 101, 163][i];
          const path = ['M115 59 Q205 -9 305 59', 'M115 77 Q205 138 305 77', 'M115 174 Q230 190 305 94'][i];
          return <g key={link.id}>
            <path d={path} fill="none" stroke={color} strokeWidth="2" strokeDasharray={back || out ? undefined : '5 5'} />
            <g transform={'translate(210 ' + y + ')'}>
              <rect x="-28" y="-14" width="56" height="28" rx="14" fill={out || back ? color : '#e2e8f0'} />
              <text textAnchor="middle" y="5" fill={out || back ? 'white' : '#475569'} fontSize="15" fontWeight="600">
                {back ? '← ' + link.id : link.id + ' →'}
              </text>
            </g>
          </g>;
        })}
        {[token, lemma, secondToken].map((node, i) =>
          <g key={node.id} transform={['translate(4 36)', 'translate(304 36)', 'translate(4 141)'][i]}>
            <rect width="112" height="62" rx="11" fill={i === 2 ? '#f8fafc' : '#eef5ff'}
              stroke={i === 2 ? '#cbd5e1' : '#93c5fd'} />
            <text x="56" y="23" textAnchor="middle" fontSize="13" fill="#475569">{node.label} · {node.id}</text>
            <text x="56" y="46" textAnchor="middle" fontSize="18" fontWeight="600" fill="#0f172a">{node.form}</text>
          </g>)}
      </svg>
      <p className="text-sm leading-6 text-slate-600">Returning along <b>{other.id}</b> would lead to “{secondToken.form}”.
        It shares the Lemma but belongs to another Token.</p>
    </section>
    <section className={card}>
      <h2 className="font-semibold">Matching paths</h2>
      <p className="mt-1 text-sm text-slate-600">Select a row to trace its two Links.</p>
      <div className="my-5 space-y-2" role="group" aria-label="Matching paths">
        {data.rows.map((r, i) =>
          <button key={r.first} type="button" aria-pressed={i === index} onClick={() => select(i)}
            aria-label={'Out via ' + r.first + ', back via ' + r.second}
            className={clsx('flex w-full items-center justify-between rounded-lg border px-3 py-3.5 font-mono text-sm', i === index ? selected : idle)}>
            {r.token}
            <span className="flex gap-1 font-semibold text-blue-700">{r.first}<ArrowRightIcon className="w-4" /></span>
            {r.lemma}
            <span className="flex gap-1 font-semibold text-teal-700"><ArrowLeftIcon className="w-4" />{r.second}</span>
            {r.token}
          </button>)}
      </div>
      <h3 className="font-semibold">Two walks, one occurrence</h3>
      <p className="mt-1 text-sm leading-6 text-slate-600">
        Start at <b>{row.token}</b>, follow <b>{row.first}</b> to the Lemma, then
        return along <b>{row.second}</b>. Reusing the same Link would invalidate the match.
      </p>
    </section>
  </>;
}

export function Surprisal({ data, index, select }: Selection & { data: Studies['surprisal'] }) {
  const row = data.rows[index];
  const maxBits = Math.max(1, ...data.rows.map(r => r.bits));
  return <>
    <section className={card}>
      <h2 className="font-semibold">Source Tokens</h2>
      <p className="mt-1 text-sm text-slate-600">Select a Token to find every occurrence of its word.</p>
      <div className="my-5 grid grid-cols-4 gap-2">
        {data.tokens.map(t =>
          <button key={t.id} type="button" aria-pressed={row.ids.includes(t.id)}
            onClick={() => select(data.rows.findIndex(r => r.word === t.word))}
            className={clsx('rounded-lg border py-3 text-sm font-semibold', row.ids.includes(t.id) ? selected : idle)}>
            <span className="block font-mono text-xs font-normal text-slate-500">{t.id}</span>{t.word}
          </button>)}
      </div>
      <p className="text-sm leading-6 text-slate-600" aria-live="polite">
        <b>“{row.word}”</b> appears {row.count} {row.count === 1 ? 'time' : 'times'} in {data.tokens.length} Tokens.
        The observed probability is {row.probability}.
      </p>
      <p className="mt-2 font-mono text-sm text-blue-800">−log₂({row.count} / {data.tokens.length}) = {row.bits} {row.bits === 1 ? 'bit' : 'bits'}</p>
    </section>
    <section className={card}>
      <h2 className="font-semibold">Unigram surprisal</h2>
      <p className="mt-1 text-sm text-slate-600">Rarer words carry more information in this model.</p>
      <div className="mt-5 space-y-2">
        {data.rows.map((r, i) =>
          <button key={r.word} type="button" aria-pressed={i === index} onClick={() => select(i)}
            className={clsx('flex w-full items-center gap-3 rounded-lg border p-3 text-sm', i === index ? selected : idle)}>
            <span className="w-12 text-left font-medium">{r.word}</span>
            <span className="flex-1 overflow-hidden rounded bg-slate-100"><span className="block h-2 rounded bg-teal-600"
              style={{ width: 100 * r.bits / maxBits + '%' }} /></span>
            <span className="w-12 text-right tabular-nums">{r.bits} {r.bits === 1 ? 'bit' : 'bits'}</span>
          </button>)}
      </div>
    </section>
  </>;
}

function PlanInspector({ query, plan }: { query: string; plan: Studies[Study]['plan'] }) {
  const [panel, setPanel] = useState<keyof typeof panels>('query');
  return <section className={card}>
    <div className="flex flex-wrap items-center justify-between gap-3">
      <h2 className="font-semibold">Query and Polars plan</h2>
      <Choices label="Plan view" options={panels} value={panel} select={setPanel} />
    </div>
    <p className="my-3 text-sm text-slate-600">{panel === 'query'
      ? 'This notation explains a recorded Rust query. The one-hop Analytics GQL browser supports a smaller set of patterns.'
      : 'Polars output from the recorded Path. Compare which columns and filters reach each scan.'}</p>
    <pre aria-label={panels[panel]} tabIndex={0}
      className="max-h-96 overflow-auto whitespace-pre-wrap [overflow-wrap:anywhere] rounded-lg bg-slate-950 p-4 text-xs leading-6 text-slate-100">{panel === 'query' ? query : plan[panel]}</pre>
    <Replay plan={plan} />
  </section>;
}

export function Replay({ plan }: { plan: Studies[Study]['plan'] }) {
  const matches = plan.result === plan.replay;
  return <details className="mt-4 text-sm">
      <summary className="cursor-pointer font-medium">
        {matches && <CheckCircleIcon className="mr-1 inline size-5 text-teal-700" />}
        Path replay · {matches ? 'Fingerprints match' : 'Fingerprints differ'}
      </summary>
      <p className="mt-3 text-slate-600">Rust collected the saved query plan again and compared the two result tables.
        The original bindings come from the first run.</p>
      <dl className="mt-2 grid grid-cols-[auto_1fr] gap-2 text-xs">
        <dt>Result</dt><dd className="break-all font-mono">{plan.result}</dd>
        <dt>Replay</dt><dd className="break-all font-mono">{plan.replay}</dd>
      </dl>
    </details>;
}

export function BaseFrameView({ studies, notation, reading }: {
  studies: Studies; notation: Record<Study, string>; reading: ReturnType<typeof doctrineReading>;
}) {
  const [study, setStudy] = useState<Study>('walks');
  const [index, setIndex] = useState(0);
  return <section id="studies" aria-label="Recorded BaseFrame studies" className="scroll-mt-4 space-y-5">
    <header className="flex flex-wrap items-center justify-between gap-3 border-t border-slate-200 pt-5">
      <div>
        <p className="text-xs font-semibold uppercase tracking-wider text-blue-700">BaseFrame · Recorded studies · Exemplar 034</p>
        <h2 className="mt-1 text-lg font-semibold">What counts as an observation?</h2>
      </div>
      <div className="flex flex-wrap items-center gap-4 text-sm">
        <DoctrineHelp reading={reading} />
        <a className="flex items-center gap-1.5 text-blue-700 hover:underline" href={'/analytics/context?study=' + study + '&row=' + index}>
          <CodeBracketIcon className="size-4" />Agent context
        </a>
      </div>
    </header>
    <div className="flex flex-wrap items-center justify-between gap-3">
      <Choices label="Study" options={lessons} value={study} select={value => { setStudy(value); setIndex(0); }} />
      <p className="text-sm text-slate-600">Explore Node, Link and Path through two recorded Kernel queries.</p>
    </div>
    <div className="grid gap-5 lg:grid-cols-2">
      {study === 'walks'
        ? <Walks data={studies.walks} index={index} select={setIndex} />
        : <Surprisal data={studies.surprisal} index={index} select={setIndex} />}
    </div>
    <PlanInspector key={study} query={notation[study]} plan={studies[study].plan} />
  </section>;
}
