'use client';

import Link from 'next/link';
import { useState } from 'react';
import { ArrowRightIcon, BookOpenIcon, CodeBracketIcon, ArrowPathIcon } from '@heroicons/react/24/outline';
import { chapterRoot, compileRelation, spheres, type FormRepository, type LogicalForm, type LogicStudy, type Relation } from '@/data/pinakes/logic';
import { production } from '@/data/pinakes/grammar';
import { action, eyebrow } from '../catalog/entries';
import type { LogicData } from '@/model/logic';
import { SdslEditor } from './sdsl';
import { Inferences } from './inferences';

const panel = 'rounded-xl border border-slate-200 bg-white';
const control = 'rounded-lg border border-slate-300 px-3 py-2 text-sm font-medium hover:bg-slate-50 disabled:opacity-40';
const tones = {
  Resolved: 'bg-teal-50 text-teal-900', Pending: 'bg-amber-50 text-amber-900', Rejected: 'bg-rose-50 text-rose-900',
};
const text = (value: string) => value.replaceAll('_', ' ');
const href = (id: string, relation?: string) => '/logic?form=' + encodeURIComponent(id) +
  (relation ? '&relation=' + encodeURIComponent(relation) : '');

function Repository({ repo, form }: { repo: FormRepository; form: LogicalForm }) {
  const [search, setSearch] = useState('');
  const [scope, setScope] = useState(form.path.split('/')[0]);
  const [book, setBook] = useState(form.path);
  const books = [...new Map(repo.forms.filter(f => f.path.startsWith(scope + '/')).map(f => [f.path, f.book]))];
  const visible = repo.forms.filter(f => search.trim()
    ? [f.title, f.id, f.book, f.summary].join(' ').toLowerCase().includes(search.trim().toLowerCase())
    : f.path === book);
  return <aside className={panel + ' min-w-0 self-start p-4'}>
    <h3 className="flex items-center gap-2 font-semibold"><BookOpenIcon className="size-5 text-blue-700"/>Form Repository</h3>
    <input type="search" aria-label="Search all Forms" placeholder="Search all Forms" value={search}
      onChange={e => setSearch(e.target.value)} className={control + ' mt-4 w-full'}/>
    {!search.trim() && <>
      <div className="my-3 flex flex-wrap gap-1">
        {Object.keys(spheres).map(key => <button key={key} aria-pressed={scope === key} onClick={() => {
          setScope(key);
          const first = repo.forms.find(f => f.path.startsWith(key + '/'));
          if (first) setBook(first.path);
        }} className="rounded-md px-2 py-1.5 text-xs font-semibold capitalize text-slate-600 hover:bg-blue-50 aria-pressed:bg-blue-700 aria-pressed:text-white">{key}</button>)}
      </div>
      <select aria-label="Workbook" className={control + ' w-full'} value={book} onChange={e => setBook(e.target.value)}>
        {books.map(([path, name]) => <option key={path} value={path}>{path.split('/')[1]} · {name}</option>)}
      </select>
    </>}
    <nav aria-label="Logical Forms" className="mt-3 max-h-96 space-y-1 overflow-y-auto">
      {visible.map(f => <Link key={f.id} prefetch={false} href={href(f.id)} aria-current={form.id === f.id ? 'page' : undefined}
        className="block rounded-lg px-3 py-2 text-sm leading-5 text-slate-700 hover:bg-slate-50 aria-[current=page]:bg-blue-50 aria-[current=page]:font-semibold aria-[current=page]:text-blue-800">
        {search.trim() && <span className="block text-xs text-slate-500">{f.book}</span>}
        {f.title}</Link>)}
      {!visible.length && <p className="p-2 text-sm text-slate-500">No matching Forms.</p>}
    </nav>
    <a className={action + ' mt-3 border-t border-slate-200 pt-3'} href="#compiler"><CodeBracketIcon className="size-5"/>Inspect {repo.compiler.name}</a>
  </aside>;
}

