'use client';

import { useId, useState } from 'react';
import { PlayIcon } from '@heroicons/react/24/outline';
import { notation } from '@sdk/sdsl/baseframe';
import type { MetaFrameModel } from '@/controller/metaframe';
import {
  checkReadings, initialDesign, markTokens, matchTokens, metaFrame, operations, readings, type Design,
} from '@/model/metaframe-sets';
import { Choices } from '../baseframe/choices';
import { message } from '../operations';
import { Part, Triad } from './design';

type Extension = ReturnType<ReturnType<typeof metaFrame>['process']>;
type Evidence = Awaited<ReturnType<typeof checkReadings>>;
const panel = 'min-w-0 rounded-xl border border-slate-200 bg-white p-4 @3xl/studio:p-5';
const label = 'text-xs font-semibold uppercase tracking-widest text-slate-500';

function set(values: ReadonlySet<string>) {
  return values.size ? '{ ' + [...values].join(', ') + ' }' : '∅';
}

function Venn({ current, plan }: { current: NonNullable<Extension['current']>; plan: Design['plan'] }) {
  const clip = useId();
  const counts = [0, 0, 0, 0];
  for (const m of current.members) counts[Number(m.a) + 2 * Number(m.b)]++;
  const { keep } = operations[plan];
  const fill = (on: boolean) => on ? '#164e63' : '#e9f3f7';
  const sections = [
    { x: 88, key: 1, name: 'A only', on: keep(true, false) },
    { x: 190, key: 3, name: 'Both', on: keep(true, true) },
    { x: 292, key: 2, name: 'B only', on: keep(false, true) },
  ];
  return <svg viewBox="0 0 380 205" className="mx-auto block w-full max-w-[26rem]" role="img"
    aria-label={sections.map(s => s.name + ' ' + counts[s.key] + (s.on ? ' selected' : '')).join(', ') + ', neither ' + counts[0]}>
    <defs><clipPath id={clip}><circle cx="135" cy="99" r="91" /></clipPath></defs>
    <circle cx="135" cy="99" r="91" fill={fill(sections[0].on)} />
    <circle cx="245" cy="99" r="91" fill={fill(sections[2].on)} />
    <circle cx="245" cy="99" r="91" clipPath={'url(#' + clip + ')'} fill={fill(sections[1].on)} />
    <circle cx="135" cy="99" r="91" stroke="#0891b2" strokeWidth="1.5" fill="none" />
    <circle cx="245" cy="99" r="91" stroke="#0d9488" strokeWidth="1.5" fill="none" />
    {sections.map(({ x, key, name, on }) => <g key={key} fill={on ? 'white' : '#334155'} textAnchor="middle">
      <text x={x} y="97" fontSize="26" fontWeight="600">{counts[key]}</text>
      <text x={x} y="117" fontSize="12">{name}</text>
    </g>)}
    <text x="376" y="196" textAnchor="end" fontSize="12" fill="#475569">Neither · {counts[0]}</text>
  </svg>;
}

function Comparison({ stage, design }: { stage: Extension; design: Design }) {
  const symbol = operations[design.plan].symbol;
  const difference = stage.differences[0];
  const witnesses = stage.rows.filter(row => row.word === difference?.value);
  const ids = (field: 'a' | 'b') => witnesses.filter(t => t[field]).map(t => t.id).join(', ');
  return <section className={panel}>
    <h3 className="text-base font-semibold">{design.model === 'Mixed' ? 'Two well-typed alternatives' : 'Does the order matter?'}</h3>
    <p className="mt-1 text-sm text-slate-600">The function f maps each Token to its Word. Compare the two ways to obtain a set of Words.</p>
    <div className="my-3 grid gap-3 @3xl/studio:grid-cols-2">
      {([
        ['Token first', 'f[A ' + symbol + ' B]', stage.image],
        ['Word first', 'f[A] ' + symbol + ' f[B]', stage.words],
      ] as const).map(([title, expr, result]) =>
        <div key={title} className="rounded-lg bg-slate-50 p-3">
          <p className="flex flex-wrap justify-between gap-2 text-sm font-medium">{title}<code>{expr}</code></p>
          <p className="mt-2 font-mono text-sm text-cyan-900">{set(result)}</p>
        </div>)}
    </div>
    <p className="text-sm leading-6 text-slate-700">{difference
      ? <><strong className="text-amber-800">Different sets.</strong> For “{difference.value}”, A includes {ids('a')} and B includes {ids('b')}.
        {' '}Combining by Word lets distinct Tokens stand for the same member.</>
      : <><strong className="text-teal-800">Equal sets.</strong> {design.plan === 'union'
        ? 'Image preserves union. A Word needs a witness in either reading.'
        : 'Every Word has the same membership in both results for these readings.'}</>}</p>
  </section>;
}

