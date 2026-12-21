'use client';

import { useState } from 'react';
import { DoctrineHelp } from './doctrine';
import type { doctrineReading } from '@model/doctrine';
import { QueryClient, useQuery } from '@tanstack/react-query';
import {
  ArrowPathIcon, CheckCircleIcon, CodeBracketIcon, ExclamationCircleIcon, MagnifyingGlassIcon,
  NoSymbolIcon, PauseIcon, PlayIcon, QueueListIcon, SignalIcon,
} from '@heroicons/react/24/outline';
import clsx from 'clsx';
import {
  componentLimit, isActiveJob, TaskSnapshotResponse,
  type TaskEvent, type TaskJob, type TaskSnapshot,
} from '@organon/model/sdsl/task-snapshot';

const filters = [
  { id: 'active', label: 'Active', icon: SignalIcon, color: 'text-blue-600' },
  { id: 'succeeded', label: 'Succeeded', icon: CheckCircleIcon, color: 'text-emerald-600' },
  { id: 'failed', label: 'Failed', icon: ExclamationCircleIcon, color: 'text-rose-600' },
  { id: 'canceled', label: 'Canceled', icon: NoSymbolIcon, color: 'text-slate-500' },
] as const;
type Filter = 'all' | typeof filters[number]['id'];

function matches(job: TaskJob, filter: Filter) {
  return filter === 'all' || (filter === 'active' ? isActiveJob(job) : job.state === filter);
}

function Status({ job }: { job: TaskJob }) {
  return (
    <span className={clsx('inline-flex items-center gap-1.5 whitespace-nowrap rounded-full px-2 py-1 text-xs font-medium capitalize',
      isActiveJob(job) && 'bg-blue-100 text-blue-800',
      job.state === 'succeeded' && 'bg-emerald-50 text-emerald-800',
      job.state === 'failed' && 'bg-rose-50 text-rose-800',
      job.state === 'canceled' && 'bg-slate-100 text-slate-700')}>
      <span className="h-1.5 w-1.5 rounded-full bg-current" />
      {job.stopRequested && isActiveJob(job) ? 'Stopping' : job.state}
    </span>
  );
}

function describe(event: TaskEvent['observation']) {
  switch (event.event) {
    case 'job_begun': return 'Job started';
    case 'job_ended': return 'Job ' + event.state;
    case 'stop_requested': return 'Stop requested';
    case 'job_failed': return 'Failure · ' + event.class;
    case 'stage_begun': return 'Started ' + event.stage;
    case 'stage_ended': return 'Finished ' + event.stage;
    case 'call_begun':
    case 'call_ended':
      return 'Call ' + (event.index + 1) + ' · ' + event.component + ' / ' + event.mode +
        ' · ' + (event.event === 'call_begun' ? 'started' : event.outcome);
  }
}

function memorySize(bytes: number) {
  const units = ['B', 'KiB', 'MiB', 'GiB', 'TiB', 'PiB'];
  const unit = Math.floor(Math.log2(Math.max(bytes, 1)) / 10);
  return (bytes / 1024 ** unit).toLocaleString(undefined, { maximumFractionDigits: 2 }) + ' ' + units[unit];
}

function GraphMemory({ store }: { store: NonNullable<TaskJob['graphStore']> }) {
  return (
    <section className="border-b border-slate-200 px-5 py-4">
      <h3 className="mb-2 text-sm font-semibold">Estimated graph memory</h3>
      <dl className="flex flex-wrap gap-2 tabular-nums">
        {(['input', 'output'] as const).map(phase => {
          const sample = store[phase];
          return sample && (
            <div key={phase} className={clsx('flex-1 basis-32 rounded-lg px-3 py-2',
              phase === 'input' ? 'bg-slate-50' : 'bg-blue-50 text-blue-950')}>
              <dt className="text-xs font-medium capitalize">{phase}</dt>
              <dd className="text-lg font-semibold" title={sample.estimatedBytes.toLocaleString() + ' bytes'}>
                {memorySize(sample.estimatedBytes)}
              </dd>
              <dd className="text-xs text-slate-600">
                {sample.nodes.toLocaleString()} nodes · {sample.relationships.toLocaleString()} links
              </dd>
            </div>
          );
        })}
      </dl>
    </section>
  );
}

