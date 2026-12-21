'use client';

import { useState } from 'react';
import Link from 'next/link';
import clsx from 'clsx';
import { ArrowLeftIcon, ArrowRightIcon, ArrowUturnLeftIcon, CheckCircleIcon, ExclamationTriangleIcon,
  FunnelIcon, IdentificationIcon, QueueListIcon } from '@heroicons/react/24/outline';
import type { Study } from '@data/schema/baseframe';
import { countWalks, measureWords, type Estimates, type MeasureDesign, type WalkDesign, type Walks } from '@model/metaframe-design';
import { Choices, lessons } from './baseframe';

const components = { Model: IdentificationIcon, Feature: FunnelIcon, Plan: QueueListIcon };
const hint = 'text-sm leading-6 text-slate-600';
const action = 'inline-flex items-center gap-1.5 text-sm font-medium text-blue-700 hover:underline';

function Part<T extends string | number>({ name, prompt, options, value, select }: {
  name: keyof typeof components; prompt: string; options: [T, string][];
  value: T; select: (value: T) => void;
}) {
  const Icon = components[name];
  return <div role="group" aria-label={name} className="min-w-0">
    <h2 className="flex items-center gap-2 text-lg font-semibold"><Icon className="size-5 text-cyan-300" />{name}</h2>
    <p className="my-2 text-sm text-slate-300">{prompt}</p>
    <div className="grid grid-cols-2 gap-1 rounded-lg bg-slate-950/75 p-1">
      {options.map(([option, label]) => <button type="button" key={option} onClick={() => select(option)}
        aria-pressed={value === option} className="rounded-md px-1.5 py-2 text-sm font-medium text-slate-300 hover:bg-slate-700 focus-visible:outline-white aria-pressed:bg-cyan-200 aria-pressed:text-slate-950">
        {label}
      </button>)}
    </div>
  </div>;
}

function Triad({ children, rule, reset }: { children: React.ReactNode; rule: string; reset: () => void }) {
  return <section aria-label="MetaFrame design" className="rounded-xl bg-slate-900 bg-[radial-gradient(#ffffff14_1px,transparent_1px)] bg-[size:14px_14px] p-4 text-white sm:p-6">
    <div className="grid items-end gap-4 lg:grid-cols-3 lg:gap-8">{children}</div>
    <div className="mt-4 flex items-center justify-between gap-3 border-t border-slate-700 pt-3 text-sm text-cyan-50">
      <p><span className="mr-2 font-medium text-cyan-300">Nāma</span>{rule}</p>
      <button type="button" onClick={reset} className="flex shrink-0 items-center gap-1 rounded text-xs text-slate-300 hover:text-white">
        <ArrowUturnLeftIcon className="size-3.5" />Reset
      </button>
    </div>
  </section>;
}

type Row = { cells: string[]; sources: number[] };
type Table = { columns: [string, string][]; rows: Row[] };

function Appearance({ title, table, selected, select, returned }: {
  title: string; table: Table; selected: number; select: (i: number) => void; returned?: boolean;
}) {
  return <div className="min-w-0">
    <h3 className="flex items-center justify-between gap-1 text-sm font-semibold">{title}
      <span className="text-xs font-normal text-slate-500">{table.rows.length} {table.rows.length === 1 ? 'row' : 'rows'}</span>
    </h3>
    <div className="mt-3 overflow-x-auto rounded-lg border border-slate-200">
      <table aria-label={title} className="w-full text-left font-mono text-xs sm:text-sm">
        <thead className="bg-slate-50"><tr>{table.columns.map(([name, type]) =>
          <th scope="col" key={name} className="px-1.5 py-2 font-medium sm:px-3">{name}
            <span className="block font-sans text-[0.7rem] font-normal text-slate-600">{type}</span>
          </th>)}</tr></thead>
        <tbody>{table.rows.map(({ cells, sources }, i) => {
          const active = sources.includes(selected);
          const next = sources[(sources.indexOf(selected) + 1) % sources.length];
          return <tr key={i} onClick={() => select(next)}
            className={clsx('h-11 cursor-pointer border-t border-slate-200 hover:underline',
            active && (returned ? 'bg-teal-50 text-teal-900' : 'bg-blue-50 text-blue-900'))}>
            {cells.map((text, j) => <td key={j} className="px-1.5 sm:px-3">
              {j ? text : <button type="button" aria-pressed={active} aria-label={title + ' row ' + (i + 1) + ', ' + text}
                className="min-h-10 text-left font-semibold underline decoration-dotted underline-offset-4">{text}</button>}
            </td>)}
          </tr>;
        })}</tbody>
      </table>
    </div>
  </div>;
}

