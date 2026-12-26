import Link from 'next/link';
import { ArrowUpRightIcon, BookOpenIcon } from '@heroicons/react/24/outline';
import type { KantStudy } from '../../data/model/kant';
import { Shelf } from './shelf';

type Props = { study: KantStudy; route: string };
const label = 'text-[0.68rem] font-semibold tracking-[.13em] uppercase';
const panel = 'rounded-xl border border-slate-200 bg-white p-4 @3xl/studio:p-5';
const link = 'font-medium text-violet-800 hover:underline';
const words = (text: string) => text.replaceAll('_', ' ');

function Guide({ study: { entry, axis, branches }, route }: Props) {
  return <section aria-label="Studio reading guide" className="rounded-2xl bg-linear-to-br from-[#17274b] to-[#382763] p-5 text-white @3xl/studio:p-6">
    <div className="flex flex-wrap items-center justify-between gap-2">
      <div>
        <p className={label + ' text-violet-200'}>Logogenesis · Studio reading guide</p>
        <h2 className="mt-1 text-xl font-semibold tracking-tight @3xl/studio:text-2xl">
          <Link href={route} className="hover:underline">The four titles of judgment</Link>
        </h2>
      </div>
      <Link prefetch={false} href={route + '?entry=kant-trans-principles-schema#reading'}
        className="text-sm font-medium text-violet-100 hover:underline">Read Schematism →</Link>
    </div>
    <nav aria-label="Titles of judgment" className="mt-4 grid grid-cols-2 gap-2 @2xl/studio:grid-cols-4">
      {branches.map(b => <Link key={b.id} href={route + '?entry=' + b.id} prefetch={false}
        aria-current={axis?.id === b.id ? 'true' : undefined}
        className="group min-w-0 rounded-xl border border-white/15 bg-white/5 p-2 [overflow-wrap:anywhere] @xs/studio:p-3 hover:bg-white/15 aria-[current]:bg-white aria-[current]:text-violet-950">
        <span className="flex items-center justify-between gap-1 font-semibold">{b.name}
          <ArrowUpRightIcon className="hidden size-4 shrink-0 opacity-70 @xs/studio:block"/></span>
        {!axis && <span className="mt-1 block text-sm leading-5 text-violet-100">{b.categories}</span>}
      </Link>)}
    </nav>
    {axis && <nav aria-label={axis.name + ' study'} className="mt-3 grid grid-cols-2 gap-2 @2xl/studio:grid-cols-4">
      {axis.steps.map(step => <Link key={step.id} prefetch={false}
        href={route + (step.claim ? '?claim=' + step.claim : '?entry=' + step.id) + '&axis=' + axis.id}
        aria-current={entry.id === step.id ? 'page' : undefined}
        className="min-w-0 rounded-lg [overflow-wrap:anywhere] border-t-2 border-violet-300/40 px-3 py-2 text-sm hover:bg-white/10 aria-[current]:border-teal-300 aria-[current]:bg-white/10">
        <span className={label + ' mb-1 block text-teal-200'}>{step.name}</span>{step.text}
      </Link>)}
    </nav>}
  </section>;
}

// The two tables in concepts.md wrap across physical lines. Only reflow a
// complete four-row table and retain the exact transcription alongside it.
function Passage({ text, axis }: { text: string; axis?: string }) {
  const table = text.match(/^\| \| \| \|---\|---\| .*?\*\*4\.\n[^\n]+\|$/ms);
  if (!table) return text;
  const rows = Array.from(table[0].matchAll(/\*\*\d\.\n(.+?)\*\* \| ([^|]+)\|/g));
  if (rows.length !== 4) return text;
  return <>
    {text.slice(0, table.index)}
    <table className="my-3 w-full text-left font-sans text-sm leading-6">
      <tbody>{rows.map(([, name, values]) => <tr key={name}
        className={'border-b align-top ' + (axis && name.includes(axis) ? 'bg-violet-50 text-violet-900' : '')}>
        <th scope="row" className="w-1/3 p-2">{name}</th>
        <td className="p-2">{values.trim()}</td>
      </tr>)}</tbody>
    </table>
    <details className="font-sans text-sm text-slate-600">
      <summary className="cursor-pointer">Original table text</summary>{table[0]}
    </details>
    {text.slice(table.index! + table[0].length)}
  </>;
}

