'use client';

import Link from 'next/link';
import { useMemo, useState } from 'react';
import { ArrowRightIcon, CheckCircleIcon, ChevronLeftIcon, ChevronRightIcon, ExclamationCircleIcon } from '@heroicons/react/24/outline';
import { checkName } from '@/(controller)/catalog/actions';
import { grammarProgram, parseName, type Edge, type Strategy } from '@/data/pinakes/grammar';
import type { CatalogModel } from '@/model/catalog';

export type GrammarModel = ReturnType<typeof CatalogModel.grammar> & { initial: string };
type Chart = ReturnType<typeof parseName>;
const caption = 'text-[0.68rem] font-bold uppercase tracking-[0.14em]';
const control = 'rounded-lg border border-slate-300 px-3 py-1.5 text-sm font-medium hover:bg-slate-50 disabled:opacity-40';
const examples = ['suppliers.dashboard', 'catalog.grammar', 'baseframe.collect', 'catalog.dashboard', 'supplier-dashboard'];
const modes: Strategy[] = ['Bottom up', 'Top down'];

function explanation(chart: Chart) {
  const { readings, tokens, conflicts, unknown } = chart;
  if (!tokens.length) return 'Enter a Plugin name or a qualified name.';
  if (tokens.includes('-')) return 'A hyphen cannot join Plugin names. Try suppliers.dashboard to address a local Component.';
  if (tokens.length > 3) return 'Use one Plugin and at most one local name.';
  if (unknown.length) return 'Outside the installed vocabulary · ' + unknown.map(t => JSON.stringify(t)).join(', ');
  if (readings.length > 1) return 'Several complete readings remain. Choose a more specific name.';
  if (!readings.length && conflicts.length) return tokens[2] + ' belongs to ' +
    [...new Set(conflicts.map(c => c.actual))].join(', ') + '. The proposed owner is ' + conflicts[0].expected + '.';
  if (!readings.length) return 'Start with a registered lowercase Plugin. Use a dot before a Component or method.';
  const { OWNER, NAME, KIND } = readings[0].features;
  if (KIND === 'Plugin') return OWNER + ' is an installed Plugin.';
  return NAME + ' is a ' + KIND.toLowerCase() + ' of ' + OWNER + '. The Plugin and member agree on ?p = ' + OWNER + '.';
}

function SpanChart({ chart, selected, select }: { chart: Chart; selected?: Edge; select: (edge: Edge) => void }) {
  const { tokens, edges, readings } = chart;
  if (!tokens.length || tokens.length > 3) return <p className="py-12 text-center text-sm text-slate-500">{explanation(chart)}</p>;
  const columns = { gridTemplateColumns: 'repeat(' + tokens.length + ', minmax(0, 1fr))' };
  const matches = new Set<Edge>();
  function trace(edge: Edge) { matches.add(edge); edge.children.forEach(trace); }
  readings.forEach(trace);
  return <div className="space-y-2" aria-label="Feature chart">
    {Array.from({ length: tokens.length }, (_, row) => {
      const width = tokens.length - row;
      return <div key={width} className="grid gap-2" style={{ gridTemplateColumns: 'repeat(' + 2 * tokens.length + ', minmax(0, 1fr))' }}>
        {Array.from({ length: row + 1 }, (_, start) => {
          const end = start + width;
          const cell = edges.filter(e => e.start === start && e.end === end);
          // Equal-length spans overlap in token coordinates. Stagger each cell by half a column.
          return <div key={start} className="min-w-0 rounded-lg border border-slate-200 bg-slate-50 p-1.5"
            style={{ gridColumn: (2 * start + width) + ' / span 2', gridRow: 1 }}>
            <div className="mb-1 flex justify-between px-1 font-mono text-[10px] text-slate-500">
              <span>[{start}, {end})</span><span>{cell.length}</span>
            </div>
            {cell.length ? cell.map((edge, i) => <button key={i} onClick={() => select(edge)}
              aria-pressed={selected === edge}
              className={'mb-1 block w-full break-words rounded-md border px-1 py-1.5 text-center text-xs last:mb-0 hover:ring-2 hover:ring-blue-300 ' +
                (selected === edge ? 'border-blue-800 bg-blue-800 text-white' : matches.has(edge)
                  ? 'border-teal-300 bg-teal-50 text-teal-900' : 'border-slate-200 bg-white text-slate-600')}>
              <strong>{edge.category}</strong>
              {edge.features.OWNER && <span className="block break-all font-mono text-[11px]">{edge.features.OWNER}</span>}
            </button>) : <div className="py-2 text-center text-xs text-slate-400">{width === tokens.length ? 'No entry' : '—'}</div>}
          </div>;
        })}
      </div>;
    })}
    <div className="grid gap-2 border-t border-slate-300 pt-3" style={columns}>
      {tokens.map((token, i) => <code key={i} className={'break-all rounded-lg px-1 py-2 text-center font-semibold ' +
        (chart.unknown.includes(token) ? 'bg-amber-100 text-amber-900' : 'bg-slate-900 text-white')}>{token}</code>)}
    </div>
  </div>;
}