// Each curve joins an actual source row to the row that retains its evidence.
function Threads({ rows, selected }: { rows: Row[]; selected: number }) {
  return <div aria-hidden className="flex justify-center lg:block lg:pt-[86px]">
    <ArrowRightIcon className="size-5 rotate-90 text-blue-600 lg:hidden" />
    <svg className="hidden w-full overflow-visible lg:block" height={44 * rows.length}>
      {rows.flatMap(({ sources }, j) => sources.map(i => {
        const start = i * 44 + 22;
        const end = j * 44 + 22;
        return <g key={i} fill="none" stroke={i === selected ? '#2563eb' : '#94a3b8'} strokeWidth={i === selected ? 2 : 1.25}>
          <path d={`M0 ${start} C40 ${start} 40 ${end} 80 ${end}`} />
          <circle cx="3" cy={start} r="3" fill="white" />
          <circle cx="77" cy={end} r="3" fill="white" />
        </g>;
      }))}
    </svg>
  </div>;
}

function Return({ input, output, selected, select, refusal, repair, suggestion, sentence, ground, path }: {
  input: Table; output: Table; selected: number; select: (i: number) => void;
  refusal: string | null; repair: () => void; suggestion: string;
  sentence: string; ground: string; path: string;
}) {
  return <section className="rounded-xl border border-slate-200 p-4 sm:p-6" aria-label="Return to BaseFrame">
    <div className="flex flex-wrap items-center justify-between gap-2">
      <h2 className="text-lg font-semibold">Return to BaseFrame</h2>
      <div role="status" className={clsx('flex items-center gap-1.5 text-sm font-medium', refusal ? 'text-amber-800' : 'text-teal-800')}>
        {refusal ? <><ExclamationTriangleIcon className="size-5" />Return refused</>
          : <><CheckCircleIcon className="size-5" />Typed realized set</>}
      </div>
    </div>
    <p className={hint}>{refusal ? 'Inspect the rows behind the refusal.' : 'Select a row on either side to follow its evidence.'}</p>
    <div className="my-5 grid gap-y-3 lg:grid-cols-[1fr_80px_1fr]">
      <Appearance title="Given Node" table={input} selected={selected} select={select} />
      {refusal ? <>
        <div className="grid place-items-center text-amber-700"><ExclamationTriangleIcon className="size-6" /></div>
        <div className="rounded-lg border border-amber-200 bg-amber-50 p-4 text-sm text-amber-950">
          <h3 className="font-semibold">No new Node</h3>
          <p className="my-2 leading-6">{refusal}</p>
          <button type="button" className={action} onClick={repair}>{suggestion}<ArrowRightIcon className="size-4" /></button>
        </div>
      </> : <>
        <Threads rows={output.rows} selected={selected} />
        <Appearance title="Returned Node" table={output} selected={selected} select={select} returned />
      </>}
    </div>
    <div className="rounded-lg bg-slate-50 p-4 text-sm leading-6" aria-live="polite">
      <h3 className="font-semibold">{sentence}</h3>
      <p className="text-slate-600">{ground}</p>
      <p className="mt-2 font-mono text-xs leading-5 text-blue-800">{path}</p>
    </div>
  </section>;
}

