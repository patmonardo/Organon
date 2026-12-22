import clsx from 'clsx';
import { ArrowRightIcon, CheckCircleIcon, ExclamationTriangleIcon } from '@heroicons/react/24/outline';

const hint = 'text-sm leading-6 text-slate-600';
const action = 'inline-flex items-center gap-1.5 text-sm font-medium text-blue-700 hover:underline';

type Row = { cells: string[]; sources: number[] };
type Table = { columns: [string, string][]; rows: Row[] };

function Appearance({ title, table, selected, select, returned }: {
  title: string; table: Table; selected: number; select: (i: number) => void; returned?: boolean;
}) {
  return <div className="min-w-0">
    <h3 className="flex items-center justify-between gap-1 text-sm font-semibold">{title}
      <span className="text-xs font-normal text-slate-500">{table.rows.length} {table.rows.length === 1 ? 'row' : 'rows'}</span>
    </h3>
    <div className="mt-3 overflow-x-auto rounded-lg border border-slate-200">
      <table aria-label={title} className="w-full whitespace-nowrap text-left font-mono text-xs sm:text-sm">
        <thead className="bg-slate-50"><tr>{table.columns.map(([name, type]) =>
          <th scope="col" key={name} className="px-1.5 py-2 font-medium @5xl/studio:px-3">{name}
            <span className="block font-sans text-[0.7rem] font-normal text-slate-600">{type}</span>
          </th>)}</tr></thead>
        <tbody>{table.rows.map(({ cells, sources }, i) => {
          const active = sources.includes(selected);
          const next = sources[(sources.indexOf(selected) + 1) % sources.length];
          return <tr key={i} onClick={() => select(next)}
            className={clsx('h-11 cursor-pointer border-t border-slate-200 hover:underline',
            active && (returned ? 'bg-teal-50 text-teal-900' : 'bg-blue-50 text-blue-900'))}>
            {cells.map((text, j) => <td key={j} className="px-1.5 @5xl/studio:px-3">
              {j ? text : <button type="button" aria-pressed={active} aria-label={title + ' row ' + (i + 1) + ', ' + text}
                className="min-h-10 text-left font-semibold underline decoration-dotted underline-offset-4">{text}</button>}
            </td>)}
          </tr>;
        })}</tbody>
      </table>
    </div>
  </div>;
}

// Each curve joins an actual source row to the row that retains its evidence.
function Threads({ rows, selected }: { rows: Row[]; selected: number }) {
  return <div aria-hidden className="flex justify-center @3xl/studio:block @3xl/studio:pt-[86px]">
    <ArrowRightIcon className="size-5 rotate-90 text-blue-600 @3xl/studio:hidden" />
    <svg className="hidden w-full overflow-visible @3xl/studio:block" height={44 * rows.length}>
      {rows.flatMap(({ sources }, j) => sources.map(i => {
        const start = i * 44 + 22;
        const end = j * 44 + 22;
        return <g key={i} fill="none" stroke={i === selected ? '#2563eb' : '#94a3b8'} strokeWidth={i === selected ? 2 : 1.25}>
          <path d={`M0 ${start} C40 ${start} 40 ${end} 80 ${end}`} />
          <circle cx="3" cy={start} r="3" fill="white" />
          <circle cx="77" cy={end} r="3" fill="white" />
        </g>;
      }))}
    </svg>
  </div>;
}

export function Return({ input, output, selected, select, refusal, repair, suggestion, sentence, ground, path }: {
  input: Table; output: Table; selected: number; select: (i: number) => void;
  refusal: string | null; repair: () => void; suggestion: string;
  sentence: string; ground: string; path: string;
}) {
  return <section className="rounded-xl border border-slate-200 p-4 sm:p-6" aria-label="Return to BaseFrame">
    <div className="flex flex-wrap items-center justify-between gap-2">
      <h2 className="text-lg font-semibold">Return to BaseFrame</h2>
      <div role="status" className={clsx('flex items-center gap-1.5 text-sm font-medium', refusal ? 'text-amber-800' : 'text-teal-800')}>
        {refusal ? <><ExclamationTriangleIcon className="size-5" />Return refused</>
          : <><CheckCircleIcon className="size-5" />Typed realized set</>}
      </div>
    </div>
    <p className={hint}>{refusal ? 'Inspect the rows behind the refusal.' : 'Select a row on either side to follow its evidence.'}</p>
    <div className="my-5 grid gap-y-3 @3xl/studio:grid-cols-[1fr_80px_1fr]">
      <Appearance title="Given Node" table={input} selected={selected} select={select} />
      {refusal ? <>
        <div className="grid place-items-center text-amber-700"><ExclamationTriangleIcon className="size-6" /></div>
        <div className="rounded-lg border border-amber-200 bg-amber-50 p-4 text-sm text-amber-950">
          <h3 className="font-semibold">No new Node</h3>
          <p className="my-2 leading-6">{refusal}</p>
          <button type="button" className={action} onClick={repair}>{suggestion}<ArrowRightIcon className="size-4" /></button>
        </div>
      </> : <>
        <Threads rows={output.rows} selected={selected} />
        <Appearance title="Returned Node" table={output} selected={selected} select={select} returned />
      </>}
    </div>
    <div className="rounded-lg bg-slate-50 p-4 text-sm leading-6" aria-live="polite">
      <h3 className="font-semibold">{sentence}</h3>
      <p className="text-slate-600">{ground}</p>
      <p className="mt-2 font-mono text-xs leading-5 text-blue-800">{path}</p>
    </div>
  </section>;
}
