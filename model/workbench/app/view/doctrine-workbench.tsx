'use client';

import { useEffect, useState, useSyncExternalStore } from 'react';
import Link from 'next/link';
import { ArrowDownTrayIcon, ArrowRightIcon, BookmarkIcon, CodeBracketIcon, CommandLineIcon, MagnifyingGlassIcon } from '@heroicons/react/24/outline';
import clsx from 'clsx';
import { BatchExplorer, DoctrineStudies, ReviewMap } from './doctrine-studies';
import { SentenceResults } from './sentence-study';
import type { DoctrineCollection } from '@model/doctrine-catalog';

type Entry = DoctrineCollection['entries'][number];
type Shelf = 'All' | 'Lessons' | 'Needs a lesson' | 'Reading list';
const storageKey = 'organon.doctrine.baseframe.reading-list';

function subscribe(update: () => void) {
  window.addEventListener('storage', update);
  window.addEventListener(storageKey, update);
  return () => {
    window.removeEventListener('storage', update);
    window.removeEventListener(storageKey, update);
  };
}

function snapshot() {
  try { return localStorage.getItem(storageKey); } catch { return null; }
}

function savedIds(raw: string | null, entries: Entry[]): string[] {
  if (!raw) return [];
  try {
    const saved: unknown = JSON.parse(raw);
    if (!Array.isArray(saved)) return [];
    const known = new Set(entries.map(e => e.example));
    return Array.from(new Set(saved.filter(id => known.has(id))));
  } catch { return []; }
}

function Reading({ entry, saved, toggle, collection, review }: {
  entry: Entry; saved: boolean; toggle: () => void; collection: DoctrineCollection; review: () => void;
}) {
  const { example, lesson, source, question, topic, fixture, evidence } = entry;
  const scope = example === collection.language.example;
  const code = 'mt-3 max-h-96 overflow-auto rounded-lg bg-slate-950 p-4 text-xs leading-5 text-slate-100';
  return <article id="reading" tabIndex={-1} className="min-w-0 scroll-mt-5 rounded-xl border border-slate-200 bg-white p-5 [overflow-wrap:anywhere] sm:p-6">
    <div className="flex flex-wrap items-center justify-between gap-2 text-sm">
      <span className="font-medium text-blue-700">{topic} · Row {entry.sourceIndex + 1}</span>
      <button type="button" aria-pressed={saved} onClick={toggle}
        className="flex items-center gap-1.5 rounded-lg border px-3 py-2 text-blue-700 hover:bg-blue-50">
        <BookmarkIcon className={clsx('size-4', saved && 'fill-current')} />
        {saved ? 'Remove from list' : 'Add to reading list'}
      </button>
    </div>
    <h2 className="mt-4 text-xl font-semibold">{question}</h2>
    {lesson ? <section className="mt-4 rounded-lg bg-blue-50 p-4">
      <h3 className="text-sm font-semibold text-blue-800">{lesson.title.split(' — ')[0]} · Principle</h3>
      <p className="mt-2 text-sm leading-6">{lesson.principle}</p>
      {example === 'dataset_bf_framing_curation' && <div className="mt-3 border-t border-blue-200 pt-3 text-sm">
        <ReviewMap recorded={collection.recorded} />
        <button type="button" className="mt-2 inline-flex items-center gap-2 font-medium text-blue-700" onClick={review}>
          Review unpaired examples <ArrowRightIcon className="size-4" />
        </button>
      </div>}
      {entry.batches && <BatchExplorer series={entry.batches} />}
      {scope && <SentenceResults study={collection.language.study} queries={lesson.queries} />}
      {example === 'dataset_bf_path_gql_surprisal' &&
        <Link href="/analytics#studies" className="mt-3 inline-flex items-center gap-2 text-sm font-medium text-blue-700">
          Explore in Analytics <ArrowRightIcon className="size-4" />
        </Link>}
    </section> : <p className="mt-3 text-sm leading-6 text-slate-600">
      This example is awaiting a lesson. Which observation in the Rust source would you keep as evidence?
    </p>}
    <h3 className="mt-5 text-sm font-semibold">Run from the Organon root</h3>
    <code className="my-3 block rounded-lg bg-slate-100 p-3 text-sm">cargo run --locked -p gds --example {example}</code>
    {lesson && !scope && lesson.queries.length > 0 && <details className="border-t py-3 text-sm">
      <summary className="cursor-pointer font-medium">GQL patterns from the lesson</summary>
      <p className="mt-2 leading-6 text-slate-600">Use these patterns to read the Rust example. The live Analytics editor supports a smaller set of queries.</p>
      {lesson.queries.map(query => <pre key={query} tabIndex={0} className={code}>{query}</pre>)}
    </details>}
    {lesson && <details className="border-t py-3 text-sm">
      <summary className="cursor-pointer font-medium">Doctrine Markdown</summary>
      <p className="mt-2 font-mono text-xs text-slate-500">gds/Doctrine/EXEMPLARS/{lesson.path}</p>
      <pre tabIndex={0} className="mt-3 max-h-96 overflow-auto whitespace-pre-wrap rounded-lg bg-slate-50 p-4 text-xs leading-5">{lesson.text}</pre>
    </details>}
    <details className="border-t py-3 text-sm">
      <summary className="cursor-pointer font-medium">Rust source</summary>
      <p className="mt-2 font-mono text-xs text-slate-500">gds/examples.old/{example}.rs</p>
      <pre tabIndex={0} className={code}>{source}</pre>
    </details>
    {fixture && <details className="border-t py-3 text-sm">
      <summary className="cursor-pointer font-medium">Recorded evidence</summary>
      <p className="mt-2 font-mono text-xs text-slate-500">gds/fixtures.old/{fixture}</p>
      <pre tabIndex={0} className={code}>{evidence}</pre>
    </details>}
  </article>;
}

