import { useState } from 'react';
import Link from 'next/link';
import { ArrowRightIcon, ArrowUpRightIcon } from '@heroicons/react/24/outline';
import clsx from 'clsx';
import type { DoctrineCollection } from '@model/doctrine-catalog';
import type { BatchSeries } from '@data/schema/doctrine';
import { VerbStudy } from './sentence-study';
import { AnimalMark } from './animal-mark';

type Feature = DoctrineCollection['featured'];
type Unit = keyof Feature['units'];
type Entry = DoctrineCollection['entries'][number];
type Open = (example: string) => void;

function TokenGraph({ graph, unit }: { graph: Feature; unit: Unit }) {
  const { token, other, lemma, links } = graph;
  const paths = [
    'M126 58 C205 -8 302 18 356 101',
    'M126 78 C202 137 267 72 346 122',
    'M126 199 C219 199 245 141 346 141',
  ];
  const positions = [[238, 22], [238, 102], [238, 173]];
  return <svg viewBox="0 0 460 254" className="mx-auto w-full max-w-lg" role="img"
    aria-label={`Two Links from ${token.form} and one from ${other.form} to the Lemma ${lemma.form}`}>
    <defs>
      <marker id="lemma-end" markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto">
        <path d="M1 1 L7 4 L1 7" stroke="#94a3b8" fill="none" />
      </marker>
    </defs>
    {[...links.filter(l => l.source === token.id), ...links.filter(l => l.source === other.id)].map((link, i) => {
      const ink = unit === 'Tokens' ? '#64748b' : i === 2 ? '#93c5fd' : '#5eead4';
      return <g key={link.id}>
        <path d={paths[i]} stroke={ink} strokeWidth="2" fill="none" markerEnd="url(#lemma-end)" />
        <g transform={`translate(${positions[i].join(' ')})`}>
          <circle r="15" fill="#101d36" stroke={ink} strokeWidth="1.5" />
          <text y="5" textAnchor="middle" fill={unit === 'Links' ? ink : '#cbd5e1'} fontSize="16">{link.id}</text>
        </g>
      </g>;
    })}
    {[token, other, lemma].map((node, i) => {
      const ink = ['#5eead4', '#93c5fd', '#c4b5fd'][i];
      const [x, y] = [[76, 66], [76, 194], [397, 126]][i];
      return <g key={node.id} transform={`translate(${x} ${y})`} textAnchor="middle">
        {unit === 'Tokens' && i < 2 && <rect x="-58" y="-38" width="116" height="76" rx="21" stroke={ink} fill={ink} fillOpacity=".12" />}
        <rect x="-51" y="-31" width="102" height="62" rx="15" fill="#172946" stroke={ink} strokeWidth="1.5" />
        <text y="-7" fontSize="13" fill={ink}>{node.label}{i < 2 ? ' · ' + node.id : ''}</text>
        <text y="17" fontSize="22" fontWeight="600" fill="white">{node.form}</text>
      </g>;
    })}
  </svg>;
}

function Observation({ graph, open }: { graph: Feature; open: Open }) {
  const [unit, setUnit] = useState<Unit>('Links');
  const units = graph.units[unit];
  const count = units.filter(row => row.token === graph.token.id).length;
  return <div className="grid overflow-hidden rounded-2xl bg-[#101d36] text-white lg:grid-cols-2">
    <div className="flex flex-col justify-center p-5 sm:p-7">
      <div className="text-xs font-semibold uppercase tracking-widest text-teal-300">Language · Exemplar 034</div>
      <h2 className="mt-3 text-2xl font-semibold leading-tight tracking-tight sm:text-3xl">{graph.question}</h2>
      <p className="mt-3 text-sm leading-6 text-slate-200">“{graph.token.form}” has two Links to the Lemma “{graph.lemma.form}”. Does that mean the word occurs twice? Count the Links, then count the Tokens.</p>
      <div role="group" aria-label="Count by" className="mt-5 flex w-fit gap-1 rounded-lg bg-slate-700/70 p-1">
        {(['Links', 'Tokens'] as const).map(value => <button key={value} type="button" aria-pressed={unit === value}
          onClick={() => setUnit(value)} className="rounded-md px-4 py-2 text-sm font-medium text-slate-200 hover:text-white aria-pressed:bg-white aria-pressed:text-blue-950">
          Count {value}
        </button>)}
      </div>
      <button type="button" onClick={() => open(graph.example)} className="mt-5 inline-flex w-fit items-center gap-2 text-sm font-semibold text-teal-200 hover:underline">
        Read Exemplar 034 <ArrowRightIcon className="size-4" />
      </button>
    </div>
    <div className="flex flex-col justify-center bg-[radial-gradient(ellipse_at_center,#1c3657,transparent_75%)] px-4 pb-5 sm:px-7 lg:py-5">
      <TokenGraph graph={graph} unit={unit} />
      <div aria-live="polite" className="flex flex-wrap items-center justify-between gap-2 border-t border-slate-600 pt-3 text-sm">
        <span><strong className="text-teal-200">“{graph.token.form}”</strong> · {count} of {units.length} {unit}</span>
        <span className="flex gap-1.5" aria-hidden="true">{units.map(row =>
          <span key={row.id} className={clsx('rounded-md px-3 py-1 font-mono text-xs font-semibold text-slate-950',
            row.token === graph.token.id ? 'bg-teal-300' : 'bg-blue-300')}>{row.id}</span>)}</span>
      </div>
    </div>
  </div>;
}

