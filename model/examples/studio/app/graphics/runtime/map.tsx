import Link from 'next/link';
import { runtimeHref } from '../../data/directory/entries';
import { RuntimeNav } from '../runtime-nav';
import type { CodeMapModel } from '../../server/runtime';

const link = 'font-medium text-cyan-800 hover:underline';

export function CodeMap({ data }: { data: CodeMapModel }) {
  const { current, topics, groups, model, related, packages, selected, sections, available, sources } = data;
  return <main className="mx-auto w-full max-w-6xl space-y-5">
    <RuntimeNav active="map" local={data.local} />
    <div className="grid gap-6 @3xl/studio:grid-cols-[11rem_minmax(0,1fr)]">
      <form className="flex items-center gap-2 @3xl/studio:hidden" action="/runtime/map">
        <select key={current.id} name="topic" aria-label="Code map topic" defaultValue={current.id}
          className="min-w-0 grow rounded-lg border-slate-300 text-sm">
          {groups.map(group => <optgroup key={group} label={group}>
            {topics.filter(t => t.group === group).map(t => <option key={t.id} value={t.id}>{t.name}</option>)}
          </optgroup>)}
        </select>
        <button className="rounded-lg bg-cyan-800 px-4 py-2 text-sm font-semibold text-white hover:bg-cyan-900">Open</button>
      </form>
      <nav aria-label="Code map" className="hidden space-y-3 self-start @3xl/studio:block rounded-xl border border-slate-200 p-2 @3xl/studio:sticky @3xl/studio:top-4 @3xl/studio:max-h-[90vh] @3xl/studio:overflow-y-auto">
        {groups.map(group => <div key={group}>
          <h2 className="mb-1 px-2 text-xs font-semibold uppercase tracking-wider text-slate-500">{group}</h2>
          <div className="flex flex-wrap @3xl/studio:flex-col">
            {topics.filter(t => t.group === group).map(t => <Link key={t.id} href={'/runtime/map?topic=' + t.id}
              prefetch={false} aria-current={current === t ? 'page' : undefined}
              className="rounded-md px-2 py-1 text-sm hover:bg-slate-50 aria-[current=page]:bg-cyan-50 aria-[current=page]:font-semibold aria-[current=page]:text-cyan-900">
              {t.name}
            </Link>)}
          </div>
        </div>)}
      </nav>
      <article className="min-w-0 space-y-6">
        <header className="space-y-3 rounded-xl bg-slate-50 p-5">
          <div className="flex flex-wrap items-baseline justify-between gap-2">
            <h2 className="text-2xl font-semibold tracking-tight">{current.name}</h2>
            {data.local && current.id === 'apphost' && <Link href="/runtime/host" prefetch={false} className={link + ' text-sm'}>Open AppHost →</Link>}
            {current.href && <Link href={current.href} prefetch={false} className={link + ' text-sm'}>Open {current.name} →</Link>}
          </div>
          {model && <p className="text-sm text-slate-600">Kernel model · <code className="[overflow-wrap:anywhere]">{model}</code>
          </p>}
          <p className="leading-6 text-slate-600">{current.summary}</p>
          {related && <div className="flex flex-wrap items-center gap-2 text-xs">
            <span className="text-slate-600">{model ? 'Related methods' : 'Plugin methods'}</span>
            {related.map(id => <Link key={id} prefetch={false} href={runtimeHref(id)} className="rounded bg-cyan-50 px-2 py-1 font-mono text-cyan-800 hover:underline [overflow-wrap:anywhere]">{id}</Link>)}
          </div>}
          {!available && <p className="text-sm text-amber-800">Open Studio on localhost in the Organon checkout to read source files.</p>}
        </header>
        {packages.length > 1 && <nav aria-label="Filter by package" className="flex flex-wrap gap-1 text-xs">
          {['All packages', ...packages].map((name, i) => <Link key={name} prefetch={false}
            href={{ pathname: '/runtime/map', query: { topic: current.id, model, ...(i && { scope: name }) } }}
            aria-current={selected === (i ? name : undefined) ? 'true' : undefined}
            className="rounded-md border border-slate-200 px-3 py-1.5 hover:bg-slate-50 aria-current:bg-slate-800 aria-current:text-white">
            {name}
          </Link>)}
        </nav>}
        {sections.map(({ title, steps }) => <section key={title}>
          <h3 className="mb-2 font-semibold">{title}</h3>
          <ol className="divide-y divide-slate-200 rounded-xl border border-slate-200">
            {steps.map(({ file, anchor, note }, i) => {
              const at = sources.get(file + anchor);
              const path = file + (at?.line ? ':' + at.line : '');
              return <li key={file + anchor} className="flex gap-3 p-3 text-sm">
                <span className="grid size-6 shrink-0 place-items-center rounded-full bg-cyan-50 font-mono text-xs text-cyan-900">{i + 1}</span>
                <div className="min-w-0 space-y-1">
                  <p>{note}</p>
                  <div className="flex flex-wrap items-baseline gap-x-2 text-xs [overflow-wrap:anywhere]">
                    {at ? <Link prefetch={false} className={link + ' font-mono'}
                      href={{ pathname: '/runtime/source', query: { file, line: at.line ?? 1 } }}>{path}</Link>
                      : <code>{file}</code>}
                    {at?.generated && <span className="text-teal-800">Generated</span>}
                    {available && !at && <span className="text-amber-800">File unavailable</span>}
                    {at && !at.line && <span className="text-amber-800">Anchor moved</span>}
                  </div>
                </div>
              </li>;
            })}
          </ol>
        </section>)}
      </article>
    </div>
  </main>;
}