function Claims({ form, sources, relation }: { form: LogicalForm; sources: Record<string, string[]>; relation: Relation }) {
  const outside = (e: LogicalForm['claims'][number]['evidence'][number]) =>
    e.end > (sources[e.file]?.length ?? 0) || e.start < 1 || e.end < e.start;
  return <div className={panel + ' p-5'}>
    <div className="flex flex-wrap items-center justify-between gap-2">
      <span className={eyebrow + ' text-blue-700'}>{form.path.split('/').slice(0, 2).join(' / ')} / {form.book}</span>
      <span className="rounded-md bg-amber-50 px-2 py-1 text-xs text-amber-900">{text(form.review)}</span>
    </div>
    <h3 className="mt-2 text-xl font-semibold first-letter:uppercase">{form.title}</h3>
    <p className="mt-2 text-sm leading-6 text-slate-600">{form.summary}</p>
    <p className="mt-2 break-words font-mono text-xs text-slate-500">{form.id}</p>
    <h4 className={eyebrow + ' mb-2 mt-5 text-slate-500'}>Claims & source text</h4>
    {form.claims.map(c => <details key={c.id} className="border-t border-slate-200 py-2 text-sm">
      <summary className="cursor-pointer leading-6">
        <span className="font-mono text-xs text-blue-700">{c.id.split('-').at(-1)}</span>{' '}
        <strong>{text(c.subject)}</strong> <span className="text-blue-700">{text(c.predicate)}</span> {text(c.object)}
        {c.evidence.some(outside) && <span className="ml-2 text-xs font-semibold text-amber-900">Check citation</span>}
        {relation.from.includes(c.id) && <span className="ml-2 rounded bg-blue-50 px-1.5 py-0.5 text-xs text-blue-700">source</span>}
      </summary>
      {c.evidence.map(e => {
        const lines = sources[e.file] ?? [];
        return <div key={e.file + e.start} className="my-2 rounded-lg bg-slate-50 p-3">
          <p className="mb-2 break-words font-mono text-xs">{e.file} · {e.start}–{e.end}</p>
          {outside(e)
            ? <p className="text-amber-900">Citation outside this source. Check the Workbook.</p>
            : <div className="max-h-64 overflow-y-auto leading-6">{lines.slice(e.start - 1, e.end).map((line, i) =>
              <div key={i} className="flex"><span className="mr-3 w-7 shrink-0 select-none text-right font-mono text-xs leading-6 text-slate-500">{e.start + i}</span>{line}</div>)}</div>}
        </div>;
      })}
    </details>)}
    <p className="mt-2 break-all text-xs text-slate-500">{chapterRoot}/{form.path}</p>
    <Link className={action + ' mt-3'} prefetch={false} href={'/logic?study=' + encodeURIComponent(form.path)}>Read this Workbook’s inference study →</Link>
  </div>;
}

