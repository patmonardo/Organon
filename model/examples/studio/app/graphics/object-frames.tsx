import type { FrameComponent } from '@organon/logic/dist/schema/oculus.js';

export function ObjectFrames({ row }: { row: FrameComponent }) {
  return <>
    <h3 className="font-semibold text-slate-950">Object Frames · {row.tables.length}</h3>
    <div className="divide-y divide-slate-200">
      {row.tables.map((table, index) => <details key={table.name} open={index === 0} className="py-3 first:pt-0">
        <summary className="cursor-pointer break-words font-mono text-slate-900">{table.name}
          <span className="ml-2 font-sans text-xs text-slate-500">{[table.optional && 'optional', table.open && 'open schema',
            table.columns.length + (table.columns.length === 1 ? ' declared column' : ' declared columns')].filter(Boolean).join(' · ')}</span>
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
  </>;
}