const initialWalk: WalkDesign = { unit: 'token', minimum: 2, plan: 'group' };

function WalkStudy({ rows }: { rows: Walks }) {
  const [design, change] = useState(initialWalk);
  const [selected, select] = useState(0);
  const { unit, minimum, plan } = design;
  const token = unit === 'token';
  const { output, refusal } = countWalks(rows, design);
  const focus = output.find(row => row.sources.includes(selected));
  const source = rows[selected];
  const label = token ? 'Token' : 'Walk';
  const key = token ? 'token' : 'token, first, lemma, second';
  return <>
    <Triad reset={() => { change(initialWalk); select(0); }}
      rule={`An observation is ${token ? 'a Token' : 'an ordered walk'}. It is supported if at least ${minimum === 1 ? 'one walk bears' : 'two walks bear'} its key.`}>
      <Part name="Model" prompt="What counts as one observation?" value={unit}
        options={[['token', 'Token'], ['walk', 'Ordered walk']]}
        select={unit => change({ ...design, unit })} />
      <Part name="Feature" prompt="Mark supported if witnessed by…" value={minimum}
        options={[[1, '≥ 1 walk'], [2, '≥ 2 walks']]}
        select={minimum => change({ ...design, minimum })} />
      <Part name="Plan" prompt="How should the rows return?" value={plan}
        options={[['group', 'Group by key'], ['keep', 'Keep walks']]}
        select={plan => change({ ...design, plan })} />
    </Triad>
    <Return selected={selected} select={select} refusal={refusal}
      suggestion="Group by Token" repair={() => change({ ...design, plan: 'group' })}
      input={{
        columns: [['token', 'String'], ['first', 'String'], ['lemma', 'String'], ['second', 'String']],
        rows: rows.map((r, i) => ({ cells: [r.token, r.first, r.lemma, r.second], sources: [i] })),
      }}
      output={{
        columns: [['key', label], ['walks', 'Count'], ['supported', 'Boolean']],
        rows: output.map(r => ({ cells: [r.key, String(r.count), String(r.supported)], sources: r.sources })),
      }}
      sentence={`Walk ${selected + 1} leaves “runs” (${source.token}) via ${source.first} and returns from “${source.lemma}” via ${source.second}.`}
      ground={token
        ? `Both walks name the same Token. Its two witnesses meet the threshold of ${minimum}. ${refusal ? 'Keeping both rows would count that Token twice.' : 'The returned row preserves both walks in its count.'}`
        : `Reversing the Links changes the key. Each ordered walk has one witness, so supported is ${focus?.supported}. Both Boolean values are valid.`}
      path={`Node → ${plan === 'group' ? 'group by' : 'window over'} (${key}) → count walks → supported = walks ≥ ${minimum} → ${refusal ? 'duplicate key' : 'one row per ' + label}`} />
  </>;
}

const initialMeasure: MeasureDesign = { measure: 'bits', field: 'p', plan: 'log' };