function Run({ repo, form, relation }: { repo: FormRepository; form: LogicalForm; relation: Relation }) {
  const [proposed, setProposed] = useState(relation.to);
  const [step, setStep] = useState(0);
  const { chart, status, destination, candidate, reason } = compileRelation(repo, form, relation, proposed);
  const changed = proposed?.join() !== relation.to?.join();
  const steps = ['Read', 'Resolve', 'Warrant'];
  return <div className="space-y-4">
    <ol className="flex gap-1 border-b border-slate-200">
      {steps.map((label, n) => <li key={label}><button aria-current={n === step ? 'step' : undefined}
        onClick={() => setStep(n)} className="border-b-2 border-transparent px-3 py-2 text-sm font-semibold text-slate-500 aria-[current=step]:border-blue-700 aria-[current=step]:text-blue-700">
        {n + 1} · {label}</button></li>)}
    </ol>
    <p className="text-sm leading-6">{relation.note}</p>
    <div className="rounded-lg bg-slate-950 p-4 font-mono text-xs leading-6 text-slate-100">
      <div className="break-all">{relation.from.join(' + ')}</div>
      <div className="text-teal-300">↓ {relation.type}</div>
      <div className="break-all">{relation.to?.join(' + ') ?? relation.target + ' · pending'}</div>
    </div>
    <div className="flex flex-wrap items-center justify-between gap-2 text-sm">
      <span className="break-all text-slate-500">{relation.workbook}</span>
      {destination && <Link className={action} href={href(destination.id)} prefetch={false}>Open target Form <ArrowRightIcon className="size-4"/></Link>}
    </div>
    {step === 0 && <p className="text-sm text-slate-600">The Workbook records this relation. Resolve its references against both entries.</p>}
    {step > 0 && <>
      {destination && proposed && <fieldset className="space-y-2">
        <legend className={eyebrow + ' mb-2 text-slate-600'}>Test target claims · local simulation</legend>
        {destination.claims.map(c => <label key={c.id} className="flex cursor-pointer items-start gap-2 text-sm leading-5">
          <input type="checkbox" className="mt-1 rounded text-blue-700" checked={proposed.includes(c.id)}
            onChange={() => {
              const next = new Set(proposed);
              if (next.has(c.id)) next.delete(c.id); else next.add(c.id);
              setProposed(destination.claims.map(claim => claim.id).filter(id => next.has(id)));
              setStep(1);
            }}/>
          <span><b>{c.id.split('-').at(-1)}</b> · {text(c.subject)} {text(c.predicate)} {text(c.object)}</span>
        </label>)}
        {changed && <button className={action} onClick={() => setProposed(relation.to)}>Restore cited claims</button>}
      </fieldset>}
      <div aria-live="polite" className={'rounded-lg p-4 text-sm ' + tones[status]}>
        <p className="font-semibold">{changed ? 'Simulation · ' : ''}{status} · {chart.readings.length} complete {chart.readings.length === 1 ? 'reading' : 'readings'}</p>
        <p className="mt-1">{reason}</p>
      </div>
      <details className="text-sm">
        <summary className="cursor-pointer font-medium">Feature chart · {chart.edges.length} edges</summary>
        <ol className="mt-2 space-y-1">{chart.edges.map((edge, i) => <li key={i} className="break-all rounded bg-slate-50 p-2 font-mono text-xs leading-5">
          [{edge.start}, {edge.end}) {edge.category} · {Object.entries(edge.features).map(([k, v]) => k + '=' + v).join(' · ')}
        </li>)}</ol>
      </details>
    </>}
    {step === 2 && <div className="border-l-4 border-amber-400 pl-4">
      <h4 className="font-semibold">{candidate ? 'Logical warrant remains open' : 'No candidate link'}</h4>
      <p className="mt-1 text-sm leading-6">{candidate
        ? 'The chart binds the references. What in the source determination requires this relation to the target? The compiler has no rule that establishes that necessity.'
        : 'The compiler needs a unique binding before it can present a link for review.'}</p>
      {candidate && <details className="mt-2 text-sm"><summary className="cursor-pointer">Inspect compiler output</summary>
        <pre className="mt-2 overflow-auto rounded bg-slate-100 p-3 text-xs">{JSON.stringify(candidate, null, 2)}</pre></details>}
    </div>}
    <div className="flex flex-wrap items-center gap-3">
      {step < 2 && <button className="inline-flex items-center gap-2 rounded-lg bg-blue-700 px-4 py-2 text-sm font-semibold text-white hover:bg-blue-800"
        onClick={() => setStep(step + 1)}>{step === 0 ? 'Resolve references' : 'Examine warrant'} <ArrowRightIcon className="size-4"/></button>}
      {step > 0 && <button className={action} onClick={() => { setProposed(relation.to); setStep(0); }}><ArrowPathIcon className="size-4"/>Reset</button>}
    </div>
  </div>;
}

type Study = Extract<LogicStudy, { selected: string }>;