function Preview({ entry, collection }: { entry: Entry; collection: DoctrineCollection }) {
  const { recorded } = collection;
  const partition = entry.example === 'dataset_bf_streaming_procedure';
  return <div aria-hidden="true" className={clsx('flex h-24 flex-col justify-center gap-2.5 px-6',
    entry.batches ? partition ? 'bg-blue-50' : 'bg-teal-50' : 'bg-violet-50')}>
    {entry.batches ? entry.batches.map(({ label, counts }, row) =>
      <div key={label} className="flex gap-2">
        {counts.map((count, i) => <div key={i} style={{ flex: partition ? count : 1 }}
          className={clsx('flex h-6 items-center justify-center gap-1 rounded-md',
            !count ? 'border border-dashed border-teal-600' : partition ? row ? 'bg-blue-700' : 'bg-blue-300' : row ? 'bg-teal-700' : 'bg-teal-300')}>
          {Array.from({ length: count }, (_, j) => <span key={j} className="h-2.5 w-1 rounded-full bg-white" />)}
        </div>)}
      </div>) : <div className="grid grid-cols-[repeat(17,minmax(0,1fr))] gap-1.5">
        {Array.from({ length: recorded.examples }, (_, i) => <span key={i} className={clsx('aspect-square rounded-sm',
          recorded.review.some(r => r.sourceIndex === i) ? 'bg-violet-300' : 'bg-violet-700')} />)}
      </div>}
  </div>;
}

const readings = [
  ['dataset_bf_streaming_procedure', 'Follow a row across batches'],
  ['dataset_bf_streaming_lazy', 'Look past an empty batch'],
  ['dataset_bf_framing_curation', 'Study the collection itself'],
];

