import { actionSourceHref, widgetHref, type WidgetQuery } from '@/data/pinakes/studio-links';
import Link from 'next/link';
import { useEffect, useRef, useState } from 'react';
import { ArrowRightIcon, CodeBracketIcon, MagnifyingGlassIcon } from '@heroicons/react/24/outline';
import { CountBars } from '@sdk/graphics/chart/count-bars';
import type { WidgetCatalogModel } from '@/data/pinakes/widget-catalog';
import { methodHref } from '@/data/pinakes/entries';

const caption = 'text-xs font-semibold uppercase tracking-widest text-slate-500';
const link = 'text-sm font-medium text-blue-700 hover:underline';
const modes = {
  Recording: 'Recorded data', Kernel: 'Kernel operation', Studio: 'Local Studio', Export: 'Export only', Maxima: 'Local Maxima',
};
type Entry = WidgetCatalogModel['widgets'][number];

function Declaration({ item }: { item: Entry }) {
  const { file, line, plugin, family, href, ...design } = item;
  const source = "import type * as Studio from '@/schema/studio'\n\nexport const widget = " +
    JSON.stringify(design, null, 2) + ' satisfies Studio.Widget';
  const [status, report] = useState('Copy TypeScript');
  return <details className="border-t border-slate-200 p-5 text-sm sm:p-6">
    <summary className="cursor-pointer font-semibold text-blue-700">Studio.Widget declaration</summary>
    <div className="my-3 flex flex-wrap items-center justify-between gap-3">
      <Link prefetch={false} className={link} href="/runtime/source?file=model/examples/studio/app/schema/studio.ts">Inspect type →</Link>
      <button className={link} onClick={async () => {
        try { await navigator.clipboard.writeText(source); report('Copied'); }
        catch { report('Select the text to copy'); }
      }}>{status}</button>
    </div>
    <pre tabIndex={0} className="max-h-96 overflow-auto whitespace-pre-wrap rounded-lg bg-slate-950 p-4 text-xs leading-5 text-teal-100">{source}</pre>
  </details>;
}

