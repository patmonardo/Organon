import Link from 'next/link';
import { useSearchParams } from 'next/navigation';
import { useEffect, useRef, useState } from 'react';
import { ArrowRightIcon, CodeBracketIcon, MagnifyingGlassIcon } from '@heroicons/react/24/outline';
import { CountBars } from '@sdk/graphics/chart/count-bars';
import type { WidgetCatalogModel } from '@/model/widgets';
import { methodHref } from '@/data/pinakes/entries';

const caption = 'text-xs font-semibold uppercase tracking-widest text-slate-500';
const link = 'text-sm font-medium text-blue-700 hover:underline';
const modes = {
  Recording: 'Recorded data', Kernel: 'Kernel operation', Studio: 'Local Studio', Export: 'Export only', Maxima: 'Local Maxima',
};
type Entry = WidgetCatalogModel['widgets'][number];

function Example({ item }: { item: Entry }) {
  return <article aria-label="Widget example" className="min-w-0 overflow-hidden rounded-xl border border-slate-200 bg-white">
    <header className="space-y-4 bg-slate-900 p-5 text-white sm:p-6">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <span className="text-xs font-semibold uppercase tracking-widest text-teal-200">{item.plugin}</span>
        <span className="rounded-full bg-white/10 px-3 py-1 text-xs">{modes[item.mode]}</span>
      </div>
      <h2 className="text-2xl font-semibold tracking-tight">{item.name}</h2>
      <Link href={item.href} prefetch={false}
        className="inline-flex items-center gap-2 rounded-lg bg-white px-4 py-2 text-sm font-semibold text-blue-800 hover:bg-blue-50">
        Open example <ArrowRightIcon className="size-4" />
      </Link>
    </header>
    <dl className="space-y-4 p-5 text-sm leading-6 text-slate-700 sm:p-6">
      {([['Input', item.input], ['Try it', item.try], ['What to check', item.evidence]] as const).map(([title, text]) =>
        <div key={title}><dt className={caption}>{title}</dt><dd className="mt-1">{text}</dd></div>)}
      {item.related.length > 0 && <div>
        <dt className={caption}>Related API methods</dt>
        <dd className="mt-2 flex flex-wrap gap-2">{item.related.map(id =>
          <Link key={id} prefetch={false} className="rounded-md bg-blue-50 px-2 py-1 font-mono text-xs text-blue-800 hover:underline"
            href={methodHref(id)}>{id}</Link>)}</dd>
      </div>}
      <div className="border-t border-slate-200 pt-4">
        <dt className={caption}>Implementation</dt>
        <dd className="mt-1">
          {item.line ? <Link prefetch={false} className={link + ' inline-flex items-center gap-2'}
            href={{ pathname: '/runtime/source', query: { file: item.file, line: item.line } }}>
            <CodeBracketIcon className="size-4" />{item.component} · line {item.line}
          </Link> : <span>{item.component}</span>}
          <p className="font-mono text-xs leading-5 text-slate-500">{item.file}</p>
        </dd>
      </div>
    </dl>
  </article>;
}

export function WidgetCatalog({ widgets }: WidgetCatalogModel) {
  const params = useSearchParams();
  const filter = params.get('frame') ?? '';
  // Typing must be synchronous even when Next defers a URL update.
  const [search, setSearch] = useState(params.get('q') ?? '');
  useEffect(() => {
    const current = new URLSearchParams(window.location.search);
    if (current.get('q') === params.get('q')) setSearch(current.get('q') ?? '');
  }, [params]);
  const words = search.trim().toLowerCase().split(/\s+/);
  const matches = widgets.filter(w => {
    const text = [w.name, w.plugin, w.component, modes[w.mode], w.input, w.try, w.evidence, ...w.related].join(' ').toLowerCase();
    return words.every(word => text.includes(word));
  });
  const counts = [...new Set(widgets.map(w => w.owner))].map(id => ({
    id, label: widgets.find(w => w.owner === id)!.plugin, count: matches.filter(w => w.owner === id).length,
  }));
  const results = matches.filter(w => !filter || w.owner === filter);
  const requested = params.get('widget');
  const selected = requested ? results.find(w => w.id === requested) : results[0];
  const list = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const box = list.current;
    const row = box?.querySelector<HTMLButtonElement>('[aria-pressed="true"]');
    if (!box || !row) return;
    const y = row.getBoundingClientRect().top - box.getBoundingClientRect().top;
    if (y < 0 || y + row.offsetHeight > box.clientHeight) box.scrollTop += y - box.clientHeight / 2;
  }, [selected?.id, search, filter]);
  function update(q: string, owner: string, widget?: string) {
    setSearch(q);
    const next = new URLSearchParams({ view: 'widgets' });
    if (q) next.set('q', q);
    if (owner) next.set('frame', owner);
    if (widget) next.set('widget', widget);
    window.history.replaceState(null, '', '?' + next);
  }
  return <section aria-label="Studio widgets" className="min-w-0 space-y-4 [overflow-wrap:anywhere]">
    <div className="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h2 className="text-xl font-semibold">Studio widgets</h2>
        <p className="mt-1 text-sm text-slate-600">Find a working example, trace its input and inspect its source.</p>
      </div>
      <label className="relative w-full sm:w-80">
        <MagnifyingGlassIcon className="absolute top-3 left-3 size-4 text-slate-500" />
        <input type="search" aria-label="Search widgets" placeholder="Try Corpus, SML or a method…"
          className="w-full rounded-lg border-slate-300 pl-9 text-sm" maxLength={100}
          value={search} onChange={e => update(e.target.value, filter)} />
      </label>
    </div>
    <div className="grid items-start gap-4 lg:grid-cols-[minmax(0,4fr)_minmax(0,5fr)]">
      <div className="min-w-0 space-y-4">
        <div className="space-y-3 rounded-xl border border-slate-200 bg-white p-4">
          <div className="flex items-center justify-between">
            <h3 className={caption}>Filter by Frame</h3>
            <button className={link} onClick={() => update('', '')}>Reset</button>
          </div>
          <CountBars label="Widgets by Frame" items={counts} selected={filter}
            onSelect={owner => update(search, filter === owner ? '' : owner)} />
        </div>
        <div className="overflow-hidden rounded-xl border border-slate-200 bg-white">
          <p role="status" className="bg-slate-50 px-4 py-2 text-sm font-medium">{results.length} of {widgets.length} widgets</p>
          <div ref={list} className="max-h-52 overflow-y-auto p-2 lg:max-h-80" role="group" aria-label="Choose a widget">
            {results.map(w => <button key={w.id} aria-pressed={selected === w}
              className="flex w-full items-center justify-between gap-2 rounded-lg px-3 py-2.5 text-left text-sm hover:bg-slate-100 aria-pressed:bg-blue-50 aria-pressed:text-blue-900"
              onClick={() => update(search, filter, w.id)}>
              <span className="font-medium">{w.name}</span><span className="shrink-0 text-xs text-slate-500">{w.plugin}</span>
            </button>)}
          </div>
        </div>
      </div>
      {selected ? <Example item={selected} /> :
        <div className="rounded-xl bg-slate-50 p-6 text-sm">No matching widget. <button className={link} onClick={() => update('', '')}>Show all widgets</button></div>}
    </div>
  </section>;
}
