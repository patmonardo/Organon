'use client';

import Link from 'next/link';
import { useEffect, useRef, useState } from 'react';
import { BookOpenIcon, ChevronLeftIcon, ChevronRightIcon, MagnifyingGlassIcon } from '@heroicons/react/24/outline';
import { methodHref } from '@/data/directory/entries';
import type { AgentBook, AgentData } from '@/model/agent';
import type { Workbook, Claim, Passage } from '@/data/agent/kosa';
import { TransitionStudy } from './inquiry';
import { Base, EvidenceList, Prose, Review } from './reading';

const caption = 'text-[0.68rem] font-semibold uppercase tracking-[0.14em]';
const card = 'rounded-xl border border-slate-200 bg-white';
const link = 'font-semibold text-blue-700 hover:underline';
const normalize = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
const human = (s: string) => s.replaceAll('_', ' ');
const verseLink = (verse: string) => '/agent?verse=' + verse;

function Shelf({ book }: { book: Workbook }) {
  const { reading, index } = book;
  const [chapter, scope] = useState(reading.chapter);
  const [query, search] = useState('');
  const list = useRef<HTMLElement>(null);
  const term = normalize(query.trim());
  const results = index.filter(r => term
    ? normalize([r.verse, r.title, r.chapter, r.search, ...r.claims].join(' ')).includes(term)
    : r.chapter === chapter);
  useEffect(() => {
    const nav = list.current;
    const row = nav?.querySelector<HTMLElement>('[aria-current]');
    if (nav) nav.scrollTop = row && !term ? row.offsetTop - 70 : 0;
  }, [chapter, term, reading.verse]);
  return <aside className={card + ' min-w-0 self-start overflow-hidden @4xl/studio:sticky @4xl/studio:top-5'}>
    <div className="space-y-3 p-4 pb-2">
      <div className="flex items-center justify-between">
        <h2 className="font-semibold">Kośa Workbooks</h2>
        <span className="text-xs tabular-nums text-slate-500">{index.length} verses</span>
      </div>
      <label className="relative block">
        <MagnifyingGlassIcon className="absolute left-3 top-2.5 size-4 text-slate-500"/>
        <input type="search" aria-label="Search verses and claims" value={query} onChange={e => search(e.target.value)}
          placeholder="Verse, term or claim" className="w-full rounded-lg border-slate-300 pl-9 text-sm"/>
      </label>
      {term ? <p className="text-xs text-slate-500" role="status">{results.length} matches across all chapters</p> :
        <div className="flex gap-1 rounded-lg bg-slate-100 p-1">
          {[...new Set(index.map(r => r.chapter))].map(name => <button key={name} aria-pressed={name === chapter}
            onClick={() => scope(name)} className="flex-1 rounded-md px-1 py-1.5 text-sm font-medium text-slate-600 aria-pressed:bg-white aria-pressed:text-blue-800 aria-pressed:shadow-sm">{name}</button>)}
        </div>}
    </div>
    <nav ref={list} aria-label="Kārikās" className="relative mx-2 mb-2 max-h-44 space-y-1 overflow-y-auto @4xl/studio:max-h-[58vh]">
      {results.map(r => <Link key={r.verse} prefetch={false} aria-current={reading.verse === r.verse ? 'page' : undefined}
        href={r.claims.includes(term) ? '/agent?claim=' + term : verseLink(r.verse)}
        className="flex gap-2 rounded-lg p-2.5 text-sm leading-5 text-slate-700 hover:bg-slate-50 aria-[current=page]:bg-blue-50 aria-[current=page]:font-semibold aria-[current=page]:text-blue-800">
        <span className="shrink-0 font-mono text-xs leading-5 text-slate-500">{r.verse}</span>{r.title}
      </Link>)}
      {!results.length && <p className="p-3 text-sm text-slate-600">Try a verse such as 2.53 or a term such as Basis.</p>}
    </nav>
  </aside>;
}

