'use client';

import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useEffect, useRef, useState } from 'react';
import { ArrowUpRightIcon, MagnifyingGlassIcon } from '@heroicons/react/24/outline';
import type { Method } from '../../data/directory/methods';
import type { RuntimeOverview } from '../../server/runtime';
import { appHostHref, entryHref, methodHref, runtimeHref } from '../../data/directory/entries';

const link = 'font-medium text-cyan-800 hover:underline';
const label = 'text-[.68rem] font-semibold uppercase tracking-[.12em] text-slate-500';

function MethodList({ methods, current }: { methods: Method[]; current?: string }) {
  const router = useRouter();
  const [query, search] = useState('');
  const [owner, filter] = useState('');
  const plugin = current?.startsWith(owner + '.') ? owner : '';
  const list = useRef<HTMLElement>(null);
  const owners = new Map(methods.map(m => [m.plugin, m.title]));
  const term = query.trim().toLowerCase();
  const visible = methods.filter(m => (!plugin || m.plugin === plugin) &&
    [m.id, m.path, m.source, ...m.contracts.flatMap(c => [c.api, c.model])].some(s => s.toLowerCase().includes(term)));
  useEffect(() => {
    const nav = list.current;
    const row = nav?.querySelector<HTMLElement>('[aria-current]');
    if (nav) nav.scrollTop = row ? row.offsetTop - nav.clientHeight / 3 : 0;
  }, [current, plugin, term]);
  return <div className="min-w-0 space-y-2 bg-slate-50 p-4">
    <label className="relative block">
      <MagnifyingGlassIcon className="absolute top-2.5 left-3 size-4 text-slate-500"/>
      <input type="search" aria-label="Find a Runtime method" placeholder="Method or Kernel model"
        value={query} onChange={e => search(e.target.value)} className="w-full rounded-lg border-slate-300 pl-9 text-sm"/>
    </label>
    <select aria-label="Runtime Plugin" value={plugin} onChange={e => {
      const id = e.target.value;
      filter(id);
      search('');
      const options = methods.filter(m => m.plugin === id);
      const first = options.find(m => m.frameCollector) ?? options[0];
      if (first && !current?.startsWith(id + '.')) router.push(runtimeHref(first.id), { scroll: false });
    }}
      className="w-full rounded-lg border-slate-300 text-sm">
      <option value="">All Plugins</option>
      {[...owners].map(([id, name]) => <option key={id} value={id}>{name}</option>)}
    </select>
    <nav ref={list} aria-label="Plugin methods" className="relative max-h-32 space-y-0.5 overflow-auto @2xl/studio:max-h-48">
      {visible.map(m => <Link key={m.id} href={runtimeHref(m.id)} prefetch={false} scroll={false}
        aria-current={current === m.id ? 'page' : undefined}
        className="block rounded-md px-2.5 py-1.5 font-mono text-xs leading-5 text-slate-700 hover:bg-slate-200 aria-[current]:bg-cyan-800 aria-[current]:text-white [overflow-wrap:anywhere]">
        {m.id}
      </Link>)}
      {!visible.length && <p className="p-2 text-slate-600" role="status">No matching methods. <button className={link}
        onClick={() => { search(''); filter(''); }}>Clear filters</button></p>}
    </nav>
  </div>;
}

export function DirectoryMap({ methods, selected, binding, local }: { methods: Method[]; local: boolean } & Pick<RuntimeOverview, 'selected' | 'binding'>) {
  return <section aria-label="Plugin API" className="grid overflow-hidden rounded-2xl border border-slate-200 text-sm @2xl/studio:grid-cols-[15rem_minmax(0,1fr)] @4xl/studio:grid-cols-[17rem_minmax(0,1fr)]">
    <MethodList methods={methods} current={selected?.id}/>
    {!selected ? <p role="alert" className="p-5">Unknown Plugin method. Select an installed method to inspect its binding.</p> :
      <article className="min-w-0 space-y-4 p-5 @3xl/studio:p-6 [overflow-wrap:anywhere]">
        <header className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <p className={label}>Plugin API · {selected.source}</p>
            <h2 className="mt-1 font-mono text-xl font-semibold tracking-tight">{selected.id}</h2>
          </div>
          <Link className="flex items-center gap-1.5 rounded-lg border border-slate-200 px-3 py-2 font-medium hover:bg-slate-50"
            prefetch={false} href={selected.href}>Open {selected.title} <ArrowUpRightIcon className="size-4"/></Link>
        </header>
        <p className="leading-6 text-slate-600">{selected.description}</p>
        <dl className="divide-y divide-slate-100 border-y border-slate-200">
          <div className="flex flex-wrap items-baseline justify-between gap-2 py-2.5">
            <dt className={label}>Directory</dt>
            <dd><Link href={entryHref(selected.path)} prefetch={false} className={link + ' font-mono text-xs'}>{selected.path}</Link></dd>
          </div>
          <div className="flex flex-wrap items-baseline justify-between gap-2 py-2.5">
            <dt className={label}>API binding</dt>
            <dd>{binding ? <Link href={{ pathname: '/runtime/source', query: binding }} prefetch={false}
              className={link + ' font-mono text-xs'}>api.generated.ts:{binding.line} ↗</Link>
              : <span className="text-xs text-slate-600">Source location unavailable</span>}</dd>
          </div>
          {selected.contracts.map(({ api, model }) => <div key={model} className="flex flex-wrap items-baseline justify-between gap-2 py-2.5">
            <dt className={label}>{api}</dt>
            <dd><Link href={'/runtime/map?model=' + model} prefetch={false} className={link + ' font-mono text-xs'}>{model}</Link></dd>
          </div>)}
        </dl>
        <nav aria-label="Method links" className="flex flex-wrap gap-x-5 gap-y-2">
          {local && <Link className={link} prefetch={false}
            href={appHostHref(selected.id)}>Resolve in AppHost →</Link>}
          <Link className={link} prefetch={false} href={methodHref(selected.id)}>Catalog entry →</Link>
          <Link className={link} prefetch={false} href={'/model?plugin=' + selected.plugin}>Inspect MVC →</Link>
          <Link className={link} prefetch={false} href={'/runtime/map?topic=' + selected.plugin}>Trace source →</Link>
          {!!selected.contracts.length && <Link className={link} prefetch={false} href={'/monitor?watch=' + selected.id}>Watch Kernel calls →</Link>}
          {selected.frameCollector && <Link className={link} prefetch={false} href={'/monitor?method=' + selected.id}>Try in Monitor →</Link>}
        </nav>
      </article>}
  </section>;
}