function ComponentPlan({ plan }: { plan: NonNullable<TaskJob['gdsl']> }) {
  const { componentCount, components } = plan;
  return (
    <details open={componentCount <= 4} className="border-b border-slate-200 px-5 py-3">
      <summary className="cursor-pointer text-sm font-semibold">
        GDSL plan <span className="ml-1 text-xs font-normal text-slate-600">
          {componentCount} {componentCount === 1 ? 'component' : 'components'}
        </span>
      </summary>
      {components === null ? (
        <p className="pt-2 text-xs text-slate-600">Only the count is available above {componentLimit} components.</p>
      ) : (
        <ol className="max-h-56 divide-y divide-slate-100 overflow-auto" aria-label="Planned execution order">
          {components.map(({ index, component, mode, intension, requires }) => (
            <li key={index} className="flex items-start gap-2 py-2 text-xs">
              <span className="rounded bg-slate-100 px-2 py-1 font-mono text-slate-700">#{index + 1}</span>
              <div className="min-w-0 flex-1 break-words">
                <div className="flex flex-wrap items-center gap-2">
                  <span className="font-mono text-sm font-medium">{component}</span>
                  {intension && <span className={clsx('rounded-full px-2 py-0.5',
                    intension === 'analytic' ? 'bg-violet-50 text-violet-800' : 'bg-teal-50 text-teal-800')}>
                    {intension}
                  </span>}
                </div>
                <span className="text-slate-600">{mode}
                  {requires.length > 0 && ' · requires ' + requires.map(id => '#' + (id + 1)).join(', ')}
                </span>
              </div>
            </li>
          ))}
        </ol>
      )}
    </details>
  );
}

function Ledger({ job }: { job: TaskJob }) {
  return (
    <section className="min-w-0 overflow-hidden rounded-xl border border-slate-200" aria-label="Selected job">
      <div className="space-y-2 border-b border-slate-200 p-5">
        <div className="flex items-center justify-between gap-2">
          <h2 className="font-semibold">Job ledger</h2>
          <Status job={job} />
        </div>
        <p className="break-words text-sm font-medium">{job.task}</p>
        <p className="break-all font-mono text-xs text-slate-500">{job.id}</p>
        <p className="break-words text-xs text-slate-600">Owner · {job.owner}</p>
        {job.stage && <p className="break-words text-sm text-blue-700">{job.stage}</p>}
      </div>
      {job.graphStore && <GraphMemory store={job.graphStore} />}
      {job.gdsl && <ComponentPlan plan={job.gdsl} />}
      <div className="flex justify-between bg-slate-50 px-5 py-3 text-xs font-medium text-slate-600">
        <span>Latest events</span><span>Since acceptance</span>
      </div>
      <ol className="max-h-[45vh] overflow-y-auto px-5 py-3" aria-label="Latest ledger events">
        {job.events.map(({ sequence, observation, atMs }) => (
          <li key={sequence} className="relative flex gap-3 border-l border-slate-200 py-2 pl-4 text-sm last:border-transparent">
            <span className={clsx('absolute -left-1 top-3.5 h-2 w-2 rounded-full ring-4 ring-white',
              observation.event === 'job_failed' ? 'bg-rose-500' :
              observation.event === 'stop_requested' ? 'bg-amber-500' :
              observation.event === 'call_ended' && observation.outcome === 'completed' ? 'bg-emerald-500' :
              observation.event.startsWith('job_') ? 'bg-blue-600' : 'bg-slate-300')} />
            <span className="min-w-0 flex-1 break-words">{describe(observation)}</span>
            <span className="pt-0.5 text-xs tabular-nums text-slate-500">{atMs.toLocaleString()} ms</span>
          </li>
        ))}
      </ol>
      {!job.events.length && <p className="p-5 text-sm text-slate-500">Waiting for the first event…</p>}
    </section>
  );
}