function Evidence({ study: { entry, focus, axis }, route }: Props) {
  const chosen = entry.claims.find(c => c.id === focus)!;
  return <section id="evidence" className={panel + ' scroll-mt-4'}>
    <h3 className="flex items-center gap-2 text-lg font-semibold"><BookOpenIcon className="size-5 text-violet-700"/>Claims and evidence</h3>
    <nav aria-label="Workbook claims" className="my-4 space-y-2">
      {entry.claims.map(c => <Link key={c.id} prefetch={false}
        href={route + '?claim=' + c.id + (axis ? '&axis=' + axis.id : '') + '#evidence'}
        aria-current={c.id === focus ? 'true' : undefined}
        className="block rounded-xl border border-slate-200 p-3 text-sm leading-6 hover:bg-slate-50 aria-[current]:border-violet-400 aria-[current]:bg-violet-50">
        <span className="mb-1 flex flex-wrap items-center justify-between gap-1 text-xs text-slate-600">
          <code>{c.id}</code><span className="capitalize">{c.modality}</span>
        </span>
        <b>{words(c.subject)}</b> <span className="font-medium text-violet-800">{words(c.predicate)}</span> {words(c.object)}
      </Link>)}
    </nav>
    {chosen.evidence.map(({ kind, file, start, end, text, length }, i) =>
      <details key={focus + i} open={i === 0 || !text} className="border-t border-slate-200 py-3 last:pb-0">
        <summary className="cursor-pointer text-sm font-medium text-slate-700">
          {kind} · <code className="text-xs">{file}:{start}–{end}</code>
        </summary>
        {text ? <blockquote tabIndex={0} aria-label={file + ' lines ' + start + ' to ' + end}
          className="mt-3 max-h-80 overflow-auto border-l-2 border-violet-200 pl-4 font-serif text-lg leading-8 whitespace-pre-line">
          <Passage text={text} axis={axis?.name}/>
        </blockquote> : <p className="mt-2 text-sm text-amber-900">
          {length === null ? 'The cited file is unavailable.' : 'Check this citation. The file has ' + length + ' lines.'}
        </p>}
      </details>)}
  </section>;
}

function Relations({ study: { entry, incoming }, route }: Props) {
  return <section className={panel + ' space-y-3 text-sm leading-6'}>
    <h3 className="text-lg font-semibold">Workbook relations</h3>
    {entry.relations.map(r => <div key={r.id} className="border-t border-slate-200 pt-3">
      <span className={label + ' mr-2 text-slate-500'}>{words(r.type)}</span>
      {r.title ? <Link prefetch={false} className={link} href={route + '?entry=' + r.target + '#reading'}>{r.title} →</Link>
        : <span className="text-amber-900">Unresolved target · {r.target} · {r.file}</span>}
      <p className="mt-1 text-slate-700">{r.note}</p>
      <details className="mt-1 text-xs leading-5 text-slate-600" open={r.missing.length > 0}>
        <summary className="cursor-pointer">{r.missing.length ? 'Check claim references' : 'Show references'}</summary>
        <p>From {r.from.join(', ')} · {r.points.join(', ')}</p>
        <p>To {r.to.join(', ')}</p>
        {r.missing.length > 0 && <p className="text-amber-900">Outside the named entries · {r.missing.join(', ')}</p>}
      </details>
    </div>)}
    {incoming.length > 0 && <div className="border-t border-slate-200 pt-3">
      <h4 className={label + ' text-slate-500'}>Referenced by</h4>
      {incoming.map((r, i) => <p key={i}>
        <Link className={link} href={route + '?entry=' + r.id + '#reading'} prefetch={false}>{r.title}</Link> · {words(r.type)}
      </p>)}
    </div>}
  </section>;
}

export function KantReader({ study, route }: Props) {
  const { entry, book, index, entryCount, claimCount } = study;
  return <>
    <Guide study={study} route={route}/>
    <div className="grid gap-5 @4xl/studio:grid-cols-[17rem_minmax(0,1fr)]">
      <Shelf key={book.file} index={index} file={book.file} selected={entry.id} route={route}/>
      <article id="reading" className="min-w-0 scroll-mt-4 space-y-4 [overflow-wrap:anywhere]">
        <section className={panel}>
          <div className="flex flex-wrap items-center justify-between gap-2">
            <p className={label + ' text-violet-700'}>{book.family === 'Logogenesis' ? book.title : book.family + ' · ' + book.title}</p>
            <span className="rounded-full bg-amber-50 px-2 py-1 text-xs font-medium text-amber-900 capitalize">{words(entry.review)}</span>
          </div>
          <h2 className="mt-2 text-2xl font-semibold tracking-tight">{entry.title}</h2>
          {entry.summaries.map((summary, i) => <p key={i} className="mt-3 leading-7 text-slate-700">{summary}</p>)}
          <details className="mt-4 text-sm leading-6">
            <summary className={'cursor-pointer ' + link}>{entry.points.length} key points and review notes</summary>
            {entry.points.map(p => <p className="mt-2" key={p.id}><b>{p.id}</b> · {p.text}</p>)}
            {entry.notes.map((note, i) => <p key={i} className="mt-2 text-slate-600">{note}</p>)}
            <p className="mt-2 font-mono text-xs">{book.file} · {entry.id}</p>
          </details>
        </section>
        <Evidence study={study} route={route}/>
        <Relations study={study} route={route}/>
        <footer className="text-xs text-slate-500">Kant Workbooks · {entryCount} entries · {claimCount} claims</footer>
      </article>
    </div>
  </>;
}