function Example({ item, design, toggle }: { item: Entry; design: boolean; toggle: () => void }) {
  return <article aria-label="Widget example" className="min-w-0 overflow-hidden rounded-xl border border-slate-200 bg-white">
    <header className="space-y-4 bg-slate-900 p-5 text-white sm:p-6">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <span className="text-xs font-semibold uppercase tracking-widest text-teal-200">{item.family} Widget{item.family !== item.plugin && ' · ' + item.plugin}</span>
        <span className="rounded-full bg-white/10 px-3 py-1 text-xs">{modes[item.model.mode]}</span>
      </div>
      <h2 className="text-2xl font-semibold tracking-tight">{item.name}</h2>
      <p className="text-sm text-slate-200">{item.question}</p>
      <div className="flex flex-wrap gap-3">
      <Link href={item.href} prefetch={false}
        className="inline-flex items-center gap-2 rounded-lg bg-white px-4 py-2 text-sm font-semibold text-blue-800 hover:bg-blue-50">
        Open example <ArrowRightIcon className="size-4" />
      </Link>
      {'monitored' in item && <Link prefetch={false} href={'/monitor?view=studio&watch=' + item.id}
        className="rounded-lg border border-teal-400 px-4 py-2 text-sm font-semibold text-teal-100 hover:bg-teal-900">
        Watch in Monitor
      </Link>}
      <button aria-pressed={design} onClick={toggle} className="rounded-lg border border-slate-500 px-4 py-2 text-sm font-semibold hover:border-white aria-pressed:bg-teal-100 aria-pressed:text-teal-950">
        Widget design
      </button>
      </div>
    </header>
    <dl className="space-y-4 p-5 text-sm leading-6 text-slate-700 sm:p-6">
      {design ? <>
        <div><dt className={caption}>Model · {modes[item.model.mode]}</dt><dd>{item.model.input}</dd></div>
        <div><dt className={caption}>View · TSX</dt><dd><code>{item.view.component}</code> · {item.evidence}</dd></div>
        <div>
          <dt className={caption}>Controller · Event → Handler</dt>
          <dd className="mt-2 divide-y divide-slate-200 rounded-lg bg-slate-50 px-3">
            {item.controller.map(({ event, target }) => <div key={event} className="flex flex-wrap items-center justify-between gap-2 py-2">
              <span>{event}</span>
              {target === 'local' ? <strong className="text-xs text-teal-800">Local · TSX</strong>
                : <Link prefetch={false} className="font-mono text-xs text-blue-700 hover:underline"
                  href={actionSourceHref(target)}>
                  RPC · {target} ↗</Link>}
            </div>)}
          </dd>
          <dd className="mt-2 text-xs text-slate-600">These are declared interactions. Monitor shows recorded calls.</dd>
        </div>
      </> : ([['Input', item.model.input], ['Try it', item.try], ['What to check', item.evidence]] as const).map(([title, text]) =>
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
            <CodeBracketIcon className="size-4" />{item.view.component} · line {item.line}
          </Link> : <span>{item.view.component}</span>}
          <p className="font-mono text-xs leading-5 text-slate-500">{item.file}</p>
        </dd>
      </div>
    </dl>
    {design && <Declaration key={item.id} item={item} />}
  </article>;
}

export function WidgetCatalog({ widgets, query }: WidgetCatalogModel & { query: WidgetQuery }) {
  const { frame: filter, design, widget: requested } = query;
  const sheets = widgetHref({ ...query, sheets: true });
  // Typing must be synchronous even when Next defers a URL update.
  const [search, setSearch] = useState(query.q);
  useEffect(() => {
    const current = new URLSearchParams(window.location.search);
    if ((current.get('q') ?? '') === query.q) setSearch(query.q);
  }, [query.q]);
  const words = search.trim().toLowerCase().split(/\s+/);
  const matches = widgets.filter(w => {
    const text = [w.name, w.question, w.family + ' Widget', w.plugin, w.view.component, modes[w.model.mode], w.model.input, w.try, w.evidence,
      ...w.controller.flatMap(c => [c.event, c.target]), ...w.related].join(' ').toLowerCase();
    return words.every(word => text.includes(word));
  });
  const counts = [...new Set(widgets.map(w => w.owner))].map(id => ({
    id, label: widgets.find(w => w.owner === id)!.plugin, count: matches.filter(w => w.owner === id).length,
  }));
  const results = matches.filter(w => !filter || w.owner === filter);
  const selected = requested ? results.find(w => w.id === requested) : results[0];
  const list = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const box = list.current;
    const row = box?.querySelector<HTMLButtonElement>('[aria-pressed="true"]');
    if (!box || !row) return;
    const y = row.getBoundingClientRect().top - box.getBoundingClientRect().top;
    if (y < 0 || y + row.offsetHeight > box.clientHeight) box.scrollTop += y - box.clientHeight / 2;
  }, [selected?.id, search, filter]);
  function update(q: string, owner: string, widget?: string, showDesign = design) {
    setSearch(q);
    window.history.replaceState(null, '', widgetHref({ q, frame: owner, widget, design: showDesign }));
  }
  return <section aria-label="Widget catalog" className="min-w-0 space-y-4 [overflow-wrap:anywhere]">
    <div className="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h3 className="text-lg font-semibold">Widget Browser</h3>
        <p className="mt-1 text-sm text-slate-600">Browse by Plugin or open the <Link href={sheets} prefetch={false} className={link}>Widget cheat sheets →</Link></p>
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
            <h3 className={caption}>Filter by Plugin</h3>
            <button className={link} onClick={() => update('', '')}>Reset</button>
          </div>
          <CountBars label="Widgets by Plugin" items={counts} selected={filter}
            onSelect={owner => update(search, filter === owner ? '' : owner)} />
        </div>
        <div className="overflow-hidden rounded-xl border border-slate-200 bg-white">
          <p role="status" className="bg-slate-50 px-4 py-2 text-sm font-medium">{results.length} of {widgets.length} widgets</p>
          <div ref={list} className="max-h-52 overflow-y-auto p-2 lg:max-h-80" role="group" aria-label="Choose a widget">
            {results.map(w => <button key={w.id} aria-pressed={selected === w}
              className="flex w-full items-center justify-between gap-2 rounded-lg px-3 py-2.5 text-left text-sm hover:bg-slate-100 aria-pressed:bg-blue-50 aria-pressed:text-blue-900"
              onClick={() => update(search, filter, w.id)}>
              <span className="font-medium">{w.name}</span><span className="shrink-0 text-xs text-slate-500">{w.family}</span>
            </button>)}
          </div>
        </div>
      </div>
      {selected ? <Example item={selected} design={design} toggle={() => update(search, filter, selected.id, !design)} /> :
        <div className="rounded-xl bg-slate-50 p-6 text-sm">No matching widget. <button className={link} onClick={() => update('', '')}>Show all widgets</button></div>}
    </div>
  </section>;
}
