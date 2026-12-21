'use client';

import { useState } from 'react';
import Link from 'next/link';
import clsx from 'clsx';
import {
  ArrowPathIcon, ArrowUpRightIcon, ChevronRightIcon, CircleStackIcon,
  CommandLineIcon, CubeTransparentIcon, MagnifyingGlassIcon,
  ShareIcon, Square3Stack3DIcon, XMarkIcon,
} from '@heroicons/react/24/outline';
import { entryKey, type CatalogEntry } from '@data/schema/form-catalog';
import type { formCatalog } from '@controller/form-catalog';

type Props = Awaited<ReturnType<typeof formCatalog>> & { initialGroup?: string };
const groups = ['All', 'Algorithms', 'Analytic', 'Synthetic', 'Frame Components', 'Resources'] as const;
const badges = {
  Algorithms: [ShareIcon, 'bg-blue-50 text-blue-700'],
  Analytic: [CommandLineIcon, 'bg-teal-50 text-teal-700'],
  Synthetic: [Square3Stack3DIcon, 'bg-violet-50 text-violet-700'],
  'Frame Components': [CubeTransparentIcon, 'bg-amber-50 text-amber-800'],
  Resources: [CircleStackIcon, 'bg-slate-100 text-slate-700'],
} as const;
const eyebrow = 'text-[0.68rem] font-semibold uppercase tracking-[0.14em]';
const action = 'inline-flex items-center gap-1.5 text-sm font-medium text-blue-700 hover:underline';

function group(row: CatalogEntry): keyof typeof badges {
  if (row.type === 'component') return 'Frame Components';
  if (row.type !== 'operation') return 'Resources';
  return row.kind === 'algorithm' ? 'Algorithms' : row.intension === 'analytic' ? 'Analytic' : 'Synthetic';
}

function datasetStatus(row: Extract<CatalogEntry, { type: 'dataset' }>) {
  switch (row.fileStatus) {
    case 'present': return 'File present';
    case 'missing': return 'File missing';
    default: return 'File unchecked';
  }
}

function category(row: CatalogEntry) {
  switch (row.type) {
    case 'operation': return row.kind === 'algorithm' ? 'Algorithm' : group(row) + ' operation';
    case 'component': return row.frame;
    case 'dataset': return 'Dataset · ' + datasetStatus(row);
    case 'graph': return 'GraphStore';
    case 'recipe': return 'Training recipe';
    case 'model': return 'Trained Model';
  }
}

function searchText(row: CatalogEntry, purposes: Props['purposes']) {
  const terms = [row.name, category(row)];
  if (row.type === 'operation') {
    terms.push(row.operator, ...row.modes, purposes[row.name], ...Object.keys(row.defaults ?? {}));
  } else if (row.type === 'component') {
    for (const table of row.tables) terms.push(table.name, ...table.columns.map(([name]) => name));
  } else if (row.type === 'dataset') terms.push(row.format);
  else if (row.type !== 'graph') terms.push(row.family);
  return terms.join(' ').toLowerCase();
}