export function DoctrineWorkbench({ collection, initial }: { collection: DoctrineCollection; initial?: string }) {
  const { entries, current } = collection;
  const [shelf, setShelf] = useState<Shelf>('All');
  const [search, setSearch] = useState('');
  const [topic, setTopic] = useState('');
  const [chosen, setChosen] = useState(initial ?? '');
  const saved = useSyncExternalStore(subscribe, snapshot, () => null);
  const [temporary, setTemporary] = useState<string[] | null>(null);
  const ids = temporary ?? savedIds(saved, entries);

  function toggle(example: string) {
    const next = ids.includes(example) ? ids.filter(id => id !== example) : [...ids, example];
    try {
      localStorage.setItem(storageKey, JSON.stringify(next));
      setTemporary(null);
      window.dispatchEvent(new Event(storageKey));
    } catch { setTemporary(next); }
  }

  function browse(label: Shelf) {
    setShelf(label);
    setSearch('');
    setTopic('');
    setChosen('');
  }

  function openStudy(example: string) {
    browse('Lessons');
    setChosen(example);
    requestAnimationFrame(() => {
      if (window.location.pathname === '/doctrine') {
        const url = new URL(window.location.href);
        url.searchParams.set('example', example);
        url.hash = 'reading';
        window.history.replaceState(null, '', url);
      }
      const article = document.getElementById('reading');
      article?.focus({ preventScroll: true });
      article?.scrollIntoView?.({ block: 'start' });
    });
  }

  const list = ids.map(id => entries.find(e => e.example === id)!);
  const shelves = {
    All: entries,
    Lessons: entries.filter(e => e.lesson),
    'Needs a lesson': entries.filter(e => !e.lesson),
    'Reading list': list,
  };
  const visible = shelves[shelf].filter(e => (!topic || topic === e.topic) &&
    [e.question, e.example, e.topic, e.lesson?.title].some(value => value?.toLowerCase().includes(search.trim().toLowerCase())));
  const selected = visible.find(e => e.example === chosen) ?? visible[0];
  const example = selected?.example;
  useEffect(() => {
    const url = new URL(window.location.href);
    if (url.pathname !== '/doctrine') return;
    if (example) url.searchParams.set('example', example);
    else url.searchParams.delete('example');
    window.history.replaceState(null, '', url);
  }, [example]);
  const download = list.map(({ example, question, topic, exemplar }) => ({ example, question, topic, exemplar }));

  return <main id="studies" className="mx-auto max-w-6xl scroll-mt-6 space-y-5 text-slate-900">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 className="text-3xl font-semibold tracking-tight">Doctrine</h1>
        <p className="mt-1 text-sm text-slate-600">Read the recorded studies and check Feature judgments in the live Kernel.</p>
      </div>
      <div className="flex flex-wrap items-center gap-4 text-sm text-blue-700">
        <Link href="/doctrine?view=model" className="font-medium hover:underline">Open Model builder →</Link>
        <Link href="/doctrine/experiments" className="font-medium hover:underline">Experimental design →</Link>
        <Link href="/doctrine/features" className="font-medium hover:underline">Check Feature judgments →</Link>
        <a href="#collection" className="font-medium hover:underline">Browse collection</a>
        <Link href="/doctrine/shell?component=wcc#referral-plans" className="inline-flex items-center gap-1.5 hover:underline">
          Why does WCC wait? <ArrowRightIcon className="size-4" />
        </Link>
        <Link href="/doctrine/shell" className="flex items-center gap-1.5 rounded-lg bg-blue-50 px-3 py-2 font-medium hover:bg-blue-100">
          <CommandLineIcon className="size-5" />Shell
        </Link>
      </div>
    </header>
    <DoctrineStudies collection={collection} open={openStudy} initial={initial} />
    <div id="collection" className="flex scroll-mt-5 flex-wrap items-center justify-between gap-3 pt-3">
      <h2 className="text-xl font-semibold tracking-tight">BaseFrame collection</h2>
      <div className="flex items-center gap-4 text-sm font-medium text-blue-700">
        <a href="#studies" className="hover:underline">Back to studies</a>
        <a href={example ? '/doctrine/context?example=' + example : '/doctrine/context'} className="flex items-center gap-1.5 hover:underline">
          <CodeBracketIcon className="size-4" />Agent context
        </a>
      </div>
    </div>
    {!current && <p role="alert" className="rounded-lg bg-amber-50 p-4 text-sm text-amber-900">
      The recorded review list differs from the catalog. The filters use the current catalog. Refresh the recording with
      <code className="block break-all">cargo run --locked -p gds --example dataset_bf_framing_curation -- --record</code>
    </p>}
    <div className="flex flex-wrap items-center justify-between gap-3 border-b pb-4 text-sm">
      <div role="group" aria-label="Collection" className="flex flex-wrap gap-2">
        {(Object.keys(shelves) as Shelf[]).map(label =>
          <button type="button" key={label} aria-pressed={shelf === label}
            onClick={() => browse(label)}
            className={clsx('rounded-lg px-3 py-2 font-medium', shelf === label
              ? 'bg-blue-700 text-white' : 'bg-slate-100 hover:bg-blue-50')}>
            {label} · {shelves[label].length}
          </button>)}
      </div>
      {list.length > 0 && <a download="baseframe-reading-list.json" className="flex items-center gap-2 text-blue-700"
        href={'data:application/json;charset=utf-8,' + encodeURIComponent(JSON.stringify(download, null, 2))}>
        <ArrowDownTrayIcon className="size-4" />Export list ({list.length})
      </a>}
    </div>
    {temporary && <p role="status" className="text-sm">Browser storage is unavailable. Export the list to keep a copy.</p>}
    <div className="grid items-start gap-5 lg:grid-cols-[minmax(18rem,2fr)_3fr]">
      <section className="min-w-0 overflow-hidden rounded-xl border border-slate-200" aria-label="BaseFrame questions">
        <div className="space-y-3 border-b p-3">
          <label className="relative block">
            <MagnifyingGlassIcon className="absolute left-3 top-2.5 size-5 text-slate-500" />
            <input aria-label="Search examples" type="search" value={search} placeholder="Search questions or examples"
              onChange={event => setSearch(event.target.value)} className="w-full rounded-lg border-slate-300 pl-10 text-sm" />
          </label>
          <div className="flex items-center justify-between gap-2 text-sm">
            <select aria-label="Topic" value={topic} onChange={event => setTopic(event.target.value)}
              className="rounded-lg border-slate-300 text-sm">
              <option value="">All topics</option>
              {Array.from(new Set(entries.map(e => e.topic))).sort().map(t => <option key={t}>{t}</option>)}
            </select>
            <span aria-live="polite" className="text-slate-500">{visible.length} of {shelves[shelf].length}</span>
          </div>
        </div>
        <div className="max-h-64 divide-y overflow-auto lg:max-h-[54vh]">
          {visible.map(e =>
            <button key={e.example} type="button" aria-pressed={e === selected} onClick={() => setChosen(e.example)}
              className={clsx('block w-full px-4 py-3 text-left text-sm leading-5',
                e === selected ? 'bg-blue-50 shadow-[inset_3px_0_0_#1d4ed8]' : 'hover:bg-slate-50')}>
              <span className="mb-1 flex items-center gap-2 text-xs font-medium text-slate-500">
                {e.topic} · {e.exemplar ? 'Exemplar ' + e.exemplar.slice(0, 3) : 'Needs a lesson'}
                {ids.includes(e.example) && <BookmarkIcon className="ml-auto size-4 fill-blue-600 text-blue-600" />}
              </span>
              {e.question}
            </button>)}
        </div>
      </section>
      {selected ? <Reading key={selected.example} entry={selected} saved={ids.includes(selected.example)}
        toggle={() => toggle(selected.example)} collection={collection} review={() => browse('Needs a lesson')} /> :
        <p className="p-4 text-slate-600">{shelf === 'Reading list' && !list.length
          ? 'Select All and add a question to start your reading list.' : 'No examples match these filters.'}</p>}
    </div>
  </main>;
}
