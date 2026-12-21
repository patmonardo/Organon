import type { ReactNode } from 'react';
import Link from 'next/link';
import { MetaFrameStudies } from '@graphics/workbench/metaframe-studies';
import { ArrowRightIcon, CommandLineIcon } from '@heroicons/react/24/outline';
import { PipelineDiagram } from './shell-pipelines';
import type { analyticsGuides } from '@model/analytics';

export function AnalyticsView({ guides, children }: { guides: typeof analyticsGuides; children: ReactNode }) {
  return <main className="mx-auto max-w-6xl space-y-5 text-slate-900 [overflow-wrap:anywhere]">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">Analytics</h1>
        <p className="mt-1 text-sm text-slate-600">Query a graph, analyze documents or trace a result back to its observations.</p>
      </div>
      <Link href="/doctrine/shell?namespace=shell.analytics"
        className="flex items-center gap-2 rounded-lg bg-blue-50 px-3 py-2 text-sm font-medium text-blue-700 hover:bg-blue-100">
        <CommandLineIcon className="size-5" />Shell · Analytics
      </Link>
    </header>
    <section aria-label="Analytics workflows" className="grid gap-4 md:grid-cols-2">
      {guides.map(guide => (
        <Link key={guide.operator} href={guide.href}
          className="group flex min-w-0 flex-col gap-2 rounded-xl bg-slate-900 bg-[radial-gradient(#ffffff1a_1px,transparent_1px)] bg-[size:12px_12px] p-5 text-white hover:bg-slate-800">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <code className="text-xs text-slate-300">{guide.operator}</code>
            <PipelineDiagram id={guide.id} className="w-28" />
          </div>
          <h2 className="font-semibold">{guide.title}</h2>
          <p className="flex-1 text-sm text-slate-300">{guide.purpose}</p>
          <span className="mt-2 flex items-center gap-2 text-sm font-medium text-cyan-200 group-hover:underline">
            {guide.manual ? 'View Shell example' : 'Open Analytics GQL'} <ArrowRightIcon className="size-4" />
          </span>
        </Link>
      ))}
    </section>
    <Link href="/baseframe" className="flex items-center justify-between gap-3 rounded-xl border border-blue-200 bg-blue-50 p-4 text-sm font-medium text-blue-900 hover:bg-blue-100">
      Inspect BaseFrame Components and Polars plans <ArrowRightIcon className="size-4 shrink-0" />
    </Link>
    <MetaFrameStudies />
    <Link href="/doctrine/documents" className="flex items-center justify-between gap-3 rounded-xl bg-amber-50 px-5 py-4 text-sm font-medium text-amber-950 hover:bg-amber-100">
      <span>Why is the cat undetermined? Follow a document through all three Frames.</span>
      <ArrowRightIcon className="size-5 shrink-0" />
    </Link>
    {children}
  </main>;
}