function Relations({ book, claim, open }: { book: Workbook; claim: Claim; open: (p: Passage) => void }) {
  const { links, labels } = book;
  const entries = links.filter(({ metadata: m }) => [...m.sourceClaimIds, ...m.targetClaimIds].includes(claim.id) ||
    (!m.targetClaimIds.length && book.reading.topics.some(t => t.id === m.targetEntryId && t.claims.some(c => c.id === claim.id))));
  function endpoint(topic: string, ids: string[]) {
    return (ids.length ? ids : [topic]).map(id => id === claim.id
      ? <b key={id} className="font-medium text-slate-600">This claim</b>
      : <Link key={id} className={link} prefetch={false} href={'/agent?' + (ids.length ? 'claim=' : 'topic=') + id}>
        {labels[id].verse} · {ids.length ? id.split('-').at(-1) : 'Topic'} · {labels[id].label}
      </Link>).flatMap((item, i) => i ? [' + ', item] : [item]);
  }
  return <section className="space-y-3">
    <h3 className="font-semibold">Relations <span className="font-normal text-slate-500">· {entries.length}</span></h3>
    {!entries.length && <p className="text-sm text-slate-600">No Workbook relation cites this claim.</p>}
    {entries.map(({ id, relation, metadata: m }) => <div key={id} className={card + ' space-y-2 p-4 text-sm leading-6'}>
      <div className="space-y-1">
        <p>{endpoint(m.sourceEntryId, m.sourceClaimIds)}</p>
        <p className="font-mono text-xs font-semibold text-teal-800">↓ {relation}</p>
        <p>{endpoint(m.targetEntryId, m.targetClaimIds)}</p>
      </div>
      {!m.targetClaimIds.length && <p className="text-xs font-medium text-teal-800">This relation names the topic as a whole.</p>}
      <p className="border-t border-slate-100 pt-2 text-slate-600">{m.note}</p>
      <p className="break-all font-mono text-xs text-slate-500">{id} · L{m.line}</p>
      <EvidenceList current={book.reading.verse} evidence={m.evidence} open={open}/>
    </div>)}
  </section>;
}

const tabs = ['Base', 'Workbook', 'Distillation'] as const;
function Study({ book }: { book: AgentBook }) {
  const { reading, index } = book;
  const position = index.findIndex(r => r.verse === reading.verse);
  const [tab, setTab] = useState<typeof tabs[number] | 'Inquiry'>(book.passage ? 'Base' : book.startInquiry ? 'Inquiry' : 'Workbook');
  const [selected, select] = useState(book.focus);
  const claim = reading.topics.flatMap(t => t.claims).find(c => c.id === selected)!;
  const [passage, setPassage] = useState<Passage>(book.passage ?? { study: 'kārikā', start: 1, end: 1 });
  const content = useRef<HTMLDivElement>(null);
  function open(p: Passage) {
    setPassage(p);
    setTab('Base');
    content.current?.scrollIntoView({ block: 'start' });
  }
  return <article className="min-w-0 space-y-4 [overflow-wrap:anywhere]">
    <header className="rounded-xl bg-slate-950 p-5 text-white sm:p-6">
      <div className="flex items-center justify-between gap-3">
        <p className={caption + ' text-teal-300'}>{reading.chapter} · {reading.verse}</p>
        <div className="flex items-center gap-2">
          <span className="mr-1 text-xs text-slate-300">Review pending</span>
          {[-1, 1].map(delta => {
            const neighbour = index[position + delta];
            const Icon = delta < 0 ? ChevronLeftIcon : ChevronRightIcon;
            return neighbour && <Link key={delta} aria-label={delta < 0 ? 'Previous verse' : 'Next verse'} prefetch={false}
              href={verseLink(neighbour.verse)} className="rounded-md border border-slate-600 p-1 hover:bg-slate-800"><Icon className="size-4"/></Link>;
          })}
        </div>
      </div>
      <h2 className="mt-2 text-xl font-semibold leading-snug sm:text-2xl">{reading.title}</h2>
      <p lang="sa-Latn" className="mt-4 whitespace-pre-line border-t border-white/15 pt-4 font-serif text-base leading-7 text-slate-200 sm:text-lg">{reading.iast}</p>
    </header>
    <div ref={content} className="scroll-mt-3">
      <div className="flex flex-wrap gap-1 border-b border-slate-200">
        {(book.inquiry ? [...tabs, 'Inquiry'] as const : tabs).map(name => <button key={name} aria-pressed={name === tab} onClick={() => setTab(name)}
          className="border-b-2 border-transparent px-2 py-2.5 text-sm font-semibold text-slate-600 aria-pressed:border-blue-700 aria-pressed:text-blue-700 sm:px-4">{name}</button>)}
      </div>
    </div>
    {book.inquiryError && <p role="alert">{book.inquiryError}</p>}
    {book.inquiry && <div hidden={tab !== 'Inquiry'}>
      <TransitionStudy study={book.inquiry} open={open}/>
    </div>}
    {tab === 'Inquiry' ? null : tab === 'Base' ? <Base reading={reading} passage={passage} open={open}/> :
      tab === 'Distillation' ? <section className={card + ' p-5 font-serif text-lg'}>
        <p className={caption + ' mb-3 font-sans text-teal-800'}>Principle · {reading.verse}</p>
        <Prose body={reading.principle} verse={reading.verse} open={open}/>
      </section> : <>
        <div className="text-sm text-slate-700"><Prose body={reading.note} verse={reading.verse} open={open}/></div>
        {reading.topics.map(t => <section key={t.id} className={card + ' overflow-hidden'}>
          <h3 className="px-4 pt-4 text-base font-semibold">{t.label}</h3>
          <details className="px-4 py-2 text-sm text-slate-600">
            <summary className="cursor-pointer">Key points · {t.points.length}</summary>
            <ul className="ml-4 mt-2 list-disc space-y-1">{t.points.map(point => <li key={point}>{point}</li>)}</ul>
          </details>
          {t.claims.map(c => <div key={c.id} className="border-t border-slate-200">
            <button aria-expanded={c.id === selected} onClick={() => select(c.id)}
              className="block w-full border-l-[3px] border-transparent px-4 py-3 text-left text-sm leading-6 hover:bg-slate-50 aria-expanded:border-blue-700 aria-expanded:bg-blue-50/60">
              <span className="mb-1 flex flex-wrap justify-between gap-x-2 text-xs text-slate-600">
                <span className="font-mono">{c.id}</span><span>{human(c.metadata.modality)}</span>
              </span>
              <b>{c.metadata.subject}</b> <span className="font-semibold text-teal-800">{human(c.metadata.predicate)}</span> {c.metadata.object}
            </button>
            {c.id === selected && <section className="border-l-[3px] border-blue-700 bg-blue-50/60 px-4 pb-3">
              <EvidenceList current={book.reading.verse} evidence={c.metadata.evidence} open={open}/>
              <div className="flex flex-wrap items-center justify-between gap-2 text-xs">
                <span className="font-mono text-slate-500">{reading.path} · L{c.metadata.line}</span>
                <a className={link} href="#claim-review">Review and relations ↓</a>
                <Link className={link} prefetch={false} href={'/agent?claim=' + c.id}>Claim permalink</Link>
              </div>
            </section>}
          </div>)}
        </section>)}
        <div className="rounded-lg border-l-4 border-amber-400 bg-amber-50 px-4 py-3 text-sm text-amber-950">
          <h3 className="mb-1 font-semibold">Review & continuation</h3>
          <Prose body={reading.qualification} verse={reading.verse} open={open}/>
        </div>
        <div id="claim-review" className="space-y-3">
          <p className="break-all font-mono text-xs text-slate-500">{selected}</p>
          <Review key={selected} claim={claim}/>
          <Relations book={book} claim={claim} open={open}/>
        </div>
        <details className="text-sm">
          <summary className="cursor-pointer font-semibold">Original Workbook · {reading.verse}</summary>
          <pre className="mt-3 max-h-96 overflow-auto whitespace-pre-wrap rounded-lg bg-slate-100 p-4 text-xs leading-5">{reading.workbook}</pre>
        </details>
      </>}
  </article>;
}

