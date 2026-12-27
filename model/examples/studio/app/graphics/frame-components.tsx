'use client';

import { useSearchParams } from 'next/navigation';
import { ChevronDownIcon } from '@heroicons/react/24/outline';
import { useEffect, useState, type ReactNode } from 'react';
import type { FrameComponent } from '@organon/logic/dist/schema/oculus.js';
import { ObjectFrames } from './object-frames';

export function useFrameComponent<T extends string>(components: readonly T[]) {
  const params = useSearchParams();
  return components.find(name => name === params.get('component'));
}

export function FrameComponents<T extends string>({ frame, components, active, title, summary, pending, storage, children }: {
  frame: string; components: readonly T[]; active?: T;
  title: (name: T) => string; summary: (name: T) => string;
  storage?: { load: () => Promise<FrameComponent[]>; description: (name: T) => string };
  pending?: boolean; children: ReactNode;
}) {
  function toggle(name: T) {
    const url = new URL(window.location.href);
    if (active === name) url.searchParams.delete('component');
    else url.searchParams.set('component', name);
    window.history.replaceState(null, '', url);
  }
  return <section aria-label={frame + ' Components'} className="overflow-hidden rounded-xl border border-slate-200 bg-white text-sm">
    <div className="grid grid-cols-3 divide-x divide-slate-200">
      {components.map(name => <button type="button" key={name} aria-expanded={active === name}
        disabled={pending} onClick={() => toggle(name)} aria-label={title(name)}
        className="min-w-0 px-2.5 py-3 text-left hover:bg-slate-50 aria-expanded:bg-blue-50 aria-expanded:text-blue-800 disabled:cursor-default sm:px-4">
        <span className="flex items-center justify-between gap-1 font-semibold">
          {title(name)}
          <ChevronDownIcon className={'size-4 shrink-0 text-slate-500 ' + (active === name ? 'rotate-180' : '')} />
        </span>
        <span className="mt-1 block text-xs text-slate-600">{summary(name)}</span>
      </button>)}
    </div>
    {storage ? <ComponentDetails active={active} load={storage.load} description={active && storage.description(active)}>
      {children}
    </ComponentDetails> : children}
  </section>;
}

function ComponentDetails({ active, load, description, children }: {
  active?: string; load: () => Promise<FrameComponent[]>; description?: string; children: ReactNode;
}) {
  const [entries, setEntries] = useState<FrameComponent[]>();
  const expanded = Boolean(active);

  // Load the three declarations together on first open, independently of Collect.
  useEffect(() => {
    if (!expanded || entries) return;
    let current = true;
    load().then(rows => { if (current) setEntries(rows); }, () => { if (current) setEntries([]); });
    return () => { current = false; };
  }, [expanded, entries, load]);

  if (!active) return null;
  const row = entries?.find(entry => entry.name === active);
  return <div key={active} className="grid gap-5 border-t border-slate-200 p-4 @3xl/studio:grid-cols-2">
    {children}
    <section aria-label="Oculus storage schema" className="min-w-0 space-y-2 text-slate-600">
      <h2 className="font-semibold text-slate-950">Oculus storage schema</h2>
      <p className="leading-6">{description}</p>
      {row ? <div className="max-h-56 overflow-auto pr-2"><ObjectFrames row={row} /></div>
        : entries ? <p role="status">The Kernel catalog didn’t return this schema.{' '}
          <button type="button" className="font-medium text-blue-700 hover:underline" onClick={() => setEntries(undefined)}>Retry</button>
        </p> : <p role="status">Reading the Kernel catalog…</p>}
    </section>
  </div>;
}