function FunctionTrace({ stage, symbol }: { stage: Extension; symbol: string }) {
  const [key, choose] = useState<'a' | 'b' | 'selected'>('a');
  const trace = stage.traces[key];
  return <section className={panel}>
    <header className="flex flex-wrap items-center justify-between gap-3">
      <h3 className="font-semibold">Which Tokens come back?</h3>
      <Choices label="Trace a set" value={key} select={choose}
        options={{ a: 'A', b: 'B', selected: 'A ' + symbol + ' B' }} />
    </header>
    <div className="my-3 grid gap-2 @3xl/studio:grid-cols-3">
      {([['Tokens · S', trace.members], ['Word image · f[S]', trace.values],
        ['Token preimage · f⁻¹[f[S]]', trace.preimage]] as const).map(([title, values]) =>
        <div key={title} className="rounded-lg bg-slate-50 p-3 text-sm">
          <p className="font-medium">{title}</p>
          <p className="mt-1 font-mono text-cyan-900">{set(values)}</p>
        </div>)}
    </div>
    <p className="text-sm text-slate-700" aria-live="polite">{trace.extra.length
      ? <>The preimage includes every occurrence of each Word. Extra Tokens include <strong>{trace.extra.map(t => t.id + ' (“' + t.word + '”)').join(', ')}</strong>.</>
      : 'For this selection the preimage recovers exactly the starting Tokens.'}</p>
  </section>;
}

