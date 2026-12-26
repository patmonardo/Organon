'use client';

import Link from 'next/link';
import { useState } from 'react';
import { inspectInference } from '../../../../../../logic/src/relative/inference';
import type { InferenceStudy } from '../../../../../../reality/src/logos/hegel-logic/inference';
import { action, eyebrow } from '../catalog/entries';

const panel = 'min-w-0 rounded-xl border border-slate-200 bg-white p-4';
const input = 'w-full rounded-lg border border-slate-300 p-2 text-sm';
const href = (path: string) => '/logic?study=' + encodeURIComponent(path);
const title = (path: string) => path.replace(/-WORKBOOK\.md$/, '').replaceAll('-', ' ').replaceAll('/', ' / ').toLowerCase();
type Span = { file: string; start: number; end: number };
type Entry = InferenceStudy['book']['entries'][number];

const fallStudies = new Set([
  'being/measure/specific-quantity/SPECIFIC-QUANTITY-PART-C-WORKBOOK.md',
  'essence/appearance/world/WORLD-PART-A-WORKBOOK.md',
  'concept/subject/syllogism/SYLLOGISM-PART-B-WORKBOOK.md',
]);

// A finite set of observations admits incompatible continuations.
function FallExperiment() {
  const [reveal, setReveal] = useState(false);
  return <details className="rounded-lg border border-teal-200 p-3 text-sm">
    <summary className="cursor-pointer font-semibold text-teal-900">Try two rules on the same three observations</summary>
    <p className="my-3">These numbers are invented for the exercise. The first rule is s = t². The second adds
      (t − 1)(t − 2)(t − 3), which vanishes at all three sample times. What does each predict at t = 4?</p>
    <table className="w-full text-right tabular-nums">
      <thead><tr><th className="text-left">Time</th><th>Sample</th><th>Rule 1</th><th>Rule 2</th></tr></thead>
      <tbody>{[1, 2, 3, 4].slice(0, reveal ? 4 : 3).map(t =>
        <tr className="border-t border-teal-100" key={t}><th className="py-1 text-left">{t}</th>
          <td>{[1, 4, 9][t - 1] ?? '—'}</td><td>{t * t}</td><td>{t * t + (t - 1) * (t - 2) * (t - 3)}</td></tr>)}</tbody>
    </table>
    <button className={action + ' mt-3'} onClick={() => setReveal(!reveal)}>{reveal ? 'Hide predictions' : 'Compare predictions'}</button>
    {reveal && <p className="mt-2">A fourth observation could distinguish these rules. What would explain why the square is necessary under the specified conditions?</p>}
  </details>;
}

function Passage({ label, span, sources }: { label: string; span: Span; sources: InferenceStudy['sources'] }) {
  const { file, start, end } = span;
  return <details className="rounded-lg bg-slate-50 p-3 text-sm">
    <summary className="cursor-pointer font-medium text-blue-800">{label} · {file.split('/').at(-1)} {start}–{end}</summary>
    <div className="mt-2 max-h-80 overflow-y-auto text-slate-800">
      {sources[file].slice(start - 1, end).map((line, i) =>
        <div key={i} className="flex gap-3 leading-6"><span className="w-10 shrink-0 select-none text-right font-mono text-xs leading-6 text-slate-500">{start + i}</span>
          <span className="font-serif text-base">{line}</span></div>)}
    </div>
  </details>;
}

function Trace({ study, entry }: { study: InferenceStudy; entry: Entry }) {
  const [without, withdraw] = useState<string>();
  const { sources, relations } = study;
  const { uncited, affected } = inspectInference(entry, relations, sources[entry.range.file], without);
  return <div className="mt-4 space-y-3">
    <p className="text-sm text-slate-600">Withdraw a claim to see which references depend on it. The Workbook stays intact.</p>
    {entry.claims.map(claim => <div key={claim.id} className={'space-y-2 rounded-lg border p-3 ' +
      (without === claim.id ? 'border-amber-400 bg-amber-50' : 'border-slate-200')}>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <code className="text-xs">{claim.id}</code>
        <button className={action} aria-pressed={without === claim.id} aria-label={(without === claim.id ? 'Restore ' : 'Withdraw ') + claim.id}
          onClick={() => withdraw(without === claim.id ? undefined : claim.id)}>
          {without === claim.id ? 'Restore claim' : 'Withdraw'}</button>
      </div>
      <p className="text-sm leading-6">{claim.subject.replaceAll('_', ' ')} <strong className="text-teal-800">
        {claim.predicate.replaceAll('_', ' ')}</strong> {claim.object.replaceAll('_', ' ')}</p>
      <details><summary className="cursor-pointer text-sm text-blue-700">Evidence · {claim.evidence.length}</summary>
        {claim.evidence.map((span, i) => <div key={i} className="mt-3 space-y-1 text-sm">
          <p>{span.note}</p><Passage label="Source" span={span} sources={sources}/>
        </div>)}
      </details>
    </div>)}
    <section aria-live="polite" className="space-y-2 rounded-lg bg-slate-900 p-4 text-sm text-white">
      <h3 className="font-semibold">{without ? 'Without ' + without : 'With all claims'} · {affected.length} affected references</h3>
      <p>Warrant remains open. Coverage reports which lines the retained claims cite within this entry.</p>
      {uncited.length ? <div className="space-y-2">{uncited.map(span =>
        <Passage key={span.start} label="Uncited" span={span} sources={sources}/>)}</div>
        : <p className="text-teal-200">Every nonblank line has a citation.</p>}
    </section>
    {relations.filter(r => r.id.startsWith(entry.id + '/') || affected.includes(r.id)).map(r =>
      <div key={r.id} className={'rounded-lg p-3 text-sm ' + (affected.includes(r.id) ? 'bg-amber-50 text-amber-950' : 'bg-slate-50')}>
        <div className="font-semibold">{affected.includes(r.id) ? 'Affected · ' : ''}{r.id} · {r.type.replaceAll('_', ' ')}</div>
        <div className="my-1 font-mono text-xs">{r.from.join(', ')} → {r.to.join(', ') || r.target + ' (pending)'}</div>
        <p>{r.note}</p>
      </div>)}
  </div>;
}

