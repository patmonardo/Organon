import Link from 'next/link';
import { CheckCircleIcon, ShareIcon } from '@heroicons/react/24/outline';
import { names, links } from '@data/referrals';
import type { WorkResult } from '@data/schema/algorithms';

const points = [[208, 85], [350, 42], [350, 128], [66, 42], [66, 128]];

export function ReferralGraph() {
  return (
    <svg className="mx-auto max-h-52 w-full" viewBox="0 0 416 176" role="img"
      aria-label="Dara, Eli and Chen refer to Astra. Astra refers to Bea, and Bea refers to Chen.">
      {links.map(([a, b]) => {
        const [x, y] = points[a], [u, v] = points[b];
        const angle = Math.atan2(v - y, u - x) * 180 / Math.PI;
        const tip = Math.hypot(u - x, v - y) - 24;
        return <g key={a + '-' + b} transform={`translate(${x} ${y}) rotate(${angle})`}
          className={b === 0 ? 'text-amber-300' : 'text-sky-300'}>
          <line x1="23" x2={tip - 8} stroke="currentColor" strokeWidth="2" />
          <path transform={`translate(${tip} 0)`} d="M0 0 -11 -5 -9 0 -11 5Z" fill="currentColor" />
        </g>;
      })}
      {points.map(([x, y], i) => (
        <g key={i} transform={`translate(${x} ${y})`} textAnchor="middle"
          className={i === 0 ? 'text-amber-300' : 'text-sky-300'}>
          <circle r="22" stroke="currentColor" strokeOpacity=".35" fill="none" />
          <circle r="18" fill="currentColor" fillOpacity=".12" stroke="currentColor" strokeWidth="1.5" />
          <text y="5" fontSize="15" fontWeight="600" fill="currentColor">{i}</text>
          <text x={i ? i < 3 ? 28 : -28 : 0} y={i ? 5 : 41} fontSize="15" fill="#f8fafc"
            textAnchor={i ? i < 3 ? 'start' : 'end' : 'middle'}>{names[i]}</text>
        </g>
      ))}
    </svg>
  );
}

function Json({ value }: { value: unknown }) {
  return <pre className="max-h-80 overflow-auto rounded-lg bg-slate-950 p-4 text-xs leading-5 text-slate-100">
    {JSON.stringify(value, null, 2)}
  </pre>;
}

function DirectOutput({ direct, sample }: { direct: Extract<WorkResult, {kind:'direct'}>['direct']; sample: boolean }) {
  const result = direct.result as Record<string, unknown> | null;
  const vector = result?.scores ?? result?.centralities;
  const ranked = Array.isArray(vector) && vector.every(n => typeof n === 'number' && Number.isFinite(n)) ?
    vector.map((score: number, index) => ({ score, index })).sort((a,b) => b.score - a.score) : [];
  const maximum = Math.max(...ranked.slice(0, 10).map(item => Math.abs(item.score)), Number.EPSILON);
  const showScores = ranked.length > 0 && ranked[ranked.length - 1].score >= 0;
  return <>
    {showScores ? <>
      <div className="flex flex-wrap items-baseline justify-between gap-2">
        <h3 className="font-semibold">{direct.algorithm === 'pagerank' ? 'PageRank' : 'Node'} scores</h3>
        <span className="text-xs text-slate-600">{typeof result?.ranIterations === 'number'
          ? result.ranIterations + ' iterations · ' + (result.didConverge ? 'Converged' : 'Limit reached')
          : ranked.length + ' nodes'}</span>
      </div>
      {ranked.length > 10 && <p className="mt-1 text-xs text-slate-600">Top 10 of {ranked.length} nodes</p>}
      <ol className="mt-4 space-y-3 text-sm">
        {ranked.slice(0, 10).map(({score,index}) => (
          <li key={index} className="grid grid-cols-[4rem_1fr_auto] items-center gap-3">
            <span>{sample ? names[index] : 'ID ' + index}</span>
            <div aria-hidden="true" className="h-2 rounded-full bg-slate-100">
              <div style={{width: score / maximum * 100 + '%'}} className="h-full rounded-full bg-teal-600" />
            </div>
            <span className="font-mono text-xs">{score.toFixed(5)}</span>
          </li>
        ))}
      </ol>
    </> : <Json value={direct.result} />}
    <details className="mt-5 text-sm">
      <summary className="mb-2 cursor-pointer font-medium text-blue-700">Result and resolved settings</summary>
      <Json value={direct} />
    </details>
  </>;
}

