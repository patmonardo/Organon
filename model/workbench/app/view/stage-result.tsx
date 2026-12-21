import type { SmlReceipt } from '@organon/model/sdsl/analytics-sml';

export function StageResult({ stage, projection }: {
  stage: SmlReceipt; projection?: { column: string; values: string[] };
}) {
  const { order, admitted, refusals, columns, truncated } = stage.result;
  const rows = projection?.values ?? columns[0].values;
  return <section className="min-w-0 space-y-3 border-t border-slate-200 p-5 text-sm">
    <div className="flex flex-wrap items-center justify-between gap-2">
      <h3 className="font-semibold">MetaFrame · {stage.rowCount} rows</h3>
      <span className="rounded-full bg-teal-50 px-3 py-1 text-xs font-medium text-teal-800">
        {admitted.length} of {order.length} Features admitted
      </span>
    </div>
    {stage.result.links.length > 0 && <p className="text-xs leading-5 text-slate-600">
      <strong>Provider → reader</strong> · {stage.result.links.map(edge => edge.provider + ' → ' + edge.feature).join(' · ')}
    </p>}
    <ol className="space-y-2">
      {order.map(name => {
        const refusal = refusals.find(r => r.feature === name);
        return <li key={name} className={refusal ? 'rounded-lg bg-amber-50 p-3 text-amber-950' : 'px-3 py-1 text-teal-900'}>
          <code className="font-semibold">{name}</code> · {refusal?.reason ?? 'admitted'}
          {refusal && <p className="mt-1 text-xs leading-5">{refusal.ground}</p>}
        </li>;
      })}
    </ol>
    {truncated && <p>Showing the first {rows.length} rows. The Plan used all {stage.rowCount} matches.</p>}
    <div className="max-h-56 overflow-auto">
      <table className="w-full text-left font-mono text-xs">
        <caption className="sr-only">Live MetaFrame output</caption>
        <thead className="sticky top-0 bg-slate-100"><tr>
          {projection && <th className="px-3 py-2">{projection.column}</th>}
          {columns.map(c => <th className="px-3 py-2" key={c.name}>{c.name}</th>)}
        </tr></thead>
        <tbody>{rows.map((_, i) => <tr key={i} className="border-b border-slate-100">
          {projection && <td className="px-3 py-2">{projection.values[i]}</td>}
          {columns.map(c => <td className="px-3 py-2" key={c.name}>{c.values[i]}</td>)}
        </tr>)}</tbody>
      </table>
    </div>
  </section>;
}
