'use client';

import { useState } from 'react';
import type { AlgorithmsData } from '@/model/algorithms';
import { field, Operations, primary, secondary, useOperation } from '../operations';

export type AlgorithmsInput = AlgorithmsData & typeof import('@/(controller)/algorithms/actions');

const methods = [
  { id: 'pageRank', component: 'pagerank', label: 'PageRank', purpose: 'Which nodes receive links from other highly ranked nodes?' },
  { id: 'degreeCentrality', component: 'degree_centrality', label: 'Degree', purpose: 'How many links touch each node in the chosen direction?' },
  { id: 'wcc', component: 'wcc', label: 'WCC', purpose: 'Which nodes remain connected if you ignore edge direction?' },
] as const;
type Answer = Awaited<ReturnType<AlgorithmsInput[typeof methods[number]['id']]>>;
type Output = Extract<Answer, { ok: true }>['output'];

function Scores({ output, nodes }: { output: Output; nodes: number[] }) {
  const result = output.result;
  const values = 'scores' in result ? result.scores : 'centralities' in result ? result.centralities : result.components;
  const max = Math.max(...values, Number.EPSILON);
  const label = 'scores' in result ? 'PageRank' : 'centralities' in result ? 'Degree' : 'Component ID';
  return <>
    {'didConverge' in result && <p className={result.didConverge ? 'text-teal-800' : 'text-amber-800'}>
      {result.didConverge ? 'Converged' : 'Convergence not reached'} after {result.ranIterations} iterations
    </p>}
    {'componentCount' in result && <p>{result.componentCount} weakly connected {result.componentCount === 1 ? 'component' : 'components'}</p>}
    <div className="max-h-80 overflow-auto">
      <table className="w-full text-right tabular-nums">
        <thead><tr><th className="text-left">Node ID</th><th colSpan={2}>{label}</th></tr></thead>
        <tbody>{nodes.map((id, i) => <tr className="border-t border-slate-100" key={id}>
          <th scope="row" className="py-2 text-left font-mono font-normal">{id}</th>
          <td className="w-1/2 px-2">{!('components' in result) && <div className="h-2 rounded-full bg-slate-100">
            <div className="h-full rounded-full bg-blue-600" style={{ width: (values[i] / max * 100) + '%' }} />
          </div>}</td>
          <td title={String(values[i])}>{'scores' in result ? values[i].toFixed(6) : values[i]}</td>
        </tr>)}</tbody>
      </table>
    </div>
  </>;
}

export default function Algorithms({ model }: { model: AlgorithmsInput; route: string }) {
  const state = useOperation<Answer>();
  const { graph, reset, response, run } = state;
  const [method, choose] = useState(methods.find(m => m.component === model.initial) ?? methods[0]);
  const [iterations, setIterations] = useState('20');
  const [damping, setDamping] = useState('0.85');
  const [orientation, direct] = useState<'natural' | 'reverse' | 'undirected'>('natural');
  const rank = { graph, maxIterations: Number(iterations), dampingFactor: Number(damping) };
  const degree = { graph, orientation };
  const request = method.id === 'pageRank' ? rank : method.id === 'degreeCentrality' ? degree : { graph };
  return <Operations title="Algorithms" description="Run one algorithm on a GraphFrame and compare the results by original node ID."
    state={state} component={method.component} operations={['algorithms.' + method.id]} request={request}
    controls={<form className="space-y-4" onChange={reset} onSubmit={event => {
      event.preventDefault();
      run(() => method.id === 'pageRank' ? model.pageRank(rank)
        : method.id === 'degreeCentrality' ? model.degreeCentrality(degree) : model.wcc({ graph }));
    }}>
      <div className="flex flex-wrap gap-2">{methods.map(item =>
        <button key={item.id} type="button" className={secondary} aria-pressed={item === method}
          onClick={() => { choose(item); reset(); }}>{item.label}</button>)}</div>
      <p className="text-slate-600">{method.purpose}</p>
      {method.id === 'pageRank' && <div className="grid grid-cols-2 gap-3">
        <label>Max iterations<input className={field} type="number" min={1} max={1000} required
          value={iterations} onChange={e => setIterations(e.target.value)} /></label>
        <label>Damping factor<input className={field} type="number" step="any" min={0} max={1} required
          value={damping} onChange={e => {
            const value = e.target.valueAsNumber;
            e.target.setCustomValidity(value <= 0 || value >= 1 ? 'Choose a value greater than 0 and less than 1.' : '');
            setDamping(e.target.value);
          }} /></label>
      </div>}
      {method.id === 'degreeCentrality' && <label className="block">Direction
        <select value={orientation} className={field} onChange={e => direct(e.target.value as typeof orientation)}>
          <option value="natural">Outgoing</option><option value="reverse">Incoming</option><option value="undirected">Undirected</option>
        </select>
      </label>}
      <button className={primary}>Run {method.label}</button>
    </form>}>
    {response && <Scores output={response.output} nodes={graph.snapshot.nodes} />}
  </Operations>;
}