function MeasureStudy({ rows }: { rows: Estimates }) {
  const [design, change] = useState(initialMeasure);
  const [selected, select] = useState(0);
  const { measure, field, plan } = design;
  const { output, refusal } = measureWords(rows, design);
  const source = rows[selected];
  const bits = measure === 'bits';
  const formula = plan === 'read' ? field : `−log₂(${field})`;
  const total = rows.reduce((sum, row) => sum + row.count, 0);
  return <>
    <Triad reset={() => { change(initialMeasure); select(0); }}
      rule={bits ? 'The surprisal of a word is the negative base-two logarithm of its probability, measured in bits.'
        : 'The probability of a word is its share of all Token occurrences.'}>
      <Part name="Model" prompt="What does the value mean?" value={measure}
        options={[['bits', 'Surprisal'], ['p', 'Probability']]}
        select={measure => change({ ...design, measure })} />
      <Part name="Feature" prompt="Which Float64 supplies it?" value={field}
        options={[['p', 'p'], ['bits', 'bits']]}
        select={field => change({ ...design, field })} />
      <Part name="Plan" prompt="How should the value return?" value={plan}
        options={[['read', 'As given'], ['log', '−log₂(x)']]}
        select={plan => change({ ...design, plan })} />
    </Triad>
    <Return selected={selected} select={select} refusal={refusal}
      suggestion={bits ? 'Read bits directly' : 'Read p directly'}
      repair={() => change({ measure, field: measure, plan: 'read' })}
      input={{
        columns: [['word', 'String'], ['n', 'UInt32'], ['p', 'Float64'], ['bits', 'Float64']],
        rows: rows.map((r, i) => ({ cells: [r.word, String(r.count), String(r.probability), String(r.bits)], sources: [i] })),
      }}
      output={{
        columns: [['word', 'Word'], ['value', bits ? 'Bits' : 'Probability']],
        rows: output.map(r => ({ cells: [r.key, String(r.value)], sources: r.sources })),
      }}
      sentence={`“${source.word}” occurs ${source.count} ${source.count === 1 ? 'time' : 'times'} among ${total} Tokens.`}
      ground={`Token evidence · ${source.ids.join(', ')}. The observed probability is ${source.count}/${total} = ${source.probability}. Its surprisal is −log₂(${source.probability}) = ${source.bits} ${source.bits === 1 ? 'bit' : 'bits'}.`}
      path={`Node → read ${field} (Float64) → value = ${formula} → ${refusal ? 'incompatible measure' : bits ? 'Surprisal in bits' : 'Probability'}`} />
  </>;
}

export function MetaFrameDesign({ initial, walks, estimates }: {
  initial: Study; walks: Walks; estimates: Estimates;
}) {
  const [study, setStudy] = useState(initial);
  return <main className="mx-auto max-w-6xl space-y-5 text-slate-900">
    <header className="flex flex-wrap items-start justify-between gap-3">
      <div>
        <div className="flex flex-wrap items-center gap-3">
          <h1 className="text-2xl font-semibold tracking-tight">MetaFrame</h1>
          <span className="rounded-md bg-violet-50 px-2 py-1 text-xs font-medium text-violet-800">Speculative design</span>
        </div>
        <p className={hint}>What must a Form mean before it can return as a typed set?</p>
      </div>
      <Link href="/baseframe" className={action}><ArrowLeftIcon className="size-4" />BaseFrame</Link>
    </header>
    <div className="flex flex-wrap items-center justify-between gap-2">
      <Choices label="Study" options={lessons} value={study} select={setStudy} />
      <span className="text-xs text-slate-600">Source · Doctrine 034 &nbsp; / &nbsp; Return · browser simulation</span>
    </div>
    {study === 'walks' ? <WalkStudy rows={walks} /> : <MeasureStudy rows={estimates} />}
    <details className="rounded-xl border border-slate-200 px-5 py-4 text-sm leading-6 text-slate-600">
      <summary className="cursor-pointer font-medium text-slate-900">Rūpa and Nāma · What has changed?</summary>
      <p className="mt-3">Read the given BaseFrame as Rūpa. In this study the Model gives a vocabulary for naming what appears.
        A Feature says something in that vocabulary. The Plan gives the statement a consequence in the rows that return.</p>
      <p className="mt-2">{study === 'walks'
        ? 'Try keeping both walks under the Token Model. Then change only the Model to Ordered walk. The same rows now satisfy a different demand for identity.'
        : 'Try returning p as given under the Surprisal Model. Both columns are Float64. Only one already expresses the requested meaning.'}</p>
      <p className="mt-2">Only the source rows come from the Kernel recording. The rules here are proposals. A refusal leaves the source intact and withholds the simulated return.</p>
    </details>
  </main>;
}
