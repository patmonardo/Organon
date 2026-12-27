import { useState, useTransition } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { ArrowPathIcon, ChevronRightIcon } from '@heroicons/react/24/outline';
import { cn } from '@sdk/graphics/lib/utils';
import { entryKey } from '@/schema/catalog';
import type { Workspace } from '@/model/catalog';
import { action, badges, category, eyebrow, group, groups, searchText } from './entries';
import { Definition } from './definition';
import { CatalogFilters } from './filters';

type Kernel = NonNullable<Workspace['kernel']>;
export const branches = {
  operations: 'Operations', components: 'Frame Components', resources: 'Resources',
} satisfies Record<Kernel['branch'], string>;

export function branchHref(branch: Kernel['branch'], saved: boolean) {
  return '/catalog?group=' + branch + (saved ? '&view=saved' : '');
}

export function KernelCatalog({ model, query, setQuery }: {
  model: Kernel; query: string; setQuery: (text: string) => void;
}) {
  const { entries, source, purposes, datasetSource, branch, saved } = model;
  const router = useRouter();
  const [refreshing, startTransition] = useTransition();
  const [filter, setFilter] = useState<typeof groups[number]>('All');
  const [selected, select] = useState('');
  const unavailable = source === 'offline' || source === 'unavailable';
  const origin = source === 'live' ? 'Kernel · Application Server' : source === 'cli' ? 'Kernel · tsjson_cli'
    : source === 'saved' ? 'Saved snapshot' : source === 'empty' ? 'No snapshot' : 'Unavailable';
  const partial = branch === 'resources' && (datasetSource === 'unavailable' || datasetSource === 'unconfigured');
  const matches = entries.filter(row => searchText(row, purposes).includes(query.trim().toLowerCase()));
  const visible = matches.filter(row => filter === 'All' || group(row) === filter);
  const current = visible.find(row => entryKey(row) === selected) ?? visible[0];
  return <section className="space-y-4">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <h2 className="text-xl font-semibold">{branches[branch]}</h2>
      <div className="flex flex-wrap items-center gap-3">
        <span className="flex items-center gap-2 text-slate-600">
          <span className={cn('size-2 rounded-full', source === 'live' || source === 'cli' ? 'bg-teal-500' : 'bg-amber-500')} />
          {origin}
        </span>
        {(saved || source === 'live') &&
          <Link prefetch={false} href={branchHref(branch, !saved)} className={action}>
            {saved ? 'Current catalog' : 'Last snapshot'}
          </Link>}
        <button type="button" disabled={refreshing} onClick={() => startTransition(() => router.refresh())}
          className="flex items-center gap-2 rounded-lg border border-slate-200 px-3 py-2 hover:bg-slate-50">
          <ArrowPathIcon className={cn('size-4', refreshing && 'animate-spin')} />{refreshing ? 'Refreshing' : 'Refresh'}
        </button>
      </div>
    </header>
    {source === 'saved' && <p role="status" className="rounded-lg bg-blue-50 p-4 text-blue-950">
      Saved <time dateTime={model.savedAt}>{model.savedAt}</time> for {model.username} · {model.databaseId}.
      {' '}Check the current catalog for availability.
    </p>}
    {partial && <p role="status" className="rounded-lg bg-amber-50 p-4 text-amber-950">
      {datasetSource === 'unavailable' ? 'Collections could not read the Dataset catalog.' : 'Dataset discovery is unavailable for this scope.'}
      {' '}Resource counts exclude Datasets.
    </p>}
    {unavailable && <div role="status" className="space-y-1 rounded-lg bg-amber-50 p-4 text-amber-950">
      <p>{source === 'unavailable'
        ? (branch === 'components' ? 'Studio could not read the Kernel’s Frame schemas.' : 'Studio could not reach the Kernel catalog.')
        : 'Studio is running without a Kernel Application Server connection.'}</p>
      <p>{branch === 'resources' ? 'Graphs, Datasets, recipes and trained Models require a Kernel session.'
        : 'Check the local Kernel CLI or connect the Kernel Application Server.'}</p>
    </div>}
    {source === 'empty' || source === 'unreadable' ? <p role="status">
      {source === 'empty' ? 'No snapshot has been saved for this user and database.'
        : 'The saved snapshot is unavailable. Check the Kernel Application Server connection and catalog file.'}
    </p> : !unavailable && <>
      {branch === 'operations' && <CatalogFilters matches={matches} filter={filter}
        onFilter={value => { setFilter(value); select(''); }} />}
      {current ? <div className="grid items-start gap-5 @[47rem]/studio:grid-cols-[minmax(12rem,0.75fr)_minmax(0,1.25fr)]">
        <div className="min-w-0 overflow-hidden rounded-xl border border-slate-200">
          <div className="flex justify-between bg-slate-50 px-4 py-3">
            <h2 className={cn(eyebrow, 'text-slate-600')}>Entries</h2>
            <span aria-live="polite" className="text-xs text-slate-500">{visible.length} of {entries.length}</span>
          </div>
          <div key={filter + query} className="max-h-56 divide-y divide-slate-100 overflow-y-auto @[47rem]/studio:max-h-[60vh]">
            {visible.map(row => {
              const [Icon, color] = badges[group(row)];
              const active = current === row;
              return <button key={entryKey(row)} type="button" onClick={() => select(entryKey(row))} aria-pressed={active}
                className={cn('flex w-full items-center gap-3 border-l-[3px] p-3 text-left focus-visible:outline-offset-[-3px]',
                  active ? 'border-l-blue-600 bg-blue-50' : 'border-l-transparent hover:bg-slate-50')}>
                <span className={cn('rounded-lg p-2', color)}><Icon className="size-5" /></span>
                <span className="min-w-0 flex-1"><span className="block text-sm font-semibold text-slate-900 [overflow-wrap:anywhere]">{row.name}</span>
                  <span className="block text-xs text-slate-600">{category(row)}</span></span>
                <ChevronRightIcon className={cn('size-4 shrink-0', active ? 'text-blue-700' : 'text-slate-400')} />
              </button>;
            })}
          </div>
        </div>
        <Definition key={entryKey(current)} row={current} purposes={purposes} source={source} datasetSource={datasetSource} />
      </div> : <div className="rounded-xl border border-slate-200 p-8 text-sm text-slate-700">
        <p>{!query && branch === 'resources' ? (partial ? 'No other resources were reported.' : 'No resources in this scope.') : 'No matching entries.'}</p>
        {(query || filter !== 'All') && <button type="button" className={cn(action, 'mt-3')}
          onClick={() => { setFilter('All'); setQuery(''); }}>Clear filters</button>}
      </div>}
    </>}
  </section>;
}
