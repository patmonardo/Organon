'use client';

import { useState } from 'react';
import { MagnifyingGlassIcon } from '@heroicons/react/24/outline';
import { cn } from '@sdk/graphics/lib/utils';
import { H1, Small } from '@/runtime/ui';
import type { ShellManual } from '@/model/shell';
import { ShellPipelines } from './pipelines';
import { ManualPage } from './component';

type Entry = ShellManual['components'][number];
const label = 'text-[0.6875rem] font-semibold uppercase leading-4 tracking-[0.13em] text-slate-600';
const groups = ['All', 'Algorithms', 'GML', 'Analytics'] as const;
function group(entry: Entry) {
  return entry.intension === 'analytic' ? 'Analytics' : entry.intension === 'synthetic' ? 'GML' : 'Algorithms';
}

// A link or pipeline selection can point outside the visible part of the index.
// Scroll only the index, leaving the reader's position in the manual alone.
function revealEntry(button: HTMLButtonElement | null) {
  const list = button?.parentElement;
  if (!button || !list) return;
  const bottom = button.offsetTop + button.offsetHeight;
  if (button.offsetTop < list.scrollTop) list.scrollTop = button.offsetTop;
  else if (bottom > list.scrollTop + list.clientHeight) list.scrollTop = bottom - list.clientHeight;
}

export default function Shell({ model }: { model: ShellManual; route: string }) {
  return <ShellManualView key={model.initial} manual={model} />;
}

function ShellManualView({ manual }: { manual: ShellManual }) {
  const { components, guides, initial, source } = manual;
  const requested = initial?.replace(/^(shell\.)?oculus\./, 'analytics.');
  const [name, setName] = useState(components.find(c => c.operator === requested || c.name === requested)?.name
    ?? guides[0]?.calls[0].name ?? components[0]?.name);
  const [query, setQuery] = useState(components.find(c => c.namespace === initial)?.namespace ?? '');
  const [category, setCategory] = useState<typeof groups[number]>('All');
  const worked = guides.flatMap(g => g.calls.map(c => c.name));
  const search = query.trim().toLowerCase();
  const namespace = components.some(c => c.namespace === search);
  const visible = components.filter(c => {
    if (category !== 'All' && category !== group(c)) return false;
    if (namespace) return c.namespace === search;
    const example = guides.find(g => g.calls.some(step => step.name === c.name));
    const titles = c.comparisons.flatMap(pair => pair.choices.filter(item => item.name === c.name).map(item => item.title));
    return [c.name, c.operator, c.purpose, ...c.modes, example?.title, ...titles]
      .some(text => text?.toLowerCase().includes(search));
  }).sort((a, b) => {
    const order = (c: Entry) => worked.includes(c.name) ? worked.indexOf(c.name) : worked.length;
    return order(a) - order(b);
  });
  const entry = visible.find(c => c.name === name) ?? visible[0];
  const guide = guides.find(g => g.calls.some(c => c.name === entry?.name));
  function choose(component: string) {
    setName(component);
    if (!visible.some(c => c.name === component)) { setQuery(''); setCategory('All'); }
    window.history.replaceState(null, '', '?component=' + encodeURIComponent(component));
  }
  return <main className="mx-auto w-full max-w-6xl space-y-5 [overflow-wrap:anywhere]">
    <header className="flex flex-wrap items-baseline justify-between gap-2">
      <H1 className="text-3xl font-semibold md:text-3xl">Shell</H1>
      <Small className="text-slate-600">
        {source === 'live' ? 'Kernel · Application Server' : source === 'cli' ? 'Kernel · tsjson_cli' : 'Kernel unavailable'}
        {(source === 'live' || source === 'cli') && ' · ' + components.length + ' components'}
      </Small>
    </header>
    {source !== 'live' && source !== 'cli' ? <p role="status">Could not read the Kernel catalog. Check the local Kernel CLI or Application Server.</p> : <>
    {guides.length > 0 && <section aria-label="Worked pipelines" className="space-y-2">
      <h2 className={label}>Worked pipelines</h2>
      <ShellPipelines guides={guides} active={guide} choose={choose} />
    </section>}
    <div className="grid items-start gap-5 lg:grid-cols-[16rem_minmax(0,1fr)] xl:grid-cols-[17rem_minmax(0,1fr)]">
      <section aria-label="Component index" className="min-w-0 space-y-3 rounded-xl border border-slate-200 bg-slate-50 p-3">
        <div className="flex items-center justify-between gap-1">
          <h2 className={label}>Components</h2>
          <span className="font-mono text-xs text-slate-600" aria-live="polite">{visible.length} of {components.length}</span>
        </div>
        <label className="relative block">
          <MagnifyingGlassIcon className="absolute left-3 top-3 size-4 text-slate-500" />
          <input type="search" aria-label="Search components" placeholder="Find a task or operator" value={query}
            onChange={e => setQuery(e.target.value)} className="w-full rounded-lg border-slate-300 py-2 pl-9 text-sm" />
        </label>
        <div className="flex flex-wrap gap-1">
          {groups.map(g => <button type="button" key={g} aria-pressed={g === category} onClick={() => setCategory(g)}
            className={cn('rounded-md px-1.5 py-1.5 text-xs font-medium', g === category ? 'bg-slate-800 text-white' : 'hover:bg-white')}>{g}</button>)}
        </div>
        {entry && <select aria-label="Component" className="w-full rounded-lg border-slate-300 text-sm lg:hidden"
          value={entry.name} onChange={e => choose(e.target.value)}>
          {visible.map(c => <option key={c.name}>{c.name}</option>)}
        </select>}
        <div className="relative hidden max-h-72 overflow-y-auto lg:block">
          {visible.map(c => <button type="button" key={c.name} onClick={() => choose(c.name)} aria-pressed={c === entry}
            ref={c === entry ? revealEntry : null}
            className={cn('flex w-full items-center justify-between gap-1 rounded-md px-2 py-1.5 text-left font-mono text-xs leading-5',
              c === entry ? 'bg-blue-100 font-semibold text-blue-900' : 'text-slate-700 hover:bg-white')}>{c.name}
            {worked.includes(c.name) && <span aria-hidden="true" className="size-1.5 shrink-0 rounded-full bg-blue-600" />}
          </button>)}
        </div>
        <p className="hidden items-center gap-2 border-t border-slate-200 px-2 pt-2 text-xs text-slate-600 lg:flex">
          <span className="size-1.5 rounded-full bg-blue-600" />Worked example
        </p>
      </section>
      <div className="min-w-0">
        {entry ? <ManualPage key={entry.name} entry={entry} guide={guide} choose={choose} /> :
          <div className="p-6 text-sm">No matching components.
            <button type="button" className="ml-2 text-blue-700" onClick={() => { setQuery(''); setCategory('All'); }}>Clear filters</button>
          </div>}
      </div>
    </div>
    </>}
  </main>;
}
