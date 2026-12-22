import { cn } from '@sdk/ui/lib/utils';
import type { CatalogEntry } from '@/schema/form-catalog';
import type { Catalog } from '@/model/form-catalog';
import { badges, category, datasetStatus, eyebrow, group } from './entries';

export function Definition({ row, purposes, source, datasetSource }: Pick<Catalog, 'purposes' | 'source' | 'datasetSource'> & { row: CatalogEntry }) {
  const [Icon] = badges[group(row)];
  return <section aria-label="Selected definition" className="min-w-0 self-start overflow-hidden rounded-xl border border-slate-200">
    <div className="bg-slate-900 p-5 text-white sm:p-6">
      <div className={cn(eyebrow, 'flex items-center gap-2 text-teal-200')}>
        <Icon className="size-5" />{category(row)}
      </div>
      <h2 className="mt-3 text-2xl font-semibold tracking-tight [overflow-wrap:anywhere]">{row.name}</h2>
      {row.type === 'operation' && <p className="mt-2 text-sm leading-6 text-slate-300">{purposes[row.name]}</p>}
      {row.type === 'component' && <p className="mt-2 text-sm text-slate-300">Object Frame schemas declared by the Component driver</p>}
    </div>
    <div className="space-y-5 p-5 text-sm text-slate-700 sm:p-6">
      {row.type === 'operation' && <>
        <div>
          <p className={cn(eyebrow, 'text-slate-500')}>Form operator</p>
          <code className="mt-2 block font-semibold text-slate-950 [overflow-wrap:anywhere]">{row.operator}</code>
        </div>
        <div className="flex flex-wrap items-center gap-2">
          <span className={cn(eyebrow, 'mr-1 text-slate-500')}>Modes</span>
          {row.modes.map(mode => <code key={mode} className="rounded bg-slate-100 px-2 py-1 text-xs">{mode}</code>)}
        </div>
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
