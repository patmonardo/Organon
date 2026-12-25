import { type ReactNode, useEffect, useRef, useState, useTransition } from 'react';
import { ArrowLeftIcon, ArrowTopRightOnSquareIcon, BookOpenIcon, ChevronRightIcon,
  LanguageIcon, MagnifyingGlassIcon, UserIcon } from '@heroicons/react/24/outline';
import { Choices } from './choices';
import { findHubs } from '@/(controller)/baseframe/actions';
import type { CatalogPage, HubQuery } from '@/data/pinakes/hubs';

type Hub = CatalogPage['records'][number];
type Location = { query: HubQuery; selected: number; via?: string };
const shelves = { selected: 'Studio selections', connected: 'Linked within this sample', english: 'English language tag', all: 'All catalog records' };
const languages: Record<string, string> = {
  eng: 'English', spa: 'Spanish', fre: 'French', ger: 'German', rus: 'Russian', ita: 'Italian',
  chi: 'Chinese', lat: 'Latin', jpn: 'Japanese', afr: 'Afrikaans', ara: 'Arabic', heb: 'Hebrew',
  pol: 'Polish', san: 'Sanskrit', por: 'Portuguese', grc: 'Ancient Greek',
};
const predicates: Record<string, [string, string]> = {
  translationof: ['Translation of', 'Translated as'], arrangementof: ['Arrangement of', 'Arranged as'],
  relatedwork: ['Related work', 'Related work'], related: ['Related to', 'Related to'],
  containerof: ['Contains', 'Contained in'], containedin: ['Contained in', 'Contains'],
  basedon: ['Based on', 'Basis for'], continuedby: ['Continued by', 'Continues'],
  motionpictureadaptationof: ['Film adaptation of', 'Adapted as a film'],
};
const link = 'font-medium text-blue-700 hover:underline disabled:text-slate-400';
const caption = 'text-[0.68rem] font-semibold uppercase tracking-[0.14em] text-slate-500';
const key = (uri: string) => uri.split('/').at(-1)!;
const num = (n: number) => n.toLocaleString('en-US');

function External({ uri, text }: { uri: string; text: string }) {
  return uri.startsWith('http://id.loc.gov/') || uri.startsWith('https://id.loc.gov/')
    ? <a href={uri.replace(/^http:/, 'https:')} target="_blank" rel="noreferrer" className={link}>
      {text} <ArrowTopRightOnSquareIcon className="inline size-3.5" /></a>
    : <span>{uri}</span>;
}

type Follow = (state: Location) => void;

function relationship(r: Hub['relations'][number]) {
  const label = predicates[r.kind]?.[r.reverse ? 1 : 0];
  if (label) return label;
  return (r.reverse ? 'Incoming · ' : '') + (/^n[0-9a-f]{32}b/.test(r.kind) ? 'Related resource' : r.kind);
}

function Related({ row, follow }: { row: Hub['relations'][number]; follow: Follow }) {
  return row.id ? <button className={link + ' flex w-full items-center justify-between gap-3 text-left'}
    onClick={() => follow({ query: { hub: row.id, shelf: 'all' }, selected: 0 })}>
    {row.title}<ChevronRightIcon className="size-4 shrink-0" /></button> :
    <p><External uri={row.uri} text="Open linked record" /> <span className="text-xs text-slate-500">· Outside this sample</span></p>;
}

function Branch({ path, children }: { path: string; children: ReactNode }) {
  return <li className="relative ml-4 border-l border-slate-300 pt-3 pl-6 last:border-transparent">
    <span aria-hidden className="absolute top-0 -left-px h-7 w-6 rounded-bl-lg border-b border-l border-slate-300" />
    <div className="rounded-lg border border-slate-200 bg-white px-3 py-2">
      <p className="font-mono text-xs leading-5 text-teal-800">{path}</p>
      {children}
    </div>
  </li>;
}