export function AlgorithmResults({ result, sample, recorded }: {
  result: WorkResult; sample: boolean; recorded: boolean;
}) {
  if (result.kind === 'direct') return <DirectOutput direct={result.direct} sample={sample} />;
  const { preview } = result;
  const pipeline = result.kind === 'evaluate' ? result.pipeline : null;
  const task = preview.task!;
  return <>
    <div className="flex flex-wrap items-baseline justify-between gap-2">
      <h3 className="font-semibold">Compiled pipeline</h3>
      <span className="text-xs text-slate-600">{task.stages.length} stages · {task.gdsl.componentCount} components</span>
    </div>
    <ol className="mt-3 divide-y text-sm">
      {task.gdsl.components?.map(component => {
        const call = pipeline?.job.calls.find(c => c.index === component.index);
        return <li key={component.index} className="flex flex-wrap items-center justify-between gap-2 py-3">
          <div>
            <strong className="font-mono text-xs">{component.index + 1} · {component.component}</strong>
            <p className="mt-1 text-xs text-slate-500">{component.mode} · {component.requires.length ?
              'Requires step ' + component.requires.map(n => n+1).join(', ') : 'No dependencies'}</p>
          </div>
          {call && <span className="flex items-center gap-1 text-xs">
            {call.outcome === 'completed' && <CheckCircleIcon className="size-4 text-teal-700" />}
            {call.outcome} · {(call.duration.secs*1000 + call.duration.nanos/1e6).toFixed(2)} ms
          </span>}
          {call?.detail && <p className="w-full text-xs text-slate-600">{call.detail}</p>}
        </li>;
      })}
    </ol>
    {pipeline ? <div className="space-y-2 rounded-lg bg-slate-50 p-3 text-sm">
      <p>Job <strong>{pipeline.job.state}</strong> · Form <strong>{pipeline.report.terminalDisposition.replaceAll('_',' ')}</strong></p>
      <p className="break-all font-mono text-xs text-slate-600">{pipeline.job.jobId}</p>
      {pipeline.job.error && <p>{pipeline.job.error}</p>}
      {pipeline.report.returnJudgment?.satisfied === false && <p>{pipeline.report.returnJudgment.rationale}</p>}
      {!recorded && <Link href={{ pathname: '/jobs', query: { job: pipeline.job.jobId } }}
        className="inline-block text-blue-700 hover:underline">Inspect job in TaskDaemon →</Link>}
    </div> : <p className="text-sm text-slate-600">Preview only. No job submitted. The Kernel prepares the Form again at execution.</p>}
  </>;
}

export function GraphHeader({ graph, sample }: { graph: {name:string; nodeCount:number; relationshipCount:number}; sample:boolean }) {
  return <div className="border-b border-slate-200 bg-slate-900 bg-[radial-gradient(#ffffff1a_1px,transparent_1px)] bg-[size:12px_12px] p-5 text-white">
    <div className="flex flex-wrap items-center justify-between gap-2">
      <h2 className="flex min-w-0 items-center gap-2 font-semibold"><ShareIcon className="size-5 shrink-0 text-sky-300" />
        {sample ? 'Contact referrals' : graph.name}</h2>
      <span className="text-xs tabular-nums text-slate-300">{graph.nodeCount} nodes · {graph.relationshipCount} links</span>
    </div>
    {sample && <figure>
      <ReferralGraph />
      <figcaption className="text-center text-xs text-slate-300">
        <span className="text-amber-300">{links.filter(([, target]) => target === 0).length} referrals to {names[0]}</span>
        {' · '}Arrows point to the recipient.
      </figcaption>
    </figure>}
  </div>;
}