function Definition({ row, purposes, source, datasetSource }: Pick<Props, 'purposes' | 'source' | 'datasetSource'> & { row: CatalogEntry }) {
  const [Icon] = badges[group(row)];
  return <section aria-label="Selected definition" className="min-w-0 self-start overflow-hidden rounded-xl border border-slate-200">
    <div className="bg-slate-900 p-5 text-white sm:p-6">
      <div className={clsx(eyebrow, 'flex items-center gap-2 text-teal-200')}>
        <Icon className="size-5" />{category(row)}
      </div>
      <h2 className="mt-3 text-2xl font-semibold tracking-tight [overflow-wrap:anywhere]">{row.name}</h2>
      {row.type === 'operation' && <p className="mt-2 text-sm leading-6 text-slate-300">{purposes[row.name]}</p>}
      {row.type === 'component' && <p className="mt-2 text-sm text-slate-300">Object Frame schemas declared by the Component driver</p>}
    </div>
    <div className="space-y-5 p-5 text-sm text-slate-700 sm:p-6">
      {row.type === 'operation' && <>
        <div>
          <p className={clsx(eyebrow, 'text-slate-500')}>Form operator</p>
          <code className="mt-2 block font-semibold text-slate-950 [overflow-wrap:anywhere]">{row.operator}</code>
        </div>
        <div className="flex flex-wrap items-center gap-2">
          <span className={clsx(eyebrow, 'mr-1 text-slate-500')}>Modes</span>
          {row.modes.map(mode => <code key={mode} className="rounded bg-slate-100 px-2 py-1 text-xs">{mode}</code>)}
        </div>
        {source === 'live' && row.kind === 'algorithm' &&
          <Link href={{ pathname: '/automation', query: { algorithm: row.name } }} prefetch={false}
            className="inline-flex items-center gap-2 rounded-lg bg-blue-700 px-4 py-2 font-medium text-white hover:bg-blue-800">
            Open in Automation <ArrowUpRightIcon className="size-4" />
          </Link>}
        {row.defaults && <details open className="border-t border-slate-200 pt-4">
          <summary className="cursor-pointer font-semibold text-slate-900">Config defaults</summary>
          <dl className="mt-2 divide-y divide-slate-100 font-mono text-xs">
            {Object.entries(row.defaults).map(([key, value]) =>
              <div className="flex flex-wrap justify-between gap-2 py-2 [overflow-wrap:anywhere]" key={key}>
                <dt>{key}</dt><dd className="text-blue-800">{JSON.stringify(value)}</dd>
              </div>)}
          </dl>
        </details>}
        {source === 'live' && row.kind === 'algorithm' && !row.defaults &&
          <p>This algorithm needs settings before the Kernel can describe its configuration.</p>}
        <div className="flex flex-wrap gap-4 border-t border-slate-200 pt-4">
          {purposes[row.name] && <Link className={action} href={'/doctrine/shell?component=' + encodeURIComponent(row.name)}>
            Shell manual <ArrowUpRightIcon className="size-4" /></Link>}
          {row.name === 'analytics.gql' && <Link className={action} href="/analytics/gql">Open GQL <ArrowUpRightIcon className="size-4" /></Link>}
          {row.name === 'analytics.sml' && <Link className={action} href="/doctrine?view=model">Model builder <ArrowUpRightIcon className="size-4" /></Link>}
        </div>
      </>}
      {row.type === 'component' && <>
        <h3 className="font-semibold text-slate-950">Object Frames · {row.tables.length}</h3>
        <div className="divide-y divide-slate-200">
          {row.tables.map((table, index) => <details key={table.name} open={index === 0} className="py-3 first:pt-0">
            <summary className="cursor-pointer break-words font-mono text-slate-900">{table.name}
              <span className="ml-2 font-sans text-xs text-slate-500">{[table.optional && 'optional', table.open && 'open schema',
                table.columns.length + ' declared columns'].filter(Boolean).join(' · ')}</span>
            </summary>
            <dl className="mt-2 rounded-lg bg-slate-50 px-3 py-1 font-mono text-xs">
              {table.columns.map(([name, dtype]) => <div key={name} className="flex flex-wrap justify-between gap-2 py-1.5 [overflow-wrap:anywhere]">
                <dt>{name}</dt><dd className="text-blue-800">{dtype}</dd>
              </div>)}
              {table.open && <div className="py-2 font-sans"><dt>Open schema</dt><dd>Additional columns depend on the supplied data.</dd></div>}
            </dl>
          </details>)}
        </div>
        {row.objectIndex && <p>Additional tables are listed in <code>{row.objectIndex}</code>.</p>}
        {row.frame !== 'LogicFrame' && <Link href={'/' + row.frame.toLowerCase()} className={action}>
          Explore {row.frame} <ArrowUpRightIcon className="size-4" /></Link>}
      </>}
      {row.type === 'dataset' && source === 'saved' && <p>
        At capture · {datasetStatus(row)} · {row.format} · {row.columnCount === null ? 'Schema unavailable' : row.columnCount + ' columns'}
      </p>}
      {row.type === 'dataset' && source !== 'saved' && <>
        <p>{datasetSource === 'saved' ? 'Listed in the saved Collections manifest.' : 'Listed in the open Collections catalog.'}</p>
        <p className={row.fileStatus === 'missing' ? 'text-amber-800' : undefined}>
          {row.fileStatus === 'missing' ? 'The catalog still has this name, but the data file is missing.'
            : row.fileStatus === 'present' ? 'The file is present. Inspection has not read or verified its rows.'
            : 'Inspection could not confirm whether the data file is present.'}
        </p>
        <p>Format <code>{row.format}</code> · {row.columnCount === null ? 'Schema unavailable' : row.columnCount + ' columns'}</p>
      </>}
      {row.type === 'graph' && <p>{row.nodeCount.toLocaleString('en-US')} nodes · {row.relationshipCount.toLocaleString('en-US')} relationships {source === 'saved' ? 'at capture' : 'in the current database'}</p>}
      {(row.type === 'model' || row.type === 'recipe') && <>
        <p>Family <code className="break-all">{row.family}</code></p>
        <p>{source === 'saved' ? 'Registered when this snapshot was saved.' : 'Available to the current user in this Kernel session.'}</p>
        <p>Config key <code>{row.type === 'model' ? 'modelName' : 'pipeline'}</code></p>
      </>}
      <details className="border-t border-slate-200 pt-4">
        <summary className="cursor-pointer font-medium">{source === 'live' ? 'Catalog entry' : 'Recorded entry'} · JSON</summary>
        <pre className="mt-3 max-h-80 overflow-auto rounded-lg bg-slate-100 p-3 text-xs">{JSON.stringify(row, null, 2)}</pre>
      </details>
    </div>
  </section>;
}