function JobBrowser({ snapshot, jobId }: { snapshot: TaskSnapshot; jobId?: string }) {
  const [filter, setFilter] = useState<Filter>('all');
  const [search, setSearch] = useState(jobId ?? '');
  const [selected, setSelected] = useState<string>();
  const { jobs, omitted } = snapshot;
  const query = search.trim().toLowerCase();
  const rows = jobs.filter(job => matches(job, filter) &&
    ([job.id, job.task, job.owner, job.stage].some(value => value?.toLowerCase().includes(query)) ||
      job.gdsl?.components?.some(call => call.component.toLowerCase().includes(query))));
  const current = rows.find(job => job.id === selected) ?? rows.find(isActiveJob) ?? rows[0];

  return (
    <>
      <div className="mb-6 grid grid-cols-2 gap-3 lg:grid-cols-4">
        {filters.map(({ id, label, icon: Icon, color }) => (
          <button key={id} type="button" aria-pressed={filter === id}
            onClick={() => setFilter(filter === id ? 'all' : id)}
            className={clsx('flex flex-wrap items-center justify-between gap-2 rounded-xl border p-4 text-left',
              filter === id ? 'border-blue-500 bg-blue-50' : 'border-slate-200 hover:border-blue-300')}>
            <span className="flex items-center gap-2 text-sm font-medium text-slate-600">
              <Icon className={clsx('w-5', color)} />{label}
            </span>
            <span className="text-2xl font-semibold tabular-nums">{jobs.filter(job => matches(job, id)).length}</span>
          </button>
        ))}
      </div>
      <div className="grid items-start gap-5 xl:grid-cols-[minmax(0,1.35fr)_minmax(20rem,1fr)]">
        <section className="min-w-0 overflow-hidden rounded-xl border border-slate-200" aria-label="Job list">
          <div className="flex flex-wrap items-center justify-between gap-3 p-4">
            <h2 className="font-semibold">Jobs <span className="ml-1 text-sm font-normal text-slate-500">{rows.length} of {jobs.length}</span></h2>
            <label className="relative">
              <MagnifyingGlassIcon className="absolute left-2.5 top-2.5 w-4 text-slate-500" />
              <input type="search" aria-label="Search jobs" placeholder="Search jobs" value={search}
                onChange={e => setSearch(e.target.value)}
                className="w-full rounded-lg border-slate-300 py-2 pl-8 text-sm" />
            </label>
          </div>
          <div className="max-h-[57vh] overflow-y-auto">
            {rows.map(job => (
              <button key={job.id} type="button" aria-pressed={job === current} onClick={() => setSelected(job.id)}
                className={clsx('flex w-full flex-wrap items-center justify-between gap-3 border-t border-slate-100 p-4 text-left',
                  job === current ? 'bg-blue-50 shadow-[inset_3px_0_0_#2563eb]' : 'hover:bg-slate-50')}>
                <span className="min-w-0 flex-1 basis-56">
                  <span className="block break-words text-sm font-medium">
                    {job.task.split('::').map((part, index) =>
                      <span key={index}>{index > 0 && <>::<wbr /></>}{part}</span>)}
                  </span>
                  <span className="mt-1 block break-words text-xs text-slate-500">
                    <span className="font-mono">{job.id.slice(0, 8)}</span> · {job.owner} · {job.calls} {job.calls === 1 ? 'call' : 'calls'} ended
                  </span>
                </span>
                <Status job={job} />
              </button>
            ))}
          </div>
          {!rows.length && <div className="border-t p-8 text-center text-sm text-slate-600">
            {jobs.length ? <><p>No matching jobs.</p>
              <button className="mt-2 text-blue-700" onClick={() => { setFilter('all'); setSearch(''); }}>Clear filters</button>
            </> : 'Connected. Waiting for the first job…'}
          </div>}
          {omitted > 0 && <p className="border-t p-3 text-xs text-slate-500">{omitted} older jobs omitted.</p>}
        </section>
        {current && <Ledger key={current.id} job={current} />}
      </div>
    </>
  );
}

