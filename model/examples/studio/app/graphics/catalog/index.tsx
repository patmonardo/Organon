'use client';

import { studioHref } from '@/data/pinakes/studio-links';
import { useState, useTransition } from 'react';
import { useRouter } from 'next/navigation';
import Link from 'next/link';
import { cn } from '@sdk/graphics/lib/utils';
import { ArrowPathIcon, ChevronRightIcon, RectangleGroupIcon } from '@heroicons/react/24/outline';
import { entryKey } from '@/schema/catalog';
import type { Catalog as CatalogModel } from '@/model/catalog';
import { action, badges, category, eyebrow, group, groups, searchText } from './entries';
import { Definition } from './definition';
import { Directory, type DirectoryInput } from './directory';
import { Dataset, type DatasetModel } from './dataset';
import { PinakesCatalog, type MethodCatalog } from './pinakes';
import type { StudioCatalogModel } from '@/data/pinakes/studio-catalog';
import { StudioCatalog } from './studio';
import { CatalogFilters } from './filters';
import { Grammar, type GrammarModel } from './grammar';

type Props = { model: CatalogModel; route: string };

export default function Catalog({ model, route }: { model: CatalogModel | DirectoryInput | DatasetModel | MethodCatalog | StudioCatalogModel | GrammarModel; route: string }) {
  const current = 'dataset' in model ? 'Dataset' : 'lexicon' in model ? 'Grammar' : 'frames' in model ? 'Studio' : 'methods' in model || 'directory' in model ? 'Directory' : 'FormServer';
  return <main className="mx-auto w-full max-w-6xl space-y-5">
    <header className="flex flex-wrap items-center justify-between gap-4">
      <div className="flex items-center gap-3">
        <span className="rounded-xl bg-blue-700 p-2.5 text-white"><RectangleGroupIcon className="size-7" /></span>
        <div>
          <Link href="/catalog?view=dataset" prefetch={false} className="block text-xs font-semibold tracking-wider text-blue-700 uppercase">Organon Studio</Link>
          <h1 className="text-3xl font-semibold tracking-tight">Catalog</h1>
        </div>
      </div>
      <nav aria-label="Catalog views" className="flex flex-wrap rounded-lg bg-slate-100 p-1 text-sm font-medium text-slate-600">
        {([['Directory', route], ['Grammar', route + '/grammar'], ['Logic', '/logic'], ['Studio', studioHref()], ['FormServer', route + '?view=form']] as const).map(([name, href]) =>
          <Link key={name} href={href} prefetch={false} aria-current={name === current ? 'page' : undefined}
            className="rounded-md px-4 py-2 hover:text-blue-700 aria-[current=page]:bg-white aria-[current=page]:text-blue-700 aria-[current=page]:shadow-sm">{name}</Link>)}
        <Link href="/baseframe?study=bibframe" className="rounded-md px-3 py-2 text-blue-700 hover:bg-white">BIBFRAME ↗</Link>
      </nav>
    </header>
    {'dataset' in model ? <Dataset model={model} /> :
      'lexicon' in model ? <Grammar key={model.initial} model={model} /> :
      'frames' in model ? <StudioCatalog model={model} /> :
      'directory' in model ? <Directory model={model} /> :
      'methods' in model ? <PinakesCatalog model={model} /> :
      <CatalogBrowser key={[model.source, model.initialGroup, model.initialFrame].join('/')} model={model} route={route} />}
  </main>;
}