export function DoctrineStudies({ collection, open, initial }: { collection: DoctrineCollection; open: Open; initial?: string }) {
  const { featured, language } = collection;
  const [showVerbs, setShowVerbs] = useState(initial !== featured.example);
  return <>
    <div className="overflow-hidden rounded-2xl bg-[#101d36] text-white">
      <div role="group" aria-label="Language studies" className="flex gap-1 border-b border-slate-700 px-4 pt-2 sm:px-6">
        {['Test a verb', 'Count observations'].map((name, i) => <button type="button" key={name}
          aria-pressed={showVerbs === (i === 0)} onClick={() => setShowVerbs(i === 0)}
          className="border-b-2 border-transparent px-2 py-3 text-sm font-medium text-slate-300 hover:text-white aria-pressed:border-teal-300 aria-pressed:text-teal-200">
          {name}
        </button>)}
      </div>
      <div hidden={!showVerbs}><VerbStudy {...language} open={open} /></div>
      <div hidden={showVerbs}><Observation graph={featured} open={open} /></div>
    </div>
    <nav aria-label="LogicFrame studies" className="grid gap-3 lg:grid-cols-3">
      {collection.logicExercises.map((item, i) => <Link key={item.href} href={item.href}
        className="group flex items-center gap-4 rounded-xl border border-slate-200 p-4 hover:border-blue-500 hover:shadow-sm">
        <span aria-hidden="true" className={clsx('grid size-12 shrink-0 place-items-center rounded-xl font-mono',
          ['bg-amber-50 text-sm font-semibold text-amber-900', 'bg-teal-50 text-2xl text-teal-900', 'bg-violet-50 text-2xl text-violet-900'][i])}>
          {['UNK', '?', '∀'][i]}
        </span>
        <span>
          <span className="flex items-center gap-2 text-xs font-medium text-slate-600">{item.component} · {item.exemplar.slice(0, 3)}
            <ArrowUpRightIcon className="size-4 text-blue-700" />
          </span>
          <span className="mt-1 block text-sm font-semibold group-hover:text-blue-700">{item.question}</span>
        </span>
      </Link>)}
    </nav>
    <div className="grid gap-4 sm:grid-cols-6 2xl:grid-cols-5">
      <Link href={collection.featureExercise.href} className="group overflow-hidden rounded-xl border border-slate-200 hover:border-blue-500 hover:shadow-sm sm:col-span-3 2xl:col-span-1">
        <div className="flex h-24 items-center justify-center bg-slate-900">
          <svg viewBox="0 0 206 84" className="h-20" aria-hidden="true">
            <path d="M35 20H101Q130 20 158 44" fill="none" stroke="#fbbf24" strokeWidth="2" strokeDasharray="5 4" />
            <path d="M35 64H101Q130 64 158 44" fill="none" stroke="#5eead4" strokeWidth="2" />
            <rect x="16" y="8" width="39" height="24" rx="7" fill="#fecdd3" />
            <path d="m31 15 10 10m0-10L31 25" stroke="#9f1239" strokeWidth="2" />
            <rect x="16" y="52" width="39" height="24" rx="7" fill="#5eead4" />
            <path d="M30 64h12m-6-6v12" stroke="#115e59" strokeWidth="2" />
            <g fill="#382e32" stroke="#fbbf24" strokeWidth="1.5" strokeDasharray="4 3">
              <rect x="82" y="8" width="39" height="24" rx="7" />
              <rect x="152" y="31" width="39" height="24" rx="7" />
            </g>
          </svg>
        </div>
        <div className="p-4">
          <div className="flex items-center justify-between gap-1 text-xs font-medium text-slate-600">
            MetaFrame · Exemplar 038 <ArrowUpRightIcon className="size-4 shrink-0 text-blue-700" />
          </div>
          <span className="mt-2 block font-semibold group-hover:text-blue-700">{collection.featureExercise.question}</span>
        </div>
      </Link>
      <Link href="/doctrine/documents" className="group overflow-hidden rounded-xl border border-slate-200 hover:border-blue-500 hover:shadow-sm sm:col-span-3 2xl:col-span-1">
        <div className="flex h-24 items-center justify-center gap-1 bg-amber-50">
          <AnimalMark animal="dog" className="size-12" />
          <AnimalMark animal="cat" className="size-16" />
          <AnimalMark animal="dog" className="size-12" />
        </div>
        <div className="p-4">
          <div className="flex items-center justify-between gap-1 text-xs font-medium text-slate-600">
            Three Frames · Exemplar 037 <ArrowUpRightIcon className="size-4 shrink-0 text-blue-700" />
          </div>
          <span className="mt-2 block font-semibold group-hover:text-blue-700">Why is the cat undetermined?</span>
        </div>
      </Link>
      {readings.map(([example, title]) => {
        const entry = collection.entries.find(e => e.example === example);
        if (!entry?.exemplar) return null;
        return <button type="button" key={example} onClick={() => open(example)}
          className="group flex min-w-0 flex-col overflow-hidden rounded-xl border border-slate-200 text-left hover:border-blue-500 hover:shadow-sm sm:col-span-2 2xl:col-span-1">
          <div className="w-full"><Preview entry={entry} collection={collection} /></div>
          <div className="w-full p-4">
            <div className="flex items-center justify-between gap-1 text-xs font-medium text-slate-600">
              {entry.topic} · Exemplar {entry.exemplar.slice(0, 3)} <ArrowUpRightIcon className="size-4 shrink-0 text-blue-700" />
            </div>
            <span className="mt-2 block font-semibold group-hover:text-blue-700">{title}</span>
          </div>
        </button>;
      })}
    </div>
  </>;
}

