'use client';

import { useState } from 'react';
import Link from 'next/link';
import clsx from 'clsx';
import { ArrowRightIcon, CodeBracketIcon } from '@heroicons/react/24/outline';
import { projectEstimate, type Profile, type Studies, type Study } from '@/schema/baseframe';
import type { BaseFrameModel } from '@/controller/baseframe';
import { H1, Small } from '@/runtime/ui';
import { Workspace } from './workspace';
import { Directory } from './directory';
import { Choices } from './choices';
import { lessons, Surprisal, Walks } from './graph';
import { Doctrine } from './doctrine';
import { FrameInspector, FrameTable, SeriesDetails } from '../dataframe/frame';
import { Computation, Plan } from './polars';

const views = { graph: 'Graph', gql: 'GQL', polars: 'Polars', schema: 'Schema' };
type View = keyof typeof views;
const components = ['Node', 'Link', 'Path'] as const;
type Component = typeof components[number];
const panel = 'min-w-0 rounded-xl border border-slate-200 bg-white p-4 sm:p-5';
const hint = 'text-sm leading-6 text-slate-600';
const action = 'inline-flex items-center gap-2 font-medium text-blue-700 hover:underline';

// These roles interpret Doctrine 034. Only the Kernel recording supplies the
// physical types, profiles, computation and plans.
const roles: Record<Study, Record<string, [string, string]>> = {
  walks: {
    token: ['t.id', 'Token at both ends of the walk'],
    first: ['r.id', 'Link followed from Token to Lemma'],
    lemma: ['m.id', 'Lemma shared by both analyses'],
    second: ['s.id', 'Different Link followed back to the Token'],
  },
  surprisal: {
    word: ['t.word', 'Grouping key for occurrences of the same word'],
    n: ['count(t.word)', 'Number of Token occurrences in this group'],
    p: ['n / 8.0', 'Relative frequency among all eight Tokens'],
    bits: ['round(−log₂(p), 3)', 'Surprisal of the word in bits'],
  },
};

function ComponentMap({ frame, active, inspect }: {
  frame: Studies[Study]; active?: Component; inspect: (part: Component) => void;
}) {
  const { plan } = frame;
  const details = {
    Node: ['DataFrame', frame.rows.length + ' rows × ' + plan.columns.length + ' columns'],
    Link: ['LazyFrame', plan.lazy.length + ' operations'],
    Path: ['Plan', plan.optimizedOps.length + ' optimized operations'],
  };
  return <section aria-label="BaseFrame Component design"
    className="rounded-xl bg-slate-900 bg-[radial-gradient(#ffffff17_1px,transparent_1px)] bg-[size:14px_14px] p-4 text-white sm:p-5">
    <div className="flex flex-wrap items-center justify-between gap-1">
      <h2 className="font-semibold">BaseFrame <span className="font-normal text-slate-300">/ Component design</span></h2>
      <span className="text-xs text-slate-300">Select a Component to inspect its Polars implementation</span>
    </div>
    <div className="relative mt-6 grid grid-cols-3 gap-1.5 sm:gap-4">
      <div aria-hidden className="absolute -top-3 right-[16.66%] left-[16.66%] h-3 rounded-t border-x border-t border-cyan-500/70">
        <span className="absolute -top-3 bottom-0 left-1/2 border-l border-cyan-500/70" />
        <span className="absolute -top-3 left-1/2 size-2 -translate-x-1/2 rotate-45 bg-cyan-300" />
      </div>
      {components.map(part => <button key={part} type="button" aria-pressed={active === part}
        onClick={() => inspect(part)} className={clsx('flex min-w-0 flex-col items-center gap-1 rounded-lg border px-1 py-2 text-center transition-colors sm:flex-row sm:gap-3 sm:p-3 sm:text-left',
          active === part ? 'border-cyan-300 bg-cyan-950 ring-1 ring-cyan-300' : 'border-slate-600 bg-slate-800 hover:border-cyan-400')}>
        <svg aria-hidden viewBox="0 0 36 36" className="w-6 shrink-0 fill-none stroke-cyan-300 sm:w-9" strokeWidth="1.6" strokeLinejoin="round">
          <rect x="7" y="3" width="26" height="30" rx="3" />
          <path className="fill-slate-800" d="M2 10h10v5H2zM2 21h10v5H2z" />
          {part === 'Node' && <path d="M16 11h13v14H16zM16 16h13M22 16v9" />}
          {part === 'Link' && <path d="M17 12h12m-12 6h9m-9 6h6" />}
          {part === 'Path' && <path d="M22 10v8m-6 7v-7h12v7M19 10h6m-12 15h6m6 0h6" />}
        </svg>
        <span className="min-w-0"><span className="block font-semibold">{part}</span>
          <span className="block font-mono text-[0.68rem] text-cyan-200 sm:text-sm">{details[part][0]}</span>
          <span className="hidden text-xs text-slate-300 sm:block">{details[part][1]}</span>
        </span>
      </button>)}
    </div>
  </section>;
}