async function readSnapshot(signal: AbortSignal) {
  const response = await fetch('/jobs/snapshot', { cache: 'no-store', signal });
  if (!response.ok) throw new Error(response.status === 502 ? 'Invalid snapshot' : 'Disconnected');
  return TaskSnapshotResponse.parse(await response.json()).data;
}

export function JobsView({ reading, jobId }: { reading?: ReturnType<typeof doctrineReading>; jobId?: string }) {
  const [client] = useState(() => new QueryClient());
  const [paused, setPaused] = useState(false);
  const { data, dataUpdatedAt, isError, error } = useQuery({
    queryKey: ['task.snapshot'],
    queryFn: ({ signal }) => readSnapshot(signal),
    refetchInterval: query => query.state.status === 'error' ? 3000 : 750,
    retry: false, enabled: !paused,
    networkMode: 'always',
  }, client);
  function togglePause() {
    // Disabling polling alone would still let an in-flight response replace the view.
    if (!paused) void client.cancelQueries({ queryKey: ['task.snapshot'] });
    setPaused(!paused);
  }

  const status = paused ? 'Paused' : isError ? 'Disconnected' : data ? 'Live' : 'Connecting';
  return (
    <main className="mx-auto max-w-7xl">
      <header className="mb-6 flex flex-wrap items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Jobs</h1>
          <p className="mt-1 text-sm text-slate-600">TaskDaemon{data && ' · PID ' + data.pid}</p>
        </div>
        <div className="flex flex-wrap items-center gap-3 text-sm">
          <span role="status" className="flex items-center gap-2">
            <span className={clsx('h-2 w-2 rounded-full', status === 'Live' ? 'bg-emerald-500' : 'bg-amber-500')} />
            {status}
          </span>
          {data && <span className="tabular-nums text-slate-500">{new Date(dataUpdatedAt).toLocaleTimeString()}</span>}
          {reading && <DoctrineHelp reading={reading} />}
          {data && <a href="/jobs/context" className="flex items-center gap-1.5 text-blue-700 hover:underline">
            <CodeBracketIcon className="w-4" />Agent context
          </a>}
          {data && <button type="button" className="flex items-center gap-2 rounded-lg border px-3 py-2 hover:bg-slate-50"
            onClick={togglePause}>
            {paused ? <PlayIcon className="w-4" /> : <PauseIcon className="w-4" />}
            {paused ? 'Resume' : 'Pause'} updates
          </button>}
        </div>
      </header>
      {isError && <div role="alert" className="mb-5 rounded-xl border border-amber-200 bg-amber-50 p-4 text-sm text-amber-950">
        {error.message === 'Invalid snapshot' ? 'Could not validate the TaskDaemon snapshot.' : 'TaskDaemon is unavailable.'}
        {data && ' Showing the last confirmed snapshot.'} {!paused && 'Retrying automatically.'}
      </div>}
      {data ? <JobBrowser key={data.pid + '/' + (jobId ?? '')} snapshot={data} jobId={jobId} /> :
        <div className="rounded-xl border border-slate-200 px-5 py-14 text-center">
          {isError ? <QueueListIcon className="mx-auto w-9 text-blue-600" /> : <ArrowPathIcon className="mx-auto w-7 animate-spin text-slate-400" />}
          <h2 className="mt-3 font-medium">{isError ? 'Connect a Kernel session' : 'Reading the job table…'}</h2>
          {isError && <p className="mt-2 text-sm text-slate-600">To watch the example, run <code className="rounded bg-slate-100 px-1.5 py-1">corepack pnpm jobs</code> in model/workbench.</p>}
        </div>}
    </main>
  );
}