function CatalogBrowser({ model, route }: Props) {
  const { entries, source, purposes, datasetSource, initialGroup } = model;
  const router = useRouter();
  const [refreshing, startTransition] = useTransition();
  const recorded = source === 'offline' || source === 'unavailable';
  const [filter, setFilter] = useState<typeof groups[number]>(
    recorded ? 'All' : initialGroup === 'components' ? 'Frame Components' : initialGroup === 'resources' ? 'Resources' : 'All',
  );
  const [query, setQuery] = useState(recorded ? '' : model.initialFrame);
  const [selected, select] = useState('');
  if (source === 'empty' || source === 'unreadable') {
    return <section className="space-y-4">
      <h2 className="text-xl font-semibold">Saved Catalog</h2>
      <p role="status">{source === 'empty'
        ? <>No snapshot has been saved for this user and database. Use <code>form_eval.saveCatalog</code> in the Kernel to save one.</>
        : 'The saved snapshot is unavailable. Check the Kernel connection and the catalog file.'}</p>
      <Link href={route + '?view=form'} className={action}>Return to FormServer</Link>
    </section>;
  }
  const cli = 'componentsOnly' in model && model.componentsOnly === true;
  const live = source === 'live';
  const partial = datasetSource === 'unavailable' || datasetSource === 'unconfigured';
  const matches = entries.filter(row => searchText(row, purposes).includes(query.trim().toLowerCase()));
  const visible = matches.filter(row => filter === 'All' || group(row) === filter);
  const current = visible.find(row => entryKey(row) === selected) ?? visible[0];
  return <section className="space-y-5">
    <header className="flex flex-wrap items-center justify-between gap-4">
      <h2 className="text-lg font-semibold">{cli ? 'Frame Components' : recorded ? 'Shell operations' : 'Operations, components and resources'}</h2>
      <div className="flex flex-wrap items-center gap-4">
        <span className="flex items-center gap-2 text-sm text-slate-600">
          <span className={cn('size-2 rounded-full', live ? 'bg-teal-500' : 'bg-amber-500')} />
          {cli ? 'Kernel · tsjson_cli' : live ? 'Kernel connected' : recorded ? 'Recorded Shell' : 'Saved snapshot'}
        </span>
        {!recorded && !cli && <Link prefetch={false} href={live ? route + '?view=saved' : route + '?view=form'} className={action}>
          {live ? 'Last snapshot' : 'Live catalog'}
        </Link>}
        <button type="button" disabled={refreshing} onClick={() => startTransition(() => router.refresh())} className="flex items-center gap-2 rounded-lg border border-slate-200 px-3 py-2 text-sm hover:bg-slate-50">
          <ArrowPathIcon className={cn('size-4', refreshing && 'animate-spin')} />{refreshing ? 'Refreshing' : 'Refresh'}
        </button>
      </div>
    </header>
    {model.source === 'saved' && <p role="status" className="rounded-lg bg-blue-50 p-4 text-sm text-blue-950">
      Saved <time dateTime={model.savedAt}>{model.savedAt}</time> for {model.username} · {model.databaseId}.
      {' '}All entries describe that moment. Check the live catalog for current availability.
    </p>}
    {partial && <p role="status" className="rounded-lg bg-amber-50 p-4 text-sm text-amber-950">
      {datasetSource === 'unavailable' ? 'Collections could not read the Dataset catalog.' : 'Dataset discovery is unavailable for this scope.'}
      {' '}Resource counts exclude Datasets.
    </p>}
    {recorded && <p role="status" className="rounded-lg bg-amber-50 p-4 text-sm text-amber-950">
      {source === 'offline' ? 'No local Kernel connection is configured.' : 'The live Catalog is unavailable.'}
      {' '}This recording includes Shell operations only. Connect the Kernel for Frame schemas, defaults and session resources.
    </p>}
    {cli && <p className="text-sm text-slate-600">The local Kernel reports Object Frame schemas. Open the{' '}
      <Link className={action} href={route + '?view=form'}>Shell catalog</Link> for operations.</p>}
    <CatalogFilters componentsOnly={cli} matches={matches} recorded={recorded} query={query} filter={filter}
      onQuery={value => { setQuery(value); select(''); }}
      onFilter={value => { setFilter(value); select(''); }} />
    {current ? <div className="grid items-start gap-5 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.05fr)]">
      <div className="min-w-0 overflow-hidden rounded-xl border border-slate-200">
        <div className="flex justify-between bg-slate-50 px-4 py-3">
          <h2 className={cn(eyebrow, 'text-slate-600')}>Entries</h2>
          <span aria-live="polite" className="text-xs text-slate-500">{visible.length} of {entries.length}</span>
        </div>
        <div key={filter + query} className="max-h-56 divide-y divide-slate-100 overflow-y-auto lg:max-h-[60vh]">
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
      <p>{filter === 'Resources' && !query && !partial ? 'No graphs, Datasets, training recipes or trained Models in this scope.' : 'No matching catalog entries.'}</p>
      <button type="button" className={cn(action, 'mt-3')} onClick={() => { setFilter('All'); setQuery(''); }}>Clear filters</button>
    </div>}
  </section>;
}