function Graph({ hub, follow }: { hub: Hub; follow: Follow }) {
  return <div className="p-4 text-sm">
    <p className="mb-3 text-slate-600">Read each branch from the Hub. Arrows follow the stored Links.
      A left arrow traces an incoming relationship back to its source.</p>
    <div className="rounded-lg bg-slate-900 px-4 py-3 font-semibold text-white">
      <span className="mr-2 font-mono text-xs text-cyan-200">Hub · {hub.id}</span>{hub.titles[0]}
    </div>
    <ul>
      {hub.titles.map((t, i) => <Branch key={i} path="title → Title → mainTitle">{t}</Branch>)}
      {hub.variants.map((t, i) => <Branch key={'v' + i} path="title → VariantTitle → mainTitle">{t}</Branch>)}
      {hub.agents.map(a => <Branch key={a.links.join('/')} path={'contribution → ' + a.contribution + ' → agent → ' + a.id}>
        <div className="flex flex-wrap justify-between gap-2">
          <External uri={a.uri} text={a.name ?? key(a.uri)} />
          {a.hubs > 1 && <button className={link} onClick={() => follow({ query: { agent: a.id, shelf: 'all' }, selected: 0, via: a.name ?? key(a.uri) })}>Browse {a.hubs} Hubs →</button>}
        </div>
      </Branch>)}
      {hub.relations.map((r, i) => <Branch key={'r' + i}
        path={(r.reverse ? '← associatedResource ← relation ← Hub' : 'relation → associatedResource → Hub') + ' · ' + relationship(r)}>
        <Related row={r} follow={follow} />
      </Branch>)}
      {hub.languages.map(uri => <Branch key={uri} path="language → Language"><External uri={uri} text={languages[key(uri)] ?? key(uri)} /></Branch>)}
      {hub.citations.map((c, i) => <Branch key={'c' + i} path="note → preferredCitation">{c}</Branch>)}
      {hub.identifiers.map((id, i) => <Branch key={'id' + i} path="identifiedBy → Identifier → value">{id}</Branch>)}
    </ul>
  </div>;
}

function RecordView({ hub, follow, mode, change }: {
  hub: Hub; follow: Follow; mode: 'record' | 'graph'; change: (mode: 'record' | 'graph') => void;
}) {
  const agents = hub.agents.filter((a, i) => hub.agents.findIndex(b => a.id === b.id) === i);
  const tags = hub.languages.map(uri => languages[key(uri)] ?? key(uri));
  const variant = hub.variants.includes(hub.title);
  const headings = [...new Set([...hub.titles, ...hub.variants])].filter(t => t !== hub.title);
  return <article aria-label="Hub record" className="min-w-0 rounded-xl border border-slate-200 bg-white text-sm leading-6">
    <header className="rounded-t-xl border-b border-blue-100 bg-gradient-to-br from-blue-50 to-slate-50 p-5 sm:p-6">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <span className="flex items-center gap-2 text-xs font-semibold uppercase tracking-widest text-blue-800">
          <BookOpenIcon className="size-5" />BIBFRAME Hub</span>
        <Choices label="Hub perspective" value={mode} options={{ record: 'Record', graph: 'Graph' }} select={change} />
      </div>
      <h2 className="mt-4 font-serif text-3xl leading-tight tracking-tight text-slate-950 sm:text-4xl">{hub.title}</h2>
      {hub.translation && <p className="mt-2 text-sm text-blue-900">English reading by Studio</p>}
      {variant && <p className="mt-2 text-sm text-blue-900">Variant title in the catalog</p>}
      {hub.title !== hub.titles[0] && <p className="mt-1 text-slate-700">Catalog title · <cite>{hub.titles[0]}</cite></p>}
      <div className="mt-3 flex flex-wrap items-center justify-between gap-2">
        {!!tags.length && <span className="flex items-center gap-2 text-slate-700"><LanguageIcon className="size-4" />{tags.join(' · ')}</span>}
        <External uri={hub.uri} text="Library of Congress" />
      </div>
    </header>
    {mode === 'graph' ? <Graph hub={hub} follow={follow} /> : <div className="space-y-5 p-5 sm:p-6">
      <section>
        <h3 className={caption}>Contributors</h3>
        {!agents.length && <p className="mt-1 text-slate-600">This sample has no contribution path for this Hub.</p>}
        {agents.map(a => {
          const name = a.name ?? key(a.uri);
          return <div key={a.id} className="mt-2 flex flex-wrap items-center justify-between gap-2">
            <div className="flex items-center gap-3">
              <span className="rounded-full bg-slate-100 p-2"><UserIcon className="size-5" /></span>
              <div><External uri={a.uri} text={name} />
                <p className="text-xs text-slate-500">{a.primary ? 'Primary contribution' : 'Contribution'} · {num(a.hubs)} {a.hubs === 1 ? 'Hub' : 'Hubs'} in this sample</p>
              </div>
            </div>
            {a.hubs > 1 && <button className={link} onClick={() => follow({ query: { agent: a.id, shelf: 'all' }, selected: 0, via: name })}>
              Browse {a.hubs} Hubs →</button>}
          </div>;
        })}
      </section>
      {!!hub.relations.length && <section>
        <h3 className={caption}>Related records</h3>
        {hub.relations.map((r, i) => <div key={i} className="mt-2 border-l-2 border-teal-500 bg-teal-50/60 px-4 py-2">
          <p className="text-xs font-semibold text-teal-800">{relationship(r)}</p>
          <Related row={r} follow={follow} />
        </div>)}
      </section>}
      {!!hub.citations.length && <section>
        <h3 className={caption}>Sources cited by the catalog</h3>
        {hub.citations.map((c, i) => <blockquote key={i} className="mt-1 font-serif text-lg leading-6">{c}</blockquote>)}
      </section>}
      {headings.length > 0 && <details open={headings.length <= 4}>
        <summary className="cursor-pointer font-medium">All titles · {headings.length + 1}</summary>
        {[...new Set([...hub.titles, ...hub.variants])].map(t =>
          <div key={t} className="mt-1 grid grid-cols-[5rem_1fr] gap-2">
            <span className="text-slate-500">{hub.titles.includes(t) ? 'Title' : 'Variant'}</span><span>{t}</span>
          </div>)}
      </details>}
      <details className="border-t border-slate-200 pt-3">
        <summary className="cursor-pointer font-semibold text-slate-700">Identifiers and BaseFrame paths</summary>
        <div className="mt-2 space-y-2 font-mono text-xs leading-5">
          <p>Hub {hub.id} · {key(hub.uri)}</p>
          {!!hub.identifiers.length && <p>Catalog IDs · {hub.identifiers.join(' · ')}</p>}
          {hub.headings.map((h, i) => <p key={i}>MARC · {h}</p>)}
          {hub.agents.map(a => <div key={a.links.join('/')}>
            <p>{hub.id} → {a.contribution} → {a.id} · {a.name ?? key(a.uri)}</p>
            <p className="text-slate-500">Type, contribution and agent Links · {a.links.join(' / ')}</p>
          </div>)}
        </div>
      </details>
    </div>}
  </article>;
}