function Source({ title, columns, rows }: {
  title: string; columns: Profile; rows: Record<string, string>[];
}) {
  return <section className={panel}>
    <FrameInspector title={title} frame={{ columns, rows }} />
  </section>;
}

function Sources({ frame }: { frame: Studies[Study] }) {
  return <div className="grid gap-4 lg:grid-cols-2">
    <Source key={'nodes' in frame ? 'nodes' : 'tokens'} title="Source Nodes" columns={frame.sources.nodes} rows={'nodes' in frame ? frame.nodes : frame.tokens} />
    {'links' in frame && <Source title="Source Links" columns={frame.sources.links} rows={frame.links} />}
  </div>;
}

function Projection({ study, frame, index, column, select, trace }: {
  study: Study; frame: Studies[Study]; index: number; column: number;
  select: (row: number, col: number) => void; trace: () => void;
}) {
  const { columns } = frame.plan;
  const rows: Record<string, string | number>[] = frame.rows.map(row => 'ids' in row ? projectEstimate(row) : row);
  const field = columns[column];
  const [expr, role] = roles[study][field.name];
  const row = frame.rows[index];
  return <section className={panel}>
    <div className="grid items-start gap-5 lg:grid-cols-[1.4fr_1fr]">
      <div className="min-w-0">
        <h2 className="font-semibold">Node · Result DataFrame</h2>
        <p className={hint}>Select a cell to trace its Series and graph role.</p>
        <div className="mt-3">
          <FrameTable label="Result DataFrame" columns={columns} rows={rows}
            index={index} column={column} select={select} />
        </div>
      </div>
      <SeriesDetails field={field}>
        <p className="border-t border-slate-200 pt-2 font-mono text-blue-800">{expr} → {rows[index][field.name]}</p>
        <p>{role}</p>
        <p className={hint}>{'ids' in row ? 'Tokens · ' + row.ids.join(', ')
          : [row.token, '→', row.first, '→', row.lemma, '←', row.second, '←', row.token].join(' ')}</p>
        <button type="button" className={action} onClick={trace}>Trace in Graph <ArrowRightIcon className="size-4" /></button>
        <Link href="/dataframe?lesson=arithmetic" className="block text-blue-700 hover:underline">Explore Frame and Series arithmetic</Link>
      </SeriesDetails>
    </div>
  </section>;
}

const modes = { workspace: 'Workspace', directory: 'Directory', studies: 'Studies' };

export default function BaseFrame({ model, route }: { model: BaseFrameModel; route: string }) {
  const [mode, show] = useState<keyof typeof modes>(
    model.directory.active ? 'directory' : model.showStudies ? 'studies' : 'workspace');
  const [selection, setSelection] = useState(model.initial);
  return <main className="mx-auto w-full min-w-0 max-w-7xl space-y-5 text-slate-900 [overflow-wrap:anywhere]">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <H1 className="text-3xl font-semibold md:text-3xl">BaseFrame</H1>
      <Choices label="BaseFrame mode" options={modes} value={mode} select={next => {
        show(next);
        const query = next === 'directory' ? '?study=directory'
          : next === 'studies' ? '?study=' + selection.study + '&row=' + selection.index : '';
        window.history.replaceState(null, '', route + query);
      }} />
    </header>
    <div hidden={mode !== 'workspace'}><Workspace model={model} /></div>
    {mode === 'directory' && <Directory model={model} />}
    {mode === 'studies' && <StudiesPanel model={model} route={route} selection={selection} setSelection={setSelection} />}
  </main>;
}