export default function Agent({ model }: { model: AgentData; route: string }) {
  if ('error' in model) return <main><p role="alert">{model.error}</p><Link className={link} href="/agent">Open Agent</Link></main>;
  return <main className="mx-auto w-full max-w-6xl space-y-5">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <div className="flex items-center gap-3">
        <span className="rounded-xl bg-blue-700 p-2.5 text-white"><BookOpenIcon className="size-7"/></span>
        <div><p className={caption + ' text-blue-700'}>Abhidharmakośa · Knowledge Base</p>
          <h1 className="text-3xl font-semibold tracking-tight">Agent</h1></div>
      </div>
      <div className="text-sm text-slate-600">
        <p>{model.counts.topics} topics · {model.counts.claims} claims · {model.counts.relations} relations</p>
        {model.reading.verse === '1.01' && <Link prefetch={false} className={link + ' mr-4'} href="/logicframe?study=dhatu">Edit in LogicFrame →</Link>}
        {!model.inquiry && !model.inquiryError && <Link prefetch={false} className={link + ' mr-4'} href="/agent?verse=3.27&study=inquiry">Try a guided inquiry →</Link>}
        <Link prefetch={false} href={methodHref('agent.claim')} className={link}>Inspect agent.claim →</Link>
      </div>
    </header>
    <div className="grid gap-5 @4xl/studio:grid-cols-[18rem_minmax(0,1fr)]">
      <Shelf key={model.reading.chapter} book={model}/>
      <Study key={[model.focus, model.startInquiry, model.passage?.study, model.passage?.start, model.passage?.end].join('/')} book={model}/>
    </div>
  </main>;
}