function Evidence({ text, chart }: { text: string; chart: Chart }) {
  const [pending, setPending] = useState(false);
  const [answer, setAnswer] = useState<string>();
  async function check() {
    setPending(true);
    try {
      const reply = await checkName(text);
      if (!reply.ok) {
        setAnswer('Kernel check unavailable · ' + JSON.stringify(reply.error));
        return;
      }
      const key = (f: Record<string, unknown>) => JSON.stringify([f.KIND, f.OWNER, f.NAME]);
      const actual = reply.output.readings.map(r => key(r.features)).sort();
      const expected = chart.readings.map(e => key(e.features)).sort();
      const agrees = JSON.stringify(actual) === JSON.stringify(expected);
      setAnswer((agrees ? 'Agrees' : 'Disagrees') + ' · ' + actual.length +
        (actual.length === 1 ? ' complete reading via ' : ' complete readings via ') + reply.source.port);
    } catch {
      setAnswer('Could not reach Studio. Check the server connection.');
    } finally { setPending(false); }
  }
  return <div className="flex flex-wrap items-center gap-3 border-t border-slate-200 pt-4 text-sm">
    <button className={control} disabled={pending || !text || chart.tokens.length > 3} onClick={check}>
      {pending ? 'Checking…' : 'Check with Kernel'}
    </button>
    <span role="status" className="text-slate-600">{answer ?? 'Compare with language.parse using the same grammar.'}</span>
  </div>;
}

