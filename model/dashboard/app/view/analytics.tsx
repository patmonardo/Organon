import type { ReactNode } from 'react';
import Link from 'next/link';
import { ArrowRightIcon, BookOpenIcon, DocumentMagnifyingGlassIcon, ShareIcon } from '@heroicons/react/24/outline';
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
        <BookOpenIcon className="size-5" />Analytics manual
      </Link>
    </header>
    <section aria-label="Analytics workflows" className="grid gap-4 md:grid-cols-2">
      {guides.map(guide => {
        const Icon = guide.manual ? DocumentMagnifyingGlassIcon : ShareIcon;
        return <Link key={guide.operator} href={guide.href}
          className="group flex min-w-0 flex-col gap-2 rounded-xl border border-slate-200 bg-white p-5 hover:border-blue-400">
          <div className="flex items-center gap-2 text-xs text-slate-600">
            <Icon className="size-5 shrink-0 text-blue-700" />
            <code>{guide.operator}</code>
          </div>
          <h2 className="font-semibold">{guide.title}</h2>
          <p className="flex-1 text-sm text-slate-600">{guide.purpose}</p>
          <span className="mt-1 flex items-center gap-2 text-sm font-medium text-blue-700 group-hover:underline">
            {guide.manual ? 'View Shell example' : 'Open Analytics GQL'} <ArrowRightIcon className="size-4" />
          </span>
        </Link>;
      })}
    </section>
    <Link href="/doctrine/documents" className="flex items-center justify-between gap-3 rounded-xl bg-amber-50 px-5 py-4 text-sm font-medium text-amber-950 hover:bg-amber-100">
      <span>Why is the cat undetermined? Follow a document through all three Frames.</span>
      <ArrowRightIcon className="size-5 shrink-0" />
    </Link>
    {children}
  </main>;
}