function StudiesPanel({ model, route, selection, setSelection }: {
  model: BaseFrameModel; route: string;
  selection: BaseFrameModel['initial']; setSelection: (selection: BaseFrameModel['initial']) => void;
}) {
  const { studies, notation, principle } = model;
  const { study, index } = selection;
  function choose(study: Study, index: number) {
    setSelection({ study, index });
    window.history.replaceState(null, '', route + '?study=' + study + '&row=' + index);
  }
  const [view, setView] = useState<View>('graph');
  const [part, setPart] = useState<Component>('Node');
  const [column, setColumn] = useState(0);
  const frame = studies[study];
  const walk = study === 'walks';
  const row = frame.rows[index];
  const inspect = (component: Component) => { setPart(component); setView('polars'); };
  const projection = <Projection study={study} frame={frame} index={index} column={column}
    select={(i, j) => { choose(study, i); setColumn(j); }} trace={() => setView('graph')} />;
  return <div className="space-y-4">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h2 className="text-lg font-semibold">Doctrine studies</h2>
        <p className={hint}>Follow a graph match into the computation that produced it.</p>
      </div>
      <div className="flex flex-wrap items-center gap-4 text-sm">
        <Doctrine principle={principle} frame={frame} />
        <a className={action} href={route + '/context?study=' + study + '&row=' + index}>
          <CodeBracketIcon className="size-4" />Agent context
        </a>
        <Link className={action} href={'/metaframe?study=' + study + '&row=' + index}>
          MetaFrame <ArrowRightIcon className="size-4" />
        </Link>
      </div>
    </header>
    <div className="flex flex-wrap items-center justify-between gap-2">
      <Choices label="Study" options={lessons} value={study}
        select={s => { choose(s, 0); setColumn(0); }} />
      <Small className="text-slate-600">Kernel recording · Doctrine 034</Small>
    </div>
    <ComponentMap frame={frame} active={view === 'polars' ? part : undefined} inspect={inspect} />
    <div className="flex flex-wrap items-center justify-between gap-2">
      <Choices label="Perspective" options={views} value={view} select={setView} />
      <span className="text-sm text-slate-600">Row {index + 1} · {'ids' in row
        ? row.word + ' · ' + row.ids.join(', ') : row.token + ' via ' + row.first + ' and ' + row.second}</span>
    </div>
    {view === 'graph' && <>
      <div className="grid gap-4 lg:grid-cols-2">
        {walk ? <Walks data={studies.walks} index={index} select={i => choose(study, i)} />
          : <Surprisal data={studies.surprisal} index={index} select={i => choose(study, i)} />}
      </div>
      <Sources frame={frame} />
    </>}
    {view === 'gql' && <>
      <section className={panel}>
        <h2 className="font-semibold">Pattern and projection</h2>
        <pre tabIndex={0} className="my-3 overflow-auto rounded-lg bg-slate-950 p-4 font-mono text-sm leading-6 whitespace-pre-wrap text-cyan-100">{notation[study]}</pre>
        <p className={hint}>{walk
          ? 'Repeating t requires the same Token. The two Link variables r and s must bind distinct analyses.'
          : 'Each Token binds t once. Grouping by word produces one result row for every distinct spelling.'}</p>
        <p className={hint}>The GQL notation describes the recorded Rust query. Selecting a row traces its original bindings.</p>
      </section>
      {projection}
    </>}
    {view === 'schema' && <>
      <section className={panel}>
        <h2 className="font-semibold">What survives projection?</h2>
        <p className={hint}>{walk
          ? 'All four fields are strings. Only the pattern tells us which two identify Links and which way we followed them.'
          : 'Probability and surprisal share a floating-point type. Their expressions distinguish a frequency from a measurement in bits.'}</p>
        <div className="mt-3 overflow-x-auto">
          <table className="w-full min-w-[32rem] text-left text-sm">
            <thead className="text-slate-600"><tr>{['GQL expression', 'Graph role or measure', 'Projection', 'Polars type'].map(title =>
              <th key={title} className="pr-3 pb-2 font-medium">{title}</th>)}</tr></thead>
            <tbody>{frame.plan.columns.map((c, j) => {
              const [expr, role] = roles[study][c.name];
              return <tr key={c.name} className={clsx('border-t border-slate-100', column === j && 'bg-blue-50')}>
                <td className="py-2 pr-3 font-mono">{expr}</td><td className="pr-3">{role}</td>
                <td className="pr-3"><button type="button" className={action} aria-pressed={column === j}
                  onClick={() => setColumn(j)}>{c.name}</button></td><td className="font-mono">{c.dtype}</td>
              </tr>;
            })}</tbody>
          </table>
        </div>
      </section>
      {projection}
      <Sources frame={frame} />
      <aside className="rounded-lg border border-dashed border-amber-400 bg-amber-50 p-4 text-sm">
        <h3 className="font-semibold">Design proposal · MetaFrame admission</h3>
        <p className="mt-1">{walk
          ? 'Could a Model requiring one observation per Token detect that these two walks would count t1 twice?'
          : 'Could a Model requiring bits reject a probability column even when both columns are Float64?'}</p>
      </aside>
    </>}
    {view === 'polars' && (part === 'Node' ? projection : part === 'Link'
      ? <Computation key={study} plan={frame.plan} /> : <Plan key={study} plan={frame.plan} />)}
  </div>;
}