export function BatchExplorer({ series }: { series: BatchSeries[] }) {
  const [input, output] = series;
  const [index, select] = useState(0);
  const [id, choose] = useState(() => input.rows?.flat().find(n =>
    input.rows?.findIndex(batch => batch.includes(n)) !== output.rows?.findIndex(batch => batch.includes(n))) ?? input.rows?.[0]?.[0]);
  const selected = output.pairs?.[index];
  return <div className="mt-4 space-y-3 border-t border-blue-200 pt-3 text-sm">
    <h4 className="font-semibold">{selected ? 'Select a batch' : 'Select a row ID'}</h4>
    {series.map(({ label, rows, counts }) => <div key={label}>
      <div className="mb-1.5 flex justify-between text-xs font-medium text-slate-600">
        <span>{label}</span><span>{counts.reduce((a, b) => a + b, 0)} total</span>
      </div>
      {rows ? <div className="flex flex-wrap gap-2">
        {rows.map((batch, i) => <div key={i} className="flex gap-0.5 rounded-lg bg-blue-100 p-1">
          {batch.map(n => <button key={n} type="button" aria-pressed={id === n} onClick={() => choose(n)}
            aria-label={`${label} batch ${i + 1}, row ${n}`}
            className="size-7 rounded bg-white text-xs font-semibold text-blue-900 hover:ring-1 aria-pressed:bg-blue-700 aria-pressed:text-white">
            {n}
          </button>)}
        </div>)}
      </div> : <div className="flex gap-2">
        {counts.map((n, i) => <button type="button" key={i} aria-pressed={index === i} onClick={() => select(i)}
          aria-label={`${label} batch ${i + 1}, ${n} rows`}
          className={clsx('flex-1 rounded-lg border py-2 font-semibold hover:border-teal-700 aria-pressed:border-teal-800 aria-pressed:ring-1 aria-pressed:ring-teal-800',
            n ? 'border-teal-200 bg-teal-50 text-teal-900' : 'border-dashed bg-amber-50 text-amber-900')}>
          {n}
        </button>)}
      </div>}
    </div>)}
    <div className="rounded-lg bg-white px-3 py-2.5 leading-6" aria-live="polite">
      {selected ? <>
        <strong>Batch {index + 1} · {input.counts[index]} in, {selected.length} out</strong>
        {selected.length ? <p>Adjusted scores · {selected.map(([key, score]) => `ID ${key} → ${score}`).join(' · ')}</p>
          : <p>No score passed the filter. Select the next batch to see what survived.</p>}
      </> : id !== undefined && <p>Row <strong>{id}</strong> appears in batch <strong>{input.rows!.findIndex(batch => batch.includes(id)) + 1}</strong> by default
        and batch <strong>{output.rows!.findIndex(batch => batch.includes(id)) + 1}</strong> under the Plan.</p>}
    </div>
  </div>;
}

export function ReviewMap({ recorded }: { recorded: DoctrineCollection['recorded'] }) {
  const [filter, setFilter] = useState(true);
  const matches = new Set(recorded.review.map(r => r.sourceIndex));
  return <>
    <div role="group" aria-label="Recorded catalog" className="flex flex-wrap gap-1">
      {['All examples', 'Query result'].map((name, i) => <button type="button" key={name}
        aria-pressed={filter === Boolean(i)} onClick={() => setFilter(Boolean(i))}
        className="rounded-lg px-3 py-2 text-sm hover:bg-white aria-pressed:bg-violet-700 aria-pressed:text-white">{name}</button>)}
    </div>
    <div aria-hidden="true" className="my-3 grid grid-cols-[repeat(17,minmax(0,1fr))] gap-1.5">
      {Array.from({ length: recorded.examples }, (_, i) => <span key={i} className={clsx('aspect-square max-h-6 rounded-sm',
        matches.has(i) ? 'bg-violet-400' : filter ? 'border border-dashed border-violet-400' : 'bg-violet-800')} />)}
    </div>
    <p aria-live="polite">{filter
      ? <>The recorded query kept <strong>{matches.size} of {recorded.examples}</strong> examples. Outlines mark the rows it skipped.</>
      : <>Each square is a catalog row. The <strong>{recorded.examples - matches.size}</strong> dark squares have lessons.</>}</p>
  </>;
}
