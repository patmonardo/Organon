import Link from 'next/link';
import { useState } from 'react';
import type { CatalogModel } from '@/model/catalog';
import { action, eyebrow } from './entries';

export type DatasetModel = Awaited<ReturnType<typeof CatalogModel.dataset>>;
const panel = 'min-w-0 rounded-xl border border-slate-200 bg-white p-4';

export function Dataset({ model }: { model: DatasetModel }) {
  const [filter, setFilter] = useState('');
  const [focus, select] = useState('/studio/baseframe/collect');
  const data = model.dataset;
  if (!data) return <p role="alert" className={panel}>{model.error}</p>;
  const names = new Map(data.names.map(n => [n.id, n]));
  const visible = data.names.filter(n => [n.id, n.key, n.label, n.detail].join(' ').toLowerCase().includes(filter.trim().toLowerCase()));
  const current = visible.find(n => n.id === focus) ?? visible[0];
  const rows = data.rows.filter(r => r.source === current?.id || r.target === current?.id);
  const conflicts = data.rows.filter(r => !r.agrees);
  function open(path: string) {
    select(path);
    setFilter('');
  }
  return <section className="space-y-4 [overflow-wrap:anywhere]">
    <header className="space-y-3 rounded-xl bg-slate-950 p-5 text-white">
      <p className={eyebrow + ' text-teal-300'}>Oculus · Dataset · {data.dataset}</p>
      <h2 className="text-2xl font-semibold">Who owns this name?</h2>
      <div className="grid gap-3 text-sm @3xl/studio:grid-cols-3">
        <section><h3 className="font-semibold text-teal-200">BaseFrame</h3>{data.nodes} names · {data.rows.length} links · Path replayed</section>
        <section><h3 className="font-semibold text-teal-200">MetaFrame</h3>Compare each declaration with its owner or target.</section>
        <section><h3 className="font-semibold text-teal-200">LogicFrame</h3><code>{data.sentence}</code> · {String(data.all)}</section>
      </div>
      <details className="text-sm text-slate-300"><summary className="cursor-pointer">Inspect this run</summary>
        <p className="mt-2">Live artifacts · {data.artifacts.join(' · ')}</p>
        <p className="font-mono text-xs">Stage · {data.stage}</p>
        <p>Each link has a Corpus witness. Agreement concerns the declared names. No Widget action runs during this check.</p>
      </details>
    </header>
    {conflicts.length > 0 && <div className="rounded-xl bg-amber-50 p-3 text-sm">
      {conflicts.map(r => <button key={r.id} className={action} onClick={() => open(r.target)}>Review {r.declared} → {r.resolved}</button>)}
    </div>}
    <div className="grid gap-4 @3xl/studio:grid-cols-[17rem_minmax(0,1fr)]">
      <aside className={panel + ' self-start'}>
        <input type="search" value={filter} onChange={e => setFilter(e.target.value)} aria-label="Search Dataset names"
          placeholder="Name, kind or path" className="w-full rounded-lg border-slate-300 text-sm"/>
        <nav aria-label="Dataset names" className="mt-3 max-h-48 space-y-1 overflow-y-auto @3xl/studio:max-h-[55vh]">
          {visible.map(n => <button key={n.id} onClick={() => select(n.id)} aria-pressed={n.id === current?.id}
            className="block w-full rounded-lg px-2 py-1 text-left text-sm hover:bg-blue-50 aria-pressed:bg-blue-100">
            <span className="block text-xs text-slate-600">{n.label}</span><code>{n.key}</code>
          </button>)}
        </nav>
      </aside>
      {current ? <article className={panel + ' space-y-4'}>
        <div className="space-y-1">
          <p className={eyebrow + ' text-teal-800'}>{current.label}</p>
          <h3 className="font-mono text-xl font-semibold">{current.key}</h3>
          <p className="font-mono text-xs text-slate-500">{current.id}</p>
          <p className="text-sm">{current.detail}</p>
          <Link href={current.href} prefetch={false} className={action}>Open {current.label} →</Link>
        </div>
        {data.names.filter(n => n.key === current.key && n.id !== current.id).map(n =>
          <button key={n.id} className={action} onClick={() => open(n.id)}>Same name · {n.label} → {n.id}</button>)}
        {rows.map(r => {
          const source = names.get(r.source)!, target = names.get(r.target)!;
          return <section key={r.id} className="space-y-2 border-t border-slate-200 pt-3 text-sm">
            <div className="flex flex-wrap items-center gap-2">
              {[source, target].map((n, i) => <span key={i} className="flex flex-wrap items-center gap-2">
                {i === 1 && <span className="text-xs font-semibold text-slate-500">{r.kind} →</span>}
                {n.id === current.id ? <code>{n.key}</code> :
                  <button className={action} onClick={() => open(n.id)}>{n.label} · {n.key}</button>}
              </span>)}
            </div>
            {r.event && <p>{r.event}</p>}
            <details><summary className={r.agrees ? 'cursor-pointer text-teal-800' : 'cursor-pointer text-amber-900'}>
              {r.agrees ? 'Agrees' : 'Disagrees'} · {r.document}</summary>
              <p>Declared {r.declared} · Resolved {r.resolved}</p>
              <p className="font-mono text-xs text-slate-600">{r.source} → {r.target}</p>
              <p className="font-mono text-xs text-slate-600">Source · {r.witness}</p>
            </details>
          </section>;
        })}
      </article> : <p role="status">No matching Studio names.</p>}
    </div>
  </section>;
}