export function Grammar({ model }: { model: GrammarModel }) {
  const [text, setText] = useState(model.initial);
  const [strategy, setStrategy] = useState<Strategy>('Bottom up');
  const [index, setIndex] = useState<number>();
  const chart = useMemo(() => parseName(model.lexicon, text, strategy), [model, text, strategy]);
  const { readings, target, edges, conflicts } = chart;
  const selected = index === undefined ? readings[0] ?? edges.at(-1) : edges[index];
  const position = selected ? edges.indexOf(selected) : -1;
  const change = (value: string) => { setText(value); setIndex(undefined); };
  const ready = !!target;
  const grammar = grammarProgram(model.lexicon, text).grammar;
  return <section aria-label="Catalog FeatureGrammar" className="space-y-4 text-slate-900">
    <div className="rounded-xl bg-[#112648] p-5 text-white sm:p-6">
      <p className={caption + ' text-teal-300'}>Catalog · FeatureGrammar</p>
      <h2 className="mt-1 text-2xl font-semibold tracking-tight">Who owns this name?</h2>
      <p className="mt-1 text-sm text-blue-100">A Plugin is one lowercase word. Its Components and methods live under that name.</p>
      <div className="mt-5 flex flex-wrap gap-3">
        <input aria-label="Directory name" spellCheck={false} autoCapitalize="off" autoComplete="off" maxLength={96}
          value={text} onChange={e => change(e.target.value)} placeholder="owner.member"
          className="min-w-0 flex-1 basis-60 rounded-lg border-0 bg-white px-4 py-2.5 font-mono text-lg text-slate-950" />
        <select aria-label="Installed vocabulary" value="" onChange={e => change(e.target.value)}
          className="min-w-0 max-w-full rounded-lg border-white/30 bg-[#112648] text-sm text-white">
          <option disabled value="">Browse names</option>
          {(['Plugin', 'Component', 'Method'] as const).map(kind => <optgroup key={kind} label={kind}>
            {model.lexicon.filter(w => w.symbol.category === kind).map(word => {
              const id = kind === 'Plugin' ? word.token : word.symbol.features.OWNER + '.' + word.token;
              return <option value={id} key={id}>{id}</option>;
            })}
          </optgroup>)}
        </select>
        <div className="flex items-center rounded-lg bg-slate-950/50 p-1" role="group" aria-label="Chart strategy">
          {modes.map(mode => <button key={mode} onClick={() => { setStrategy(mode); setIndex(undefined); }}
            aria-pressed={strategy === mode} className="rounded-md px-3 py-2 text-sm font-semibold text-blue-100 aria-pressed:bg-teal-300 aria-pressed:text-slate-950">{mode}</button>)}
        </div>
      </div>
      <div className="mt-3 flex flex-wrap gap-2">
        {examples.map(name => <button key={name} onClick={() => change(name)} aria-pressed={name === text}
          className="rounded-md border border-white/20 px-2.5 py-1.5 font-mono text-xs hover:bg-white/10 aria-pressed:border-teal-300 aria-pressed:text-teal-200">{name}</button>)}
      </div>
    </div>
    <div className="grid gap-4 @3xl/studio:grid-cols-[minmax(0,1.35fr)_minmax(0,1fr)]">
      <div className="space-y-4 rounded-xl border border-slate-200 bg-white p-4 sm:p-5">
        <div className="flex flex-wrap justify-between gap-2">
          <h3 className="font-semibold">Parse chart</h3>
          <span className="text-xs text-slate-500">{chart.cells} cells visited · {edges.length} edges</span>
        </div>
        <SpanChart chart={chart} selected={selected} select={edge => setIndex(edges.indexOf(edge))} />
        <p className="text-xs leading-5 text-slate-600">Select an edge to inspect its rule. Teal marks the complete derivation. Each span starts at the first index and ends before the second.</p>
      </div>
      <div className="min-w-0 space-y-4 rounded-xl border border-slate-200 bg-white p-5">
        <div className={'rounded-lg p-4 ' + (ready ? 'bg-teal-50 text-teal-950' : 'bg-amber-50 text-amber-950')}>
          <h3 aria-live="polite" className="flex items-center gap-2 font-semibold">
            {ready ? <CheckCircleIcon className="size-5"/> : <ExclamationCircleIcon className="size-5"/>}
            {readings.length} complete {readings.length === 1 ? 'reading' : 'readings'}
          </h3>
          <p className="mt-1 text-sm leading-6">{explanation(chart)}</p>
          {target?.href && <Link prefetch={false} className="mt-2 inline-flex items-center gap-2 text-sm font-semibold hover:underline"
            href={target.href}>Open {target.symbol.category.toLowerCase()} <ArrowRightIcon className="size-4"/></Link>}
        </div>
        {selected && <>
          <div className="flex items-center justify-between">
            <p className={caption + ' text-slate-500'}>Edge {position + 1} / {edges.length}</p>
            <div className="flex gap-1">
              <button aria-label="Previous edge" className={control} disabled={position <= 0} onClick={() => setIndex(position - 1)}><ChevronLeftIcon className="size-4"/></button>
              <button aria-label="Next edge" className={control} disabled={position === edges.length - 1} onClick={() => setIndex(position + 1)}><ChevronRightIcon className="size-4"/></button>
            </div>
          </div>
          <code className="block whitespace-pre-wrap break-words rounded-lg bg-slate-100 p-3 text-xs leading-5">{selected.rule.replace(' -> ', ' →\n  ').replace('] Member', ']\n  Member')}</code>
          <dl className="divide-y divide-slate-100 text-sm">
            {Object.entries(selected.features).map(([key, value]) => <div key={key} className="flex justify-between gap-3 py-1.5">
              <dt className="text-slate-500">{key}</dt><dd className="break-all font-mono font-medium">{value}</dd>
            </div>)}
          </dl>
        </>}
        {!!conflicts.length && <p className="text-sm text-amber-900">Rejected owners · {conflicts.map(c => c.actual).join(', ')}</p>}
        <Evidence key={strategy + text} text={text} chart={chart} />
      </div>
    </div>
    <details className="rounded-xl border border-slate-200 bg-white p-4">
      <summary className="cursor-pointer font-semibold">Feature rules and installed vocabulary</summary>
      <pre className="mt-3 overflow-x-auto rounded-lg bg-slate-950 p-4 text-xs leading-6 text-blue-100">{grammar}</pre>
    </details>
  </section>;
}
