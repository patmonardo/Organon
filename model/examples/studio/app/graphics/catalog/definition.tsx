import Link from 'next/link';
import { componentLinks } from '@/data/frame-components';
import { Component } from '@sdk/sdsl/metaframe/schema';
import { objects } from '@/data/metaframe/components';
import { ObjectFrames } from '../object-frames';
import { cn } from '@sdk/graphics/lib/utils';
import type { CatalogEntry } from '@/schema/catalog';
import type { Catalog } from '@/model/catalog';
import { badges, category, datasetStatus, eyebrow, group } from './entries';

function FrameObject({ row }: { row: Extract<CatalogEntry, { type: 'component' }> }) {
  const part = componentLinks(row.frame).find(part => part.name === row.name);
  if (!part) return null;
  const open = <Link href={part.href} prefetch={false} className="font-medium text-blue-700 hover:underline">
    Open {row.frame}.{part.title} →
  </Link>;
  const component = Component.safeParse(row);
  if (!component.success) return open;
  const object = objects[component.data.name];
  return <section aria-label="MetaFrame Object" className="space-y-2 rounded-lg bg-slate-50 p-4 leading-6">
    <h3 className="font-semibold text-slate-950">Saved Oculus stage</h3>
    <p>{object.saved}</p>
    <h3 className="pt-1 font-semibold text-slate-950">Inline collection</h3>
    <p>{object.inline}</p>
    {open}
  </section>;
}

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
        {(source === 'live' || source === 'cli') && row.kind === 'algorithm' && !row.defaults &&
          <p>This algorithm needs settings before the Kernel can describe its configuration.</p>}
      </>}
      {row.type === 'component' && <>
        <FrameObject row={row} />
        <ObjectFrames row={row} />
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
        <summary className="cursor-pointer font-medium">{source === 'saved' ? 'Saved entry' : 'Catalog entry'} · JSON</summary>
        <pre className="mt-3 max-h-80 overflow-auto rounded-lg bg-slate-100 p-3 text-xs">{JSON.stringify(row, null, 2)}</pre>
      </details>
    </div>
  </section>;
}