export function Inferences({ study }: { study: InferenceStudy }) {
  const { index, book, sources } = study;
  const [search, setSearch] = useState('');
  const [selected, select] = useState('');
  const visible = index.filter(item => (title(item.path) + ' ' + item.path + ' ' + item.question).toLowerCase().includes(search.trim().toLowerCase()));
  const development = book.passages[1];
  const entry = book.entries.find(e => e.id === selected) ?? book.entries.find(({ range }) =>
    range.file === development.file && range.start <= development.start && range.end >= development.start) ?? book.entries[0];
  return <main className="mx-auto w-full max-w-6xl space-y-4 [overflow-wrap:anywhere]">
    <Link href="/logic" className={action}>← Logic</Link>
    <header className="rounded-xl bg-slate-950 p-5 text-white">
      <p className={eyebrow + ' text-teal-300'}>Logic · Science of Logic · {index.length} Workbooks</p>
      <h1 className="mt-1 text-2xl font-semibold">Inference studies</h1>
    </header>
    <div className="grid gap-4 @3xl/studio:grid-cols-[17rem_minmax(0,1fr)]">
      <aside className={panel + ' self-start'}>
        <input type="search" aria-label="Find a Workbook" placeholder="Find a question or Workbook" className={input}
          value={search} onChange={e => setSearch(e.target.value)}/>
        <nav aria-label="Hegel Workbooks" className="mt-3 max-h-48 space-y-1 overflow-y-auto @3xl/studio:max-h-[65vh]">
          {visible.map(item => <Link key={item.path} prefetch={false} href={href(item.path)} aria-current={item.path === book.path ? 'page' : undefined}
            className="block rounded-lg p-2 text-sm hover:bg-slate-50 aria-[current=page]:bg-blue-50 aria-[current=page]:text-blue-900">
            <span className="mb-1 block text-xs capitalize text-slate-500">{title(item.path)}</span>{item.question}
          </Link>)}
          {!visible.length && <p className="p-2 text-sm">No matching books.</p>}
        </nav>
      </aside>
      <div className="min-w-0 space-y-4">
        <article className={panel + ' space-y-3'}>
          <p className="text-sm font-medium capitalize text-slate-500">{title(book.path)}</p>
          <h2 className="text-xl font-semibold">{book.question}</h2>
          <p className={eyebrow + ' text-amber-800'}>Organon reading · Review pending</p>
          <p className="leading-7">{book.reading}</p>
          <div className="rounded-lg bg-teal-50 p-3 leading-6 text-teal-950"><h3 className="font-semibold">Test in experience</h3>{book.exercise}</div>
          {fallStudies.has(book.path) && <FallExperiment/>}
          {book.passages.map(span => <Passage key={span.label} label={span.label} span={span} sources={sources}/>)}
          <nav className="flex flex-wrap gap-4" aria-label="Related Workbooks">
            {book.related.map(link => <Link key={link.path} className={action} prefetch={false} href={href(link.path)}>{link.label} →</Link>)}
          </nav>
        </article>
        {entry && <section className={panel}>
          <label className="font-semibold">Part entry
            <select className={input + ' mt-2 font-normal'} value={entry.id} onChange={e => select(e.target.value)}>
              {book.entries.map(e => <option key={e.id} value={e.id}>{e.title} · {e.id}</option>)}
            </select>
          </label>
          <Trace key={entry.id} study={study} entry={entry}/>
        </section>}
        <details className={panel}><summary className="cursor-pointer text-sm font-semibold">Read the complete Workbook</summary>
          <pre className="mt-3 max-h-[60vh] overflow-y-auto whitespace-pre-wrap text-sm leading-6">{study.markdown}</pre>
        </details>
      </div>
    </div>
  </main>;
}
