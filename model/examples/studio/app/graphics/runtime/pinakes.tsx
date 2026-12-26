'use client';

import Link from 'next/link';
import { useState } from 'react';
import type { Method } from '../../data/pinakes/methods';
import { entryHref, methodHref } from '../../data/pinakes/entries';

const link = 'font-semibold text-blue-700 hover:underline';
const label = 'text-xs font-semibold uppercase tracking-wider text-slate-500';

export function DirectoryMap({ methods }: { methods: Method[] }) {
  const [selected, select] = useState('baseframe.collect');
  const current = methods.find(m => m.id === selected) ?? methods[0];
  const plugins = [...new Set(methods.map(m => m.plugin))];
  const related = methods.filter(m => m.plugin === current.plugin);
  return <section aria-label="Pinakes" className="space-y-4 rounded-xl border border-slate-200 p-5 text-sm">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <div>
        <p className={label}>Pinakes · Execution</p>
        <h2 className="mt-1 text-xl font-semibold">Trace a Plugin method</h2>
      </div>
      <select aria-label="Runtime Plugin" className="rounded-lg border-slate-300 text-sm" value={current.plugin}
        onChange={event => {
          const items = methods.filter(m => m.plugin === event.target.value);
          select((items.find(m => m.frameCollector) ?? items[0]).id);
        }}>
        {plugins.map(id => <option key={id} value={id}>{methods.find(m => m.plugin === id)!.title}</option>)}
      </select>
    </header>
    <div className="flex flex-wrap gap-2" role="group" aria-label="Plugin methods">
      {related.map(m => <button key={m.id} aria-pressed={m === current} onClick={() => select(m.id)}
        className="rounded-md border border-slate-200 px-3 py-1.5 font-mono text-xs hover:bg-slate-50 aria-pressed:border-blue-700 aria-pressed:bg-blue-700 aria-pressed:text-white">{m.name}</button>)}
    </div>
    <ol className="grid gap-2 @3xl/studio:grid-cols-3">
      <li className="min-w-0 rounded-lg bg-slate-50 p-4">
        <p className={label}>01 · Directory</p>
        <Link href={entryHref(current.path)} className={link + ' mt-2 block break-all font-mono text-xs'}>{current.path}</Link>
      </li>
      <li className="min-w-0 rounded-lg bg-blue-50 p-4">
        <p className={label}>02 · Plugin API</p>
        <Link href={methodHref(current.id)} className={link + ' mt-2 block break-all font-mono text-xs'}>{current.id}</Link>
      </li>
      <li className="min-w-0 rounded-lg bg-teal-50 p-4">
        <p className={label}>03 · {current.contracts.length ? [...new Set(current.contracts.map(c => c.api))].join(' · ') : 'Source'}</p>
        {current.contracts.length ? current.contracts.map(({ model }) => <Link key={model} href={'/runtime/map?model=' + model}
          className="mt-2 block break-all font-mono text-xs font-semibold text-teal-900 hover:underline">{model}</Link>)
          : <p className="mt-2 font-semibold text-teal-900">{current.source}</p>}
      </li>
    </ol>
    <p className="leading-6 text-slate-700">{current.description} {current.frameCollector
      ? 'Collect sends the program to Collections. Monitor can pause it before dispatch.'
      : current.source === 'Studio' && current.name === 'compile' ? 'Compilation runs in TypeScript. Choose collect to follow the Kernel call.' : ''}</p>
    <div className="flex flex-wrap gap-x-5 gap-y-2">
      <Link className={link} href={current.href}>Open {current.title} →</Link>
      <Link className={link} href={'/runtime/map?topic=' + current.plugin}>Trace source →</Link>
      <Link className={link} href={methodHref(current.id)}>Catalog entry →</Link>
      {current.frameCollector && <Link className={link} href={'/monitor?method=' + current.id}>Try in Monitor →</Link>}
    </div>
  </section>;
}