export function TypedSets({ model }: { model: MetaFrameModel }) {
  const [design, change] = useState(initialDesign);
  const [base, edit] = useState(readings);
  const [tab, select] = useState<'rsx' | 'gql' | 'json' | 'receipt'>('rsx');
  const [evidence, record] = useState<Evidence>();
  const [error, fail] = useState('');
  const [busy, run] = useState(false);
  const frame = metaFrame(design);
  const stage = frame.process(base);
  const { current } = stage;
  const { symbol, minimum, plan } = frame;
  const formula = design.model === 'Word' ? 'f[A] ' + symbol + ' f[B]' : 'A ' + symbol + ' B';
  function invalidate() {
    record(undefined);
    fail('');
    if (tab === 'receipt') select('rsx');
  }
  async function check() {
    invalidate();
    run(true);
    try { record(await checkReadings(model, base, design)); }
    catch (cause) { fail(message(cause)); }
    finally { run(false); }
  }
  return <div className="space-y-4">
    <header className="flex flex-wrap items-baseline justify-between gap-2">
      <h2 className="text-xl font-semibold">When do two readers agree?</h2>
      <span className={label}>Speculative study · Typed sets</span>
    </header>
    <fieldset disabled={busy} className="min-w-0 space-y-4">
      <Triad reset={() => { change(initialDesign); edit(readings); invalidate(); }}
        rule={frame.refusal ?? (frame.model === 'Token'
          ? 'Each occurrence has a unique Token ID.' : 'A Word belongs to a reading if any occurrence qualifies.')}>
        <Part name="Model" prompt="What counts as one member?" value={design.model}
          options={[['Token', 'Token ID'], ['Word', 'Word'], ['Mixed', 'A by Token · B by Word']]} select={model => change({ ...design, model })} />
        <div>
          <Part name="Feature" prompt="Which scores count as a mark?" value={minimum}
            options={[[1, '≥ 1'], [2, '≥ 2']]} select={minimum => { change({ ...design, minimum }); invalidate(); }} />
          <p className="mt-3 text-center font-mono text-xs text-cyan-100">A, B ∶ Token → Bool</p>
        </div>
        <Part name="Plan" prompt="Combine the two readings" value={plan}
          options={[['intersection', '∩ Both'], ['union', '∪ Either'], ['difference', '∖ A only'], ['symmetric', '△ Exactly one']]}
          select={plan => { change({ ...design, plan }); invalidate(); }} />
      </Triad>
      <div className="grid gap-4 @3xl/studio:grid-cols-2">
        <section className={panel}>
          <h3 className="font-semibold">BaseFrame · Observations</h3>
          <p className="mt-1 text-sm text-slate-600">A and B score each Token. Click to cycle through 0, 1 and 2. Dark scores qualify.</p>
          <table className="mt-3 w-full text-left text-sm">
            <thead className="text-xs text-slate-500"><tr>
              <th className="py-2">Token</th><th>Word</th><th className="text-center">A</th><th className="text-center">B</th>
            </tr></thead>
            <tbody>{base.map((row, index) => <tr key={row.id} className="border-t border-slate-100">
              <th scope="row" className="font-mono font-medium text-slate-500">{row.id}</th>
              <td>{row.word}</td>
              {(['first', 'second'] as const).map((field, reader) => <td key={field} className="py-1 text-center">
                <button type="button" aria-label={row.id + ' reader ' + (reader ? 'B' : 'A') + ' score ' + row[field]}
                  className={'h-8 w-10 rounded-md font-medium hover:ring-2 hover:ring-cyan-400 ' +
                    (row[field] >= minimum ? 'bg-cyan-900 text-white' : 'bg-slate-100 text-slate-600')}
                  onClick={() => {
                    edit(base.map((t, i) => i === index ? { ...t, [field]: row[field] === 2 ? 0 : row[field] + 1 } : t));
                    invalidate();
                  }}>{row[field]}</button>
              </td>)}
            </tr>)}</tbody>
          </table>
        </section>
        <section className={panel} aria-live="polite">
          {current ? <>
            <header className="flex flex-wrap items-center justify-between gap-2">
              <h3 className="font-semibold">{formula} · Set&lt;{frame.model}&gt;</h3>
              <span className="text-sm text-slate-600">{current.result.size} of {current.members.length} members</span>
            </header>
            <Venn current={current} plan={plan} />
            <div className="rounded-lg bg-cyan-50 px-3 py-2 text-cyan-950">
              <p className="font-mono text-sm font-semibold">{formula} = {set(current.result)}</p>
              <p className="mt-1 text-xs leading-5">{frame.model === 'Token'
                ? 'Try Word to compare spellings across occurrences.'
                : 'Each spelling appears at most once.'}</p>
            </div>
          </> : <div className="space-y-4">
            <h3 className="font-semibold text-amber-900">Plan refused · Incompatible types</h3>
            <div className="rounded-lg bg-amber-50 p-4 font-mono text-sm leading-7 text-amber-950">
              <p>A has type Set&lt;Token&gt;</p>
              <p>f[B] has type Set&lt;Word&gt;</p>
              <p className="mt-2 border-t border-amber-200 pt-2">{symbol} requires {frame.signature}</p>
            </div>
            <p className="text-sm leading-6">There is no result to count. An empty set would mean the Plan was valid and no members qualified.</p>
            <button type="button" className="rounded-lg bg-cyan-900 px-3 py-2 text-sm font-medium text-white"
              onClick={() => change({ ...design, model: 'Word' })}>Map A to Words too</button>
          </div>}
        </section>
      </div>
    </fieldset>
    <Comparison stage={stage} design={design} />
    <FunctionTrace stage={stage} symbol={symbol} />
    <section className={panel + ' space-y-3 text-sm'}>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h3 className="text-base font-semibold">Inspect the experiment</h3>
        <button type="button" disabled={busy} onClick={check}
          className="flex items-center gap-2 rounded-lg bg-blue-700 px-4 py-2 font-semibold text-white hover:bg-blue-800 disabled:opacity-60">
          <PlayIcon className="size-4" />{busy ? 'Checking…' : 'Check with Kernel'}
        </button>
      </div>
      <p className="leading-6 text-slate-600">BaseFrame matches the Tokens. MetaFrame checks A, B and A {symbol} B by Token ID. The Plan maps each set to Words and brings back all matching Tokens. Studio checks both directions.</p>
      {error && <p role="alert" className="text-rose-800">{error}</p>}
      {evidence && <p role="status" className="font-medium text-teal-800">{model.transport} · A, B and A {symbol} B agree for all {base.length} Tokens. All three images and preimages agree.</p>}
      <Choices label="Inspect experiment" value={tab} select={select}
        options={{ rsx: 'RSX · proposed', gql: 'GQL', json: 'TSJSON', receipt: 'Kernel results' }} />
      <pre className="max-h-96 overflow-auto rounded-lg bg-slate-950 p-4 text-xs leading-5 text-cyan-50">{tab === 'rsx' ? frame.rsx
        : tab === 'gql' ? notation(matchTokens(base))
        : tab === 'json' ? JSON.stringify({ baseframe: matchTokens(base), metaframe: evidence?.program ?? markTokens(base, minimum, plan) }, null, 2)
        : evidence ? JSON.stringify({ baseframe: evidence.base, metaframe: evidence.meta }, null, 2) : 'Run Check with Kernel to inspect live results.'}</pre>
    </section>
  </div>;
}