function ChapterStudy({ model }: { model: Study }) {
  const { repository: repo, sources, selected, initialRelation } = model;
  const form = repo.forms.find(f => f.id === selected)!;
  const [relation, choose] = useState(form.relations.find(r => r.id === initialRelation) ??
    form.relations.find(r => r.type === 'transitions_to') ?? form.relations[0]);
  const results = repo.forms.flatMap(f => f.relations.map(r => ({
    form: f, relation: r, status: compileRelation(repo, f, r).status,
  })));
  const open = results.filter(r => r.status !== 'Resolved');
  return <section className="space-y-4">
    <nav className="flex flex-wrap gap-4">
      <Link className={action} href="/catalog">← Catalog</Link>
      <Link className={action} href="/logic?view=sdsl">Logic Widgets · SDSL editor →</Link>
      <Link prefetch={false} className={action} href="/logic?study=concept/subject/syllogism/SYLLOGISM-PART-B-WORKBOOK.md">Inference studies · Induction →</Link>
      <Link prefetch={false} className={action} href="/logicframe?study=dhatu">LogicFrame Major Mode · Dhātu 1.01 →</Link>
    </nav>
    <div className="rounded-xl bg-slate-950 p-5 text-white">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div><p className={eyebrow + ' text-teal-300'}>Pinakes · BEC · Studio simulation</p>
          <h2 className="mt-1 text-2xl font-semibold">Logic</h2></div>
        <p className="text-sm text-slate-300">{new Set(repo.forms.map(f => f.path)).size} Workbooks · {repo.forms.length} candidate Forms · {results.length} relations</p>
      </div>
      <details className="mt-3">
        <summary className="cursor-pointer text-sm text-blue-100">Inspect references · {results.length - open.length} resolved
          {' · '}{open.filter(r => r.status === 'Pending').length} pending · {open.filter(r => r.status === 'Rejected').length} rejected</summary>
        <div className="mt-3 grid gap-2 @3xl/studio:grid-cols-2">
          {open.map(item => <Link key={item.form.id + item.relation.id} prefetch={false}
            href={href(item.form.id, item.relation.id)} className="break-words rounded-md bg-white/10 p-2 text-xs hover:bg-white/20">
            <b className={item.status === 'Pending' ? 'text-amber-200' : 'text-rose-200'}>{item.status}</b> · {item.form.book} / {item.relation.id} → {item.relation.target}
          </Link>)}
        </div>
      </details>
    </div>
    <div className="grid gap-4 @3xl/studio:grid-cols-[17rem_minmax(0,1fr)]">
      <Repository repo={repo} form={form}/>
      <div className="min-w-0 space-y-4">
        <Claims form={form} sources={sources} relation={relation}/>
        <section id="compiler" className={panel + ' scroll-mt-4 space-y-3 p-5'}>
          <h3 className="text-xl font-semibold">{repo.compiler.name}</h3>
          <details className="text-sm">
            <summary className="cursor-pointer text-blue-700">Compiler Form · {repo.compiler.id}</summary>
            <p className="mt-2 leading-6">The same variable must bind the same entry or claim IDs on both sides. The chart uses these productions to read a source, relation and destination.</p>
            {repo.compiler.rules.map(rule => <code key={rule.head.category}
              className="mt-2 block whitespace-pre-wrap break-words rounded bg-slate-100 p-3 text-xs leading-5">
              {production(rule).replace(' -> ', ' →\n  ').replace('] Claim', ']\n  Claim').replace('] Destination', ']\n  Destination')}
            </code>)}
          </details>
          <label className="block"><span className={eyebrow + ' text-slate-500'}>Workbook relation</span>
            <select value={relation.id} className={control + ' mt-1 w-full'} onChange={e => choose(form.relations.find(r => r.id === e.target.value)!)}>
              {form.relations.map(r => <option key={r.id} value={r.id}>{r.id} · {r.type} → {r.target}</option>)}
            </select>
          </label>
          <Run key={relation.id} repo={repo} form={form} relation={relation}/>
        </section>
      </div>
    </div>
  </section>;
}

export default function Logic({ model }: { model: LogicData; route: string }) {
  if ('editor' in model) return <SdslEditor />;
  if ('inference' in model) return <Inferences key={model.inference.book.path} study={model.inference}/>;
  if (!model.repository) return <div role="alert" className={panel + ' p-5'}>{model.error}{' '}
    <Link className={action} href="/logic">Open Ground</Link></div>;
  return <main className="mx-auto w-full max-w-6xl"><ChapterStudy key={model.selected + model.initialRelation} model={model}/></main>;
}
