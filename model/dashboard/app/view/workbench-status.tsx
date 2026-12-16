'use client';

import { useState } from 'react';
import { QueryClient, useQuery } from '@tanstack/react-query';
import { WorkbenchStatus } from '@data/schema/workbench';
import { QueueListIcon } from '@heroicons/react/24/outline';
import Link from 'next/link';
import clsx from 'clsx';

export function SessionStatus() {
  const [client] = useState(() => new QueryClient());
  const { data, isError } = useQuery({
    queryKey: ['workbench.status'], retry: false, refetchInterval: 10000, networkMode: 'always',
    async queryFn({ signal }) {
      const response = await fetch('/workbench/status', { cache: 'no-store', signal });
      if (!response.ok) throw new Error('Session status unavailable');
      return WorkbenchStatus.parse(await response.json());
    },
  }, client);
  const status = isError ? undefined : data;
  const connected = status?.kernel === 'connected';
  const label = isError ? 'Status unavailable' : !status ? 'Checking session' : connected ? 'Kernel connected'
    : status.kernel === 'unconfigured' ? 'Offline examples' : 'Kernel unavailable';
  const jobs = status?.jobs;
  return <div className="flex flex-wrap items-center gap-3">
    <span role="status" className="flex items-center gap-2 text-xs text-slate-600">
      <span className={clsx('size-2 rounded-full', connected ? 'bg-teal-500' : 'bg-slate-400')} />
      {label}
    </span>
    <Link href="/jobs" className="flex items-center gap-2 rounded-lg border border-slate-200 px-3 py-2 hover:bg-slate-50">
      <QueueListIcon className="size-5" />
      {jobs ? jobs.omitted ? 'Jobs · Partial snapshot' : `Jobs · ${jobs.active} active`
        : connected ? 'Jobs unavailable' : 'View jobs'}
    </Link>
  </div>;
}
