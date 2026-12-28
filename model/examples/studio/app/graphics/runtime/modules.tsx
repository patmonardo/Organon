import Link from 'next/link';
import {
  ArrowRightIcon, ArrowUpRightIcon, CodeBracketIcon, CommandLineIcon, CubeTransparentIcon, RectangleGroupIcon, ServerStackIcon,
} from '@heroicons/react/24/outline';
import { application } from '../../components';
import { appHostHref } from '../../data/directory/entries';
import { methods } from '../../data/directory/methods';
import { runtimeModules } from '../../runtime';
import type { RuntimeOverview } from '../../server/runtime';
import { RuntimeNav } from '../runtime-nav';
import { KernelMonitorButton } from '../monitor/console';
import { DirectoryMap } from './directory-map';

const icons = [CubeTransparentIcon, CommandLineIcon, RectangleGroupIcon, CodeBracketIcon];

export function Modules({ data }: { data: RuntimeOverview }) {
  return <main className="mx-auto w-full max-w-6xl space-y-6 pb-10">
    <RuntimeNav active="workspace" method={data.selected?.id} local={!!data.host}/>
    {data.host && <section aria-label="Runtime services" className="grid gap-5 rounded-2xl bg-linear-to-br from-[#10203e] via-[#133350] to-[#115368] p-5 text-sm text-white @2xl/studio:grid-cols-2 @3xl/studio:p-6">
      <div className="flex flex-col items-start gap-3">
        <h2 className="flex items-center gap-2 text-xl font-semibold tracking-tight">
          <ServerStackIcon className="size-6 text-cyan-200"/>AppHost
        </h2>
        <ul className="grow space-y-2 text-cyan-50">
          {data.host.residents.map(app => <li key={app.id} className="flex flex-wrap items-center gap-2">
            <strong>{app.name}</strong>
            <span className="rounded-full bg-white/10 px-2 py-0.5 text-xs capitalize">{app.state}</span>
            <span>{app.running} {app.running === 1 ? 'request' : 'requests'} in progress</span>
          </li>)}
        </ul>
        <p className="text-xs text-cyan-200">Studio process · status at page load</p>
        <Link href={appHostHref(data.selected?.id)} prefetch={false}
          className="flex items-center gap-2 rounded-lg bg-white px-3 py-2 font-semibold text-ink hover:bg-cyan-50">
          Open AppHost <ArrowRightIcon className="size-4"/>
        </Link>
      </div>
      <div className="flex flex-col items-start gap-3 border-t border-white/20 pt-5 @2xl/studio:border-t-0 @2xl/studio:border-l @2xl/studio:pt-0 @2xl/studio:pl-6">
        <h2 className="text-xl font-semibold tracking-tight">Collections</h2>
        <p className="grow text-cyan-50">Inspect the BaseFrame and MetaFrame calls behind a Directory lookup.</p>
        <p className="text-xs text-cyan-200">This tab · configured transport <code>{data.host.transport}</code></p>
        <KernelMonitorButton/>
      </div>
    </section>}
    <DirectoryMap local={!!data.host} methods={methods} selected={data.selected} binding={data.binding}/>
    <section className="rounded-2xl border border-slate-200 bg-slate-50 p-5 @3xl/studio:p-6">
      <header className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-xl font-semibold tracking-tight">Studio bootstrap</h2>
          <p className="mt-1 text-sm text-slate-600">{application.components.length} Plugins · {methods.length} methods · {runtimeModules.length} modules installed</p>
        </div>
        <Link href="/runtime/map?topic=generation" prefetch={false}
          className="flex items-center gap-2 rounded-lg bg-white px-3 py-2 text-sm font-semibold text-ink hover:bg-cyan-50">
          Trace installation <ArrowRightIcon className="size-4"/>
        </Link>
      </header>
      <ol className="mt-5 grid gap-2 @xs/studio:grid-cols-2 @3xl/studio:grid-cols-4">
        {data.steps.map(({ name, file, line }, i) => {
          const Icon = icons[i];
          return <li key={file} className="min-w-0">
            <Link href={{ pathname: '/runtime/source', query: { file, line } }} prefetch={false}
              className="group flex h-full flex-col gap-1 rounded-xl border border-slate-200 bg-white px-2.5 py-3 @md/studio:px-4 hover:border-cyan-300">
              <span className="flex items-center gap-1.5 text-sm font-semibold">
                <Icon className="size-5 shrink-0 text-cyan-800"/>{name}
                <ArrowUpRightIcon className="ml-auto hidden size-4 shrink-0 text-slate-400 @md/studio:block group-hover:text-cyan-800"/>
              </span>
              <code className="text-xs text-slate-600 [overflow-wrap:anywhere]">{file.split('/').pop()}{line && <span className="hidden @md/studio:inline">:{line}</span>}</code>
            </Link>
          </li>;
        })}
      </ol>
      {!data.available && <p className="mt-3 text-sm text-slate-600">Open Studio on localhost in the Organon checkout to read the source.</p>}
    </section>
    <section className="space-y-3">
      <h2 className="text-xl font-semibold tracking-tight">Installed modules</h2>
      <div className="grid gap-3 @xl/studio:grid-cols-2 @4xl/studio:grid-cols-3">
        {runtimeModules.map(({ id, name, path, description }) => <Link key={id} prefetch={false}
          href={{ pathname: '/runtime/source', query: { file: 'model/examples/studio/' + path } }}
          className="group flex flex-col gap-1.5 rounded-xl border border-slate-200 p-4 text-sm transition hover:border-cyan-300 hover:shadow-sm">
          <span className="flex items-center justify-between font-semibold">{name}
            <ArrowUpRightIcon className="size-4 text-slate-400 group-hover:text-cyan-800"/>
          </span>
          <span className="grow leading-5 text-slate-600">{description}</span>
          <code className="mt-1 text-xs text-cyan-800 group-hover:underline">{path}</code>
        </Link>)}
      </div>
    </section>
    <nav aria-label="More code maps" className="flex flex-wrap gap-x-5 gap-y-2 text-sm font-medium text-cyan-800">
      <Link className="hover:underline" href="/runtime/map?topic=dataframe">Trace DataFrame →</Link>
      <Link className="hover:underline" href="/runtime/map?topic=automation">Trace Automation →</Link>
      <Link className="hover:underline" href="/runtime/map?topic=verification">Compare result checks →</Link>
    </nav>
  </main>;
}