export function FormCatalogView(props: Props) {
  const { entries, source, purposes, datasetSource, initialGroup } = props;
  const recorded = source === 'offline' || source === 'unavailable';
  const [filter, setFilter] = useState<typeof groups[number]>(
    recorded ? 'All' : initialGroup === 'components' ? 'Frame Components' : initialGroup === 'resources' ? 'Resources' : 'All',
  );
  const [query, setQuery] = useState('');
  const [selected, select] = useState('');
  if (source === 'empty' || source === 'unreadable') {
    return <main className="mx-auto max-w-7xl space-y-4">
      <h1 className="text-3xl font-semibold tracking-tight">Saved Form Catalog</h1>
      <p role="status">{source === 'empty'
        ? <>No snapshot has been saved for this user and database. Use <code>form_eval.saveCatalog</code> in the Kernel to save one.</>
        : 'The saved snapshot is unavailable. Check the Kernel connection and the catalog file.'}</p>
      <Link href="/catalog" className={action}>Return to live catalog</Link>
    </main>;
  }
  const live = source === 'live';
  const partial = datasetSource === 'unavailable' || datasetSource === 'unconfigured';
  const matches = entries.filter(row => searchText(row, purposes).includes(query.trim().toLowerCase()));
  const visible = matches.filter(row => filter === 'All' || group(row) === filter);
  const current = visible.find(row => entryKey(row) === selected) ?? visible[0];
  return <main className="mx-auto max-w-7xl space-y-6">
    <header className="flex flex-wrap items-center justify-between gap-4">
      <div>
        <p className={clsx(eyebrow, 'text-blue-700')}>FormServer</p>
        <h1 className="mt-1 text-3xl font-semibold tracking-tight text-slate-950">Form Catalog</h1>
      </div>
      <div className="flex items-center gap-4">
        <span className="flex items-center gap-2 text-sm text-slate-600">
          <span className={clsx('size-2 rounded-full', live ? 'bg-teal-500' : 'bg-amber-500')} />
          {live ? 'Kernel connected' : recorded ? 'Recorded Shell' : 'Saved snapshot'}
        </span>
        {!recorded && <Link prefetch={false} href={live ? '/catalog?view=saved' : '/catalog'} className={action}>
          {live ? 'Last snapshot' : 'Live catalog'}
        </Link>}
        <button type="button" onClick={() => window.location.reload()} className="flex items-center gap-2 rounded-lg border border-slate-200 px-3 py-2 text-sm hover:bg-slate-50">
          <ArrowPathIcon className="size-4" />Refresh
        </button>
      </div>
    </header>
    {props.source === 'saved' && <p role="status" className="rounded-lg bg-blue-50 p-4 text-sm text-blue-950">
      Saved <time dateTime={props.savedAt}>{props.savedAt}</time> for {props.username} · {props.databaseId}.
      {' '}All entries describe that moment. Check the live catalog for current availability.
    </p>}
    {partial && <p role="status" className="rounded-lg bg-amber-50 p-4 text-sm text-amber-950">
      {datasetSource === 'unavailable' ? 'Collections could not read the Dataset catalog.' : 'Dataset discovery is unavailable for this scope.'}
      {' '}Resource counts exclude Datasets.
    </p>}
    {recorded && <p role="status" className="rounded-lg bg-amber-50 p-4 text-sm text-amber-950">
      {source === 'offline' ? 'Start the local Workbench to connect to FormServer.' : 'The live Form Catalog is unavailable.'}
      {' '}Only recorded Shell operations are shown. Frame schemas, defaults and session resources require a live connection.
    </p>}
    <div className="space-y-4">
      <div className="relative">
        <MagnifyingGlassIcon className="absolute left-4 top-3 size-5 text-slate-500" />
        <input type="search" aria-label="Search Form Catalog" placeholder="Search names, operators, settings and columns"
          className="w-full rounded-xl border-slate-300 py-2.5 pl-12 pr-10 text-sm focus:ring-blue-600 sm:text-base"
          value={query} onChange={event => { setQuery(event.target.value); select(''); }} />
        {query && <button type="button" aria-label="Clear search" onClick={() => setQuery('')} className="absolute right-3 top-3 text-slate-600"><XMarkIcon className="size-5" /></button>}
      </div>
      <div role="group" aria-label="Filter catalog" className="flex flex-wrap gap-2">
        {groups.map(label => {
          if (recorded && (label === 'Frame Components' || label === 'Resources')) return null;
          const count = label === 'All' ? matches.length : matches.filter(row => group(row) === label).length;
          return <button type="button" key={label} aria-pressed={label === filter}
            onClick={() => { setFilter(label); select(''); }}
            className={clsx('rounded-lg px-3 py-2 text-sm font-medium', label === filter ? 'bg-blue-700 text-white' : 'bg-slate-100 text-slate-700 hover:bg-slate-200')}>
            {label} <span className="ml-1 tabular-nums opacity-80">{count}</span>
          </button>;
        })}
      </div>
    </div>
    {current ? <div className="grid items-start gap-5 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.05fr)]">
      <div className="min-w-0 overflow-hidden rounded-xl border border-slate-200">
        <div className="flex justify-between bg-slate-50 px-4 py-3">
          <h2 className={clsx(eyebrow, 'text-slate-600')}>Entries</h2>
          <span aria-live="polite" className="text-xs text-slate-500">{visible.length} of {entries.length}</span>
        </div>
        <div key={filter + query} className="max-h-56 divide-y divide-slate-100 overflow-y-auto lg:max-h-[60vh]">
          {visible.map(row => {
            const [Icon, color] = badges[group(row)];
            const active = current === row;
            return <button key={entryKey(row)} type="button" onClick={() => select(entryKey(row))} aria-pressed={active}
              className={clsx('flex w-full items-center gap-3 border-l-[3px] p-3 text-left focus-visible:outline-offset-[-3px]',
                active ? 'border-l-blue-600 bg-blue-50' : 'border-l-transparent hover:bg-slate-50')}>
              <span className={clsx('rounded-lg p-2', color)}><Icon className="size-5" /></span>
              <span className="min-w-0 flex-1"><span className="block text-sm font-semibold text-slate-900 [overflow-wrap:anywhere]">{row.name}</span>
                <span className="block text-xs text-slate-600">{category(row)}</span></span>
              <ChevronRightIcon className={clsx('size-4 shrink-0', active ? 'text-blue-700' : 'text-slate-400')} />
            </button>;
          })}
        </div>
      </div>
      <Definition key={entryKey(current)} row={current} purposes={purposes} source={source} datasetSource={datasetSource} />
    </div> : <div className="rounded-xl border border-slate-200 p-8 text-sm text-slate-700">
      <p>{filter === 'Resources' && !query && !partial ? 'No graphs, Datasets, training recipes or trained Models in this scope.' : 'No matching catalog entries.'}</p>
      <button type="button" className={clsx(action, 'mt-3')} onClick={() => { setFilter('All'); setQuery(''); }}>Clear filters</button>
    </div>}
    <footer className="flex flex-wrap gap-5 border-t border-slate-200 pt-4">
      <Link href="/forms" className={action}>Inspect Form returns <ArrowUpRightIcon className="size-4" /></Link>
      <Link href="/jobs" className={action}>View jobs <ArrowUpRightIcon className="size-4" /></Link>
    </footer>
  </main>;
}
