import { Fragment, useState } from 'react';
import { conditionText, pathsForRow, type Comparison, type Path, type Program, type Result } from '@sdk/sdsl/baseframe';

export function Walk({ program, ids }: { program: Program; ids?: Record<string, string> }) {
  const { path } = program;
  const long = ids && Object.values(ids).some(id => id.length > 18);
  function value(operand: Comparison['right']) {
    if (!ids || operand === null || typeof operand !== 'object') return JSON.stringify(operand);
    const columns = path.links.some(h => h.variable === operand.variable) ? program.links : program.nodes;
    const index = columns.find(c => c.name === 'id')!.values.findIndex(id => id === ids[operand.variable]);
    return JSON.stringify(columns.find(c => c.name === operand.property)!.values[index]);
  }
  function vertex({ variable, label, identity, properties }: Path['start']) {
    return <div className="grid shrink-0 justify-items-center gap-1">
      <span className="rounded-full border border-blue-200 bg-blue-50 px-3 py-1.5 font-mono font-semibold text-blue-900">
        {variable}{label && ':' + label}
      </span>
      {!long && (ids || identity) && <span className="font-mono text-slate-700">{ids?.[variable] ?? identity}</span>}
      {properties?.map(({ name, value }) => <span key={name} className="max-w-48 break-words font-mono text-teal-800">
        {name} = {JSON.stringify(value)}
      </span>)}
    </div>;
  }
  return <div className="space-y-2" aria-live="polite">
    <h3 className="text-xs font-semibold uppercase tracking-wide text-slate-500">{ids ? 'Bound path' : 'Match pattern'}</h3>
    {path.where?.map((condition, i) => <div key={i} className="flex flex-wrap justify-between gap-1 rounded-lg bg-teal-50 px-3 py-2 font-mono text-xs text-teal-900 [overflow-wrap:anywhere]">
      <span>{i ? 'AND' : 'WHERE'} {conditionText(condition)}</span>
      {ids && <strong>{value(condition.left)} {condition.op} {value(condition.right)}</strong>}
    </div>)}
    {ids && program.returns.some(p => p.aggregate) && <dl className="space-y-1 rounded-lg bg-blue-50 px-3 py-2 text-xs text-blue-950">
      {program.returns.map(p => {
        const input = value(p);
        return <div key={p.alias} className="flex flex-wrap justify-between gap-1">
          <dt className="font-medium">{p.aggregate ? 'Count input' : 'Group key'} · {p.alias}</dt>
          <dd className="font-mono [overflow-wrap:anywhere]">{p.variable}.{p.property} = {input}
            {p.aggregate && (input === 'null' ? ' (skipped)' : ' (+1)')}</dd>
        </div>;
      })}
    </dl>}
    {Array.from({ length: Math.max(1, Math.ceil(path.links.length / 2)) }, (_, i) => i * 2).map(start =>
    <div key={start} className="flex items-start overflow-x-auto pb-1 text-xs">
      {vertex(start ? path.links[start - 1].target : path.start)}
      {path.links.slice(start, start + 2).map(({ variable, kind, target, direction }) =>
        <Fragment key={variable}>
          <div className="grid min-w-20 shrink-0 grow justify-items-center gap-1 font-mono text-teal-800">
            <span className="px-2">{variable}{kind && ':' + kind}</span>
            <span className="flex w-full items-center leading-3">
              {direction === 'incoming' && '◀'}<span className="h-px flex-1 bg-teal-700" />{direction === 'outgoing' && '▶'}
            </span>
            {ids && !long && <span>{ids[variable]}</span>}
          </div>
          {vertex(target)}
        </Fragment>)}
    </div>)}
    {long && <dl className="grid grid-cols-[auto_1fr] gap-x-3 gap-y-1 font-mono text-xs">
      {[path.start.variable, ...path.links.flatMap(link => [link.variable, link.target.variable])].map((variable, i) =>
        <Fragment key={i}>
          <dt className="font-semibold text-blue-900">{variable}</dt>
          <dd className="min-w-0 [overflow-wrap:anywhere]">{ids[variable]}</dd>
        </Fragment>)}
    </dl>}
  </div>;
}

export function PathTrace({ program, result, row }: { program: Program; result: Result; row: number }) {
  const paths = pathsForRow(result, row);
  const [index, select] = useState(0);
  return <div className="space-y-3">
    {Array.isArray(result.bindings[row]) && <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg bg-slate-50 px-3 py-2 text-sm">
      <span className="font-medium">{paths.length} contributing {paths.length === 1 ? 'path' : 'paths'}</span>
      {paths.length > 1 && <div role="group" aria-label="Contributing paths" className="flex flex-wrap gap-1">
        {paths.length <= 5 ? paths.map((_, i) => <button type="button" key={i} aria-pressed={i === index}
          onClick={() => select(i)} className="rounded-md border border-slate-200 bg-white px-3 py-1 text-xs font-medium aria-pressed:border-blue-700 aria-pressed:bg-blue-700 aria-pressed:text-white">
          Path {i + 1}
        </button>) : <select aria-label="Contributing path" value={index} onChange={event => select(Number(event.target.value))}
          className="rounded-md border-slate-300 py-1 text-sm">
          {paths.map((_, i) => <option value={i} key={i}>Path {i + 1}</option>)}
        </select>}
      </div>}
    </div>}
    <Walk program={program} ids={paths[index]} />
  </div>;
}