export function HubCatalog({ initialHub }: { initialHub?: string }) {
  const [mode, change] = useState<'record' | 'graph'>('record');
  const [page, setPage] = useState<CatalogPage>();
  const [location, setLocation] = useState<Location>({ query: initialHub ? { hub: initialHub, shelf: 'all' } : {}, selected: 0 });
  const [history, remember] = useState<Location[]>([]);
  const [input, edit] = useState('');
  const [busy, start] = useTransition();
  const [error, fail] = useState(false);
  const record = useRef<HTMLDivElement>(null);
  const { query, selected, via } = location;
  const hub = page?.records[selected];
  const shelf = query.shelf ?? 'selected';
  const end = page ? page.offset + page.records.length : 0;
  useEffect(() => {
    let active = true;
    findHubs(initialHub ? { hub: initialHub, shelf: 'all' } : {}).then(result => { if (active) setPage(result); }, () => { if (active) fail(true); });
    return () => { active = false; };
  }, [initialHub]);

  function open(next: Location, stack: Location[] = []) {
    start(async () => {
      try {
        const result = await findHubs(next.query);
        start(() => {
          setPage(result); setLocation(next); remember(stack); edit(next.query.term ?? ''); fail(false);
        });
      } catch { fail(true); }
    });
  }

  function search(term: string) {
    open({ query: { shelf: shelf === 'selected' ? 'all' : shelf, term }, selected: 0 });
  }

  return <div className="grid items-start gap-5 lg:grid-cols-[minmax(18rem,4fr)_minmax(0,7fr)]">
    <aside className="min-w-0 space-y-3 rounded-xl border border-slate-200 bg-white p-4 text-sm" aria-busy={busy}>
      <form className="flex gap-2" onSubmit={e => { e.preventDefault(); if (!busy) search(input.trim()); }}>
        <input type="search" aria-label="Search catalog" value={input} placeholder="Title, contributor or ID" maxLength={160}
          className="min-w-0 flex-1 rounded-lg border-slate-300 text-sm" onChange={e => edit(e.target.value)} />
        <button aria-label="Find" className="rounded-lg bg-blue-700 p-2.5 text-white hover:bg-blue-800 disabled:opacity-50" disabled={busy || !page}>
          <MagnifyingGlassIcon className="size-5" /></button>
      </form>
      <div className="flex flex-wrap gap-3 text-xs">
        {['Buddha', 'Hegel', 'Bach', 'Mathematics'].map(t => <button key={t} disabled={busy || !page} className={link}
          onClick={() => open({ query: { term: t, shelf: 'all' }, selected: 0 })}>{t}</button>)}
      </div>
      <select className="w-full rounded-lg border-slate-300 text-sm" aria-label="Catalog collection" disabled={busy || !page} value={shelf}
        onChange={e => open({ query: { shelf: e.target.value as HubQuery['shelf'] }, selected: 0 })}>
        {Object.entries(shelves).map(([k,v]) => <option key={k} value={k}>{v}</option>)}
      </select>
      {shelf === 'selected' && !query.hub && <p className="text-xs leading-5 text-slate-600">Try Dharmasaṅgraha to follow a translation back to its source, or search all Hubs.</p>}
      {shelf === 'english' && <p className="text-xs leading-5 text-slate-600">Only records explicitly tagged English. Many Hubs omit language.</p>}
      {shelf === 'connected' && <p className="text-xs leading-5 text-slate-600">Both ends of these relationships are in the sample.</p>}
      {query.hub && <p className="text-xs text-slate-600">Linked record</p>}
      {via && <p>Contributions by <strong>{via}</strong></p>}
      {page && <div className="flex flex-wrap items-center justify-between gap-2 text-xs text-slate-500" role="status">
        <span>{busy ? 'Searching…' : page.total ? num(page.offset + 1) + '–' + num(end) + ' of ' + num(page.total) : 'No matching records'}</span>
        {(query.term || query.agent || query.hub || shelf !== 'selected') && <button className={link} disabled={busy}
          onClick={() => open({ query: {}, selected: 0 })}>Reset</button>}
      </div>}
      {error && <p role="alert">Could not load the catalog. <button className={link} onClick={() => open(location, history)}>Retry</button></p>}
      <div className="max-h-64 space-y-1 overflow-auto lg:max-h-none" key={JSON.stringify(query)}>
        {page?.records.map((h, i) => <button key={h.id} disabled={busy} aria-pressed={i === selected}
          onClick={() => {
            setLocation({ ...location, selected: i });
            if (window.innerWidth < 1024) record.current?.scrollIntoView({ block: 'start' });
          }}
          className="block w-full rounded-r-lg border-l-[3px] border-transparent p-3 text-left hover:bg-slate-50 aria-pressed:border-blue-600 aria-pressed:bg-blue-50 aria-pressed:text-blue-900">
          <span className="line-clamp-2 font-semibold leading-5">{h.title}</span>
          <span className="mt-1 block truncate text-xs text-slate-600">{h.agents[0]?.name ?? (h.agents.length ? 'Agent ' + key(h.agents[0].uri) : 'No linked contributor')}
            {h.agents.length > 1 && ' · +' + (h.agents.length - 1)}</span>
        </button>)}
      </div>
      {page && (page.offset > 0 || end < page.total) && <div className="flex justify-between">
        <button className={link} disabled={!page.offset || busy} onClick={() => open({ ...location, selected: 0, query: { ...query, offset: Math.max(0, page.offset - 6) } }, history)}>Previous</button>
        <button className={link} disabled={end >= page.total || busy} onClick={() => open({ ...location, selected: 0, query: { ...query, offset: end } }, history)}>Next</button>
      </div>}
    </aside>
    <div ref={record} className="min-w-0 scroll-mt-4 space-y-3">
      {!!history.length && <button disabled={busy} className={link + ' flex items-center gap-2 text-sm'}
        onClick={() => open(history[history.length - 1], history.slice(0, -1))}><ArrowLeftIcon className="size-4" />Back to previous record</button>}
      <fieldset className="min-w-0" disabled={busy}>
        {hub ? <RecordView key={hub.id} mode={mode} change={change} hub={hub} follow={next => open(next, [...history, location])} /> :
          <p className="rounded-xl bg-slate-50 p-6 text-sm">{page ? 'Try a shorter title or change the collection.' : 'Opening the catalog…'}</p>}
      </fieldset>
    </div>
  </div>;
}
