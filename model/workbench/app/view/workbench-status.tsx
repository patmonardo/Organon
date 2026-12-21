'use client';

import { useState } from 'react';
import { QueryClient, useQuery } from '@tanstack/react-query';
import { KernelSession } from '@data/schema/workbench';
import {
  ArrowPathIcon, ArrowUpRightIcon, CircleStackIcon, CommandLineIcon, CpuChipIcon,
  QueueListIcon, RectangleGroupIcon,
} from '@heroicons/react/24/outline';
import Link from 'next/link';
import clsx from 'clsx';

const heading = 'flex items-center gap-2 text-sm font-semibold text-slate-900';
const more = 'ml-auto size-4 text-slate-400 group-hover:text-blue-700';
const tile = 'group min-w-0 space-y-3 p-5 hover:bg-blue-50/50';
const value = 'text-3xl font-semibold tracking-tight tabular-nums text-slate-950';

export function SessionStatus() {
  const [client] = useState(() => new QueryClient());
  const { data, isError, isFetching, refetch, dataUpdatedAt } = useQuery({
    queryKey: ['workbench.session'], retry: false, refetchInterval: 10000, networkMode: 'always',
    async queryFn({ signal }) {
      const response = await fetch('/workbench/status?view=session', { cache: 'no-store', signal });
      if (!response.ok) throw new Error('Session status unavailable');
      return KernelSession.parse(await response.json());
    },
  }, client);
  const status = isError ? undefined : data;
  const connected = status?.kernel === 'connected';
  const label = isError ? 'Status unavailable' : !status ? 'Checking session' : connected ? 'Kernel connected'
    : status.kernel === 'unconfigured' ? 'Offline examples' : 'Kernel unavailable';
  const jobs = status?.jobs;
  const catalog = status?.catalog;
  const latest = jobs?.latest;
  return <section aria-label="Kernel session" className="overflow-hidden rounded-2xl border border-slate-200 bg-white text-sm text-slate-600">
    <div className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-200 bg-slate-50 px-5 py-3">
      <div className="flex flex-wrap items-center gap-3">
        <h2 className={heading}><CpuChipIcon className="size-5 text-blue-700" />Kernel session</h2>
        {status?.version && <code className="text-xs">gds {status.version}</code>}
        <span role="status" className="flex items-center gap-2 text-xs">
          <span className={clsx('size-2 rounded-full', connected ? 'bg-teal-500' : 'bg-slate-400')} />
          {label}
        </span>
      </div>
      <button type="button" aria-label="Refresh Kernel session" disabled={isFetching}
        onClick={() => void refetch()} className="flex items-center gap-2 text-xs hover:text-blue-800">
        {status && <span>Checked {new Date(dataUpdatedAt).toLocaleTimeString()}</span>}
        <ArrowPathIcon className={clsx('size-4', isFetching && 'motion-safe:animate-spin')} />
      </button>
    </div>
    <div className="grid divide-y divide-slate-200 lg:grid-cols-3 lg:divide-x lg:divide-y-0">
      <Link href="/catalog" prefetch={false} className={tile}>
        <h3 className={heading}><RectangleGroupIcon className="size-5 text-blue-700" />Form Catalog <ArrowUpRightIcon className={more} /></h3>
        {catalog ? <>
          <p><span className={value}>{catalog.algorithms + catalog.analytic + catalog.synthetic}</span> Shell operations</p>
          <p className="text-xs leading-5">{catalog.algorithms} algorithms · {catalog.analytic} analytic · {catalog.synthetic} synthetic</p>
        </> : <p>{!status && !isError ? 'Reading definitions…' : 'Live definitions unavailable. Browse the Shell recording.'}</p>}
      </Link>
      <Link href="/catalog?group=resources" prefetch={false} className={tile}>
        <h3 className={heading}><CircleStackIcon className="size-5 text-teal-700" />Resources <ArrowUpRightIcon className={more} /></h3>
        {catalog ? <>
          <p><span className={value}>{catalog.graphs + (catalog.datasets ?? 0) + catalog.recipes + catalog.models}</span> {catalog.datasets === null ? 'known entries' : 'in this scope'}</p>
          <p className="text-xs leading-5">Graphs {catalog.graphs} · Datasets {catalog.datasets ?? 'unavailable'} · Training recipes {catalog.recipes} · Trained Models {catalog.models}</p>
        </> : <p>Resources require a live Form Catalog.</p>}
      </Link>
      <Link href="/jobs" prefetch={false} className={tile}>
        <h3 className={heading}><QueueListIcon className="size-5 text-violet-700" />TaskDaemon <ArrowUpRightIcon className={more} /></h3>
        {jobs ? <>
          <p><span className={value}>{jobs.active}</span> active · {jobs.calls} calls ended</p>
          <p className="text-xs leading-5">{jobs.succeeded} succeeded · {jobs.failed} failed · {jobs.canceled} canceled
            {jobs.omitted > 0 && <strong className="text-amber-800"> · {jobs.omitted} older jobs omitted</strong>}</p>
        </> : <p>{!status && !isError ? 'Checking jobs…' : 'Job monitor unavailable.'}</p>}
      </Link>
    </div>
    <div className="flex flex-wrap items-center justify-between gap-3 border-t border-slate-200 px-5 py-3">
      {catalog && <Link href="/catalog?group=components" className="font-medium text-blue-700 hover:underline">
        {catalog.components} Frame Components
      </Link>}
      {latest ? <Link href={{ pathname: '/jobs', query: { job: latest.id } }} className="min-w-0 flex-1 text-xs hover:underline [overflow-wrap:anywhere]">
        Latest job · {latest.state} · {latest.plan?.length ? 'Plan · ' + latest.plan.join(' → ') : latest.id}
      </Link> : jobs && <p className="text-xs">No jobs in this session.</p>}
      {catalog && <Link href="/automation?algorithm=pagerank" prefetch={false}
        className="inline-flex items-center gap-2 rounded-lg bg-blue-700 px-3 py-2 font-medium text-white hover:bg-blue-800">
        <CommandLineIcon className="size-4" />Open PageRank in Automation
      </Link>}
    </div>
  </section>;
}
