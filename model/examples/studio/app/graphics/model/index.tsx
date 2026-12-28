import { RectangleStackIcon } from '@heroicons/react/24/outline';
import { KantReader } from './reader';
import Link from 'next/link';
import type { ModelData } from '@/model/model';
import { methodHref } from '../../data/directory/entries';

const link = 'text-sm font-medium text-blue-700 hover:underline';
const caption = 'text-xs font-semibold uppercase tracking-wider';

export default function Model({ model, route }: { model: ModelData; route: string }) {
  if (model.plugins) return <ModelInspector model={model} route={route}/>;
  return <main className="mx-auto w-full max-w-6xl space-y-5">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <div className="flex items-center gap-3">
        <span className="rounded-xl bg-violet-700 p-2.5 text-white"><RectangleStackIcon className="size-7"/></span>
        <div>
          <p className={caption + ' text-violet-700'}>Immanuel Kant · Workbooks</p>
          <h1 className="text-3xl font-semibold tracking-tight">Model</h1>
        </div>
      </div>
      <Link href={route + '?plugin=model'} prefetch={false}
        className="rounded-lg border border-slate-200 px-3 py-2 text-sm font-medium hover:bg-slate-50">Plugin inspector →</Link>
    </header>
    {model.study ? <KantReader study={model.study} route={route}/> :
      <p role="alert">{model.error} <Link className={link} href={route}>Return to Model</Link></p>}
  </main>;
}

function ModelInspector({ model, route }: { model: Extract<ModelData, { plugins: string[] }>; route: string }) {
  const { plugins, selected } = model;
  return <main className="mx-auto w-full max-w-6xl space-y-5">
    <header>
      <Link prefetch={false} className={link + ' mb-4 inline-block'} href={route}>← Kant Workbooks</Link>
      <p className={caption + ' text-blue-700'}>Studio · {plugins.length} installed Plugins</p>
      <h1 className="mt-1 text-3xl font-semibold tracking-tight">Model</h1>
      <p className="mt-1 text-slate-600">Select a Plugin to inspect its MVC classes and public names.</p>
    </header>
    <div className="grid gap-5 @3xl/studio:grid-cols-[11rem_minmax(0,1fr)]">
      <nav aria-label="Installed Plugins" className="flex flex-wrap gap-1 self-start @3xl/studio:flex-col">
        {plugins.map(id => <Link key={id} href={route + '?plugin=' + id} prefetch={false}
          aria-current={id === selected?.id ? 'page' : undefined}
          className="rounded-md px-3 py-1.5 font-mono text-sm hover:bg-slate-100 aria-[current=page]:bg-blue-700 aria-[current=page]:text-white">{id}</Link>)}
      </nav>
      {!selected ? <p role="alert">Unknown Plugin. Choose an installed name.</p> :
        <article className="min-w-0 space-y-5 [overflow-wrap:anywhere]">
          <header className="space-y-2 rounded-xl bg-slate-950 p-5 text-white">
            <p className={caption + ' text-teal-300'}>{selected.kind} Plugin · {selected.href}</p>
            <h2 className="text-2xl font-semibold">{selected.name}</h2>
            <p className="leading-6 text-slate-200">{selected.summary}</p>
            <div className="flex flex-wrap gap-4 pt-1 text-sm font-medium text-blue-200">
              {selected.href !== route && <Link href={selected.href} className="hover:underline">Open {selected.name} →</Link>}
              <Link href={'/runtime/map?topic=' + selected.id} className="hover:underline">Trace the request →</Link>
              <Link href={'/catalog/grammar?name=' + selected.id} className="hover:underline">Parse name →</Link>
            </div>
          </header>
          <section aria-label="MVC classes" className="grid gap-3 @4xl/studio:grid-cols-3">
            {selected.mvc.map(({ role, symbol, file, line, generated }) => <div key={role} className="space-y-2 rounded-xl border border-slate-200 bg-white p-4">
              <h3 className={caption + ' text-slate-500'}>{role}</h3>
              {symbol ? <Link prefetch={false} className={link + ' block font-mono'}
                href={{ pathname: '/runtime/source', query: { file, line } }}>{symbol} ↗</Link> :
                <p className="text-sm">{generated === null ? 'Source unavailable' : 'Class not found'}</p>}
              <p className="font-mono text-xs text-slate-500">{file.split('/app/')[1]}</p>
              {generated !== null && <p className="text-sm text-teal-800">{generated ? 'Generated' : 'Application source'}</p>}
            </div>)}
          </section>
          {selected.components.length > 0 && <section>
            <h3 className="mb-2 font-semibold">Local Components</h3>
            {selected.components.map(c => <Link key={c.id} className={link + ' mr-4 font-mono'} href={c.href}>{c.id} →</Link>)}
          </section>}
          <section>
            <h3 className="mb-2 font-semibold">Methods</h3>
            <ul className="divide-y divide-slate-200 rounded-xl border border-slate-200 bg-white">
              {selected.methods.map(m => <li key={m.id} className="p-4">
                <Link className={link + ' font-mono'} href={methodHref(m.id)}>{m.id} →</Link>
                <p className="mt-1 text-sm leading-6 text-slate-600">{m.description}</p>
              </li>)}
            </ul>
          </section>
        </article>}
    </div>
  </main>;
}
