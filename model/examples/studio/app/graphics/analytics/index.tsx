'use client';

import { useState } from 'react';
import type { Measurement } from '@sdk/sdsl/analytics-sml';
import { FrameInspector } from '../dataframe/frame';
import { inspectRows } from '../dataframe/workspace';
import { field, Operations, primary, secondary, useOperation } from '../operations';

type AnalyticsInput = typeof import('@/(controller)/analytics/actions');

const examples = [
  ['Link types', 'MATCH (a)-[e]->(b) RETURN e.kind'],
  ['Targets', 'MATCH (a)-->(b) RETURN b.id'],
  ['Sources', 'MATCH (a)-->(b) RETURN a.id'],
];
type Answer = Awaited<ReturnType<AnalyticsInput[keyof AnalyticsInput]>>;
type Evidence = Extract<Awaited<ReturnType<AnalyticsInput['query']>>, { ok: true }>['output'];

function Matches({ receipt, stage }: Evidence) {
  const { column, values, rowCount, truncated } = receipt.result;
  const columns = stage?.result.columns ?? [];
  const frame = inspectRows([{ name: column, dtype: 'str' },
    ...columns.map(({ name }) => ({ name, dtype: 'i64' as const }))],
  values.map((value, i) => Object.fromEntries([[column, value], ...columns.map(c => [c.name, c.values[i]])])));
  return <>
    <p className="font-medium text-teal-800">GQL admitted · {rowCount} {rowCount === 1 ? 'match' : 'matches'}</p>
    {stage && <div className="space-y-2 rounded-lg bg-slate-50 p-3">
      <h3 className="font-semibold">SML · Feature judgments</h3>
      {stage.result.admitted.map(name => <p key={name} className="text-teal-800">Admitted · {name}</p>)}
      {stage.result.refusals.map(r => <p key={r.feature} className="text-amber-900">
        Refused · {r.feature} · {r.reason}<span className="block text-xs">{r.ground}</span>
      </p>)}
    </div>}
    {truncated && <p>Showing the first {values.length} matches.</p>}
    <FrameInspector frame={frame} title={stage ? 'Matches and measurements' : 'Matches'} />
  </>;
}

export default function Analytics({ model }: { model: AnalyticsInput; route: string }) {
  const state = useOperation<Answer>();
  const { graph, response, run, reset } = state;
  const [query, edit] = useState(examples[0][1]);
  const [unit, measure] = useState<Measurement | ''>('both');
  const request = { graph, query, ...(unit && { unit }) };
  const output = response?.output;
  const preview = output && ('preview' in output ? output.preview : output);
  return <Operations title="Analytics" description="Match directed relationships with GQL. Use SML to test which measurements the MetaFrame admits."
    state={state} component="analytics.gql" operations={['analytics.preview', 'analytics.query']} request={request}
    controls={<>
      <div className="flex flex-wrap gap-2">{examples.map(([name, text]) =>
        <button key={name} className={secondary} aria-pressed={query === text}
          onClick={() => { edit(text); reset(); }}>{name}</button>)}</div>
      <label className="block">GQL query
        <textarea className={field + ' font-mono'} rows={3} spellCheck={false} maxLength={4096}
          value={query} onChange={e => { edit(e.target.value); reset(); }} />
      </label>
      <label className="block">SML measurement
        <select className={field} value={unit} onChange={e => { measure(e.target.value as typeof unit); reset(); }}>
          <option value="">None · GQL only</option><option value="both">Characters and bytes</option>
          <option value="characters">Characters</option><option value="bytes">Bytes</option>
        </select>
      </label>
      <div className="flex flex-wrap gap-2">
        <button className={secondary} disabled={!query.trim()} onClick={() => run(() => model.preview(request))}>Preview plan</button>
        <button className={primary} disabled={!query.trim()} onClick={() => run(() => model.query(request))}>Run query</button>
      </div>
    </>}>
    {preview && <div className="space-y-2">
      <h2 className="font-semibold">{output && 'receipt' in output ? 'Executed plan' : 'Prepared plan · no job started'}</h2>
      <code>{preview.task?.gdsl.components?.map(c => c.component).join(' → ')}</code>
    </div>}
    {output && 'receipt' in output && <Matches {...output} />}
  </Operations>;
}
