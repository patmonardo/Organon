'use client';

import { useState } from 'react';
import Link from 'next/link';
import clsx from 'clsx';
import {
  ArrowPathIcon, ArrowUpIcon, ArrowDownIcon, CodeBracketIcon, PlayIcon, PlusIcon, XMarkIcon,
} from '@heroicons/react/24/outline';
import { contextFromFactTrace } from '@organon/model/sdsl/fact-trace';
import { runAlgorithm } from '@controller/algorithms';
import { compileRequest, examples, requestSchema, sampleName, type Algorithm, type Catalog, type Step, type WorkResult } from '@data/schema/algorithms';
import { referrals } from '@data/referrals';
import recording from '@data/algorithm-examples.json';
import { AlgorithmResults, GraphHeader } from './algorithm-results';
import { IrInspector, type IrSection } from './ir-inspector';

const recorded = examples.parse(recording);
const sample = { name: sampleName, nodeCount: referrals.nodes.length, relationshipCount: referrals.relationships.length };
const exampleAlgorithms: Algorithm[] = [
  { name: 'pagerank', modes: ['stream', 'stats', 'mutate'] },
  { name: 'wcc', modes: ['stream', 'stats'] },
];
const defaults: Record<string, object> = {
  pagerank: { maxIterations: 50 }, bfs: { sourceNode: 0 }, dfs: { sourceNode: 0 },
  dijkstra: { sourceNode: 0, targetNodes: [2] },
};
const labels: Record<string, string> = {
  pagerank: 'PageRank', wcc: 'Weakly connected components', scc: 'Strongly connected components',
  bfs: 'Breadth-first search', dfs: 'Depth-first search', astar: 'A*', fastrp: 'FastRP', hits: 'HITS',
};
const field = 'w-full rounded-lg border-slate-300 bg-white px-3 py-2 text-sm text-slate-900 disabled:bg-slate-50';
const button = 'flex items-center justify-center gap-2 rounded-lg bg-blue-700 px-4 py-2.5 text-sm font-semibold text-white hover:bg-blue-800 disabled:opacity-60';

function makeStep(algorithm: Algorithm, mode = algorithm.modes.find(m => m !== 'mutate') ?? algorithm.modes[0]): Step {
  const config = { ...defaults[algorithm.name], ...(mode === 'mutate' ? { mutateProperty: 'rank' } : {}) };
  return { name: algorithm.name, mode, settings: JSON.stringify(config, null, 2) };
}

function changeMode(step: Step, mode: Step['mode']): Step {
  if (step.mode === 'mutate' || mode === 'mutate') {
    try {
      const config = JSON.parse(step.settings);
      if (config && typeof config === 'object' && !Array.isArray(config)) {
        if (mode === 'mutate') config.mutateProperty ??= step.name === 'pagerank' ? 'rank' : step.name;
        else delete config.mutateProperty;
        return { ...step, mode, settings: JSON.stringify(config, null, 2) };
      }
    } catch {
      // Keep unfinished JSON so the user can continue editing.
    }
  }
  return { ...step, mode };
}

function PipelineEditor({ steps, options, change, pipeline }: {
  steps: Step[]; options: Algorithm[]; change: (steps: Step[]) => void; pipeline: boolean;
}) {
  const remaining = options.filter(a => !steps.some(s => s.name === a.name));
  const spare = remaining.find(a => a.name === 'degree_centrality') ?? remaining[0];
  function move(i: number, delta: number) {
    const next = [...steps];
    [next[i], next[i+delta]] = [next[i+delta], next[i]];
    change(next);
  }
  return <>
    {steps.map((step, index) => {
      const number = index + 1;
      const current = options.find(a => a.name === step.name)!;
      const update = (next: Step) => change(steps.map((s,i) => i === index ? next : s));
      return <div key={step.name} className="space-y-3 border-t border-slate-200 pt-4">
        {pipeline && <div className="flex items-center gap-2 text-slate-600">
          <span className="mr-auto text-xs font-semibold uppercase tracking-wider">Step {number}</span>
          {([-1,1] as const).map(delta => {
            const Icon = delta < 0 ? ArrowUpIcon : ArrowDownIcon;
            return <button type="button" key={delta} aria-label={`Move step ${number} ${delta < 0 ? 'up' : 'down'}`}
              className="rounded p-1 hover:bg-blue-50 disabled:opacity-30" disabled={!steps[index+delta]}
              onClick={() => move(index, delta)}><Icon className="size-4" /></button>;
          })}
          <button type="button" aria-label={'Remove step ' + number} disabled={steps.length === 1}
            className="rounded p-1 hover:bg-red-50 disabled:opacity-30" onClick={() => change(steps.filter(s => s !== step))}>
            <XMarkIcon className="size-4" />
          </button>
        </div>}
        <label className="block text-sm font-medium">Algorithm
          <select aria-label={pipeline ? 'Algorithm ' + number : 'Algorithm'} className={field+' mt-1.5'} value={step.name} onChange={e => update(makeStep(options.find(a => a.name === e.target.value)!))}>
            {options.map(a => <option key={a.name} value={a.name}
              disabled={a !== current && steps.some(s => s.name === a.name)}>
              {labels[a.name] ?? a.name.replaceAll('_',' ')}
            </option>)}
          </select>
        </label>
        <label className="block text-sm font-medium">Mode
          <select aria-label={pipeline ? 'Mode ' + number : 'Mode'} value={step.mode} className={field+' mt-1.5'} onChange={e => {
            const mode = e.target.value as Step['mode'];
            update(changeMode(step, mode));
          }}>
            {current.modes.filter(mode => pipeline || mode !== 'mutate').map(mode => <option key={mode}>{mode}</option>)}
          </select>
        </label>
        <label className="block text-sm font-medium">Settings <span className="font-normal text-slate-500">· JSON</span>
          <textarea aria-label={pipeline ? 'Settings ' + number : 'Settings'} className={field+' mt-1.5 font-mono text-xs leading-5'} rows={step.settings === '{}' ? 2 : 4}
            spellCheck={false} value={step.settings} onChange={e => update({ ...step, settings: e.target.value })} />
        </label>
        {step.mode === 'mutate' && <p className="text-xs text-slate-600">Set mutateProperty for the pipeline’s working graph. No graph is published.</p>}
      </div>;
    })}
    {pipeline && spare && steps.length < 8 && <button type="button" onClick={() => change([...steps, makeStep(spare)])}
      className="flex items-center gap-1 text-sm font-medium text-blue-700"><PlusIcon className="size-4" />Add step</button>}
  </>;
}

export function AlgorithmsView({ catalog, unavailable, initialPipeline }: {
  catalog?: Catalog; unavailable?: boolean; initialPipeline?: Step[];
}) {
  const options = catalog?.algorithms ?? exampleAlgorithms;
  const rank = options.find(a => a.name === 'pagerank') ?? options[0];
  const next = options.find(a => a.name === 'wcc' && a !== rank) ?? options.find(a => a !== rank);
  const supported = initialPipeline?.every(step => options.some(a => a.name === step.name && a.modes.includes(step.mode)));
  const [pipeline, setPipeline] = useState(!!supported);
  const [directSteps, setDirectSteps] = useState(() => [makeStep(rank)]);
  const [pipelineSteps, setPipelineSteps] = useState(() => supported && initialPipeline ? initialPipeline : [
    makeStep(rank, rank.modes.includes('mutate') ? 'mutate' : undefined),
    ...(next ? [makeStep(next)] : []),
  ]);
  const [graph, setGraph] = useState<string | null>(null);
  const [result, setResult] = useState<WorkResult>();
  const [error, setError] = useState('');
  const [pending, setPending] = useState(false);
  const [agent, setAgent] = useState(false);
  const steps = pipeline ? pipelineSteps : directSteps;
  const selected = catalog?.graphs.find(g => g.name === graph) ?? sample;
  const output: WorkResult | undefined = catalog ? result : pipeline
    ? { kind: 'evaluate', preview: recorded.preview, pipeline: recorded.pipeline }
    : { kind: 'direct', direct: recorded.direct };
  const action = !pipeline ? 'direct' : result?.kind === 'preview' ? 'evaluate' : 'preview';
  const trace = output ? [{
    kind: 'algorithm.' + output.kind, payload: { graph: selected, steps, output },
  }] : [];
  const sections: IrSection[] = [];
  if (catalog) {
    // Use the server's pure compiler, without its session scope or any transport.
    try {
      const request = requestSchema.parse({ graph, action, steps });
      sections.push({ label: 'Next request', description: 'Compiled locally before the server adds its session. Inspecting this sends nothing.',
        value: compileRequest(request, catalog) });
    } catch (error) {
      sections.push({ label: 'Draft', description: 'The current settings cannot be compiled.',
        value: { steps, error: error instanceof Error ? error.message : 'Invalid request' } });
    }
  }
  if (output && output.kind !== 'direct') {
    sections.push({ label: 'AppFrame', description: 'Kernel preview with the GDSL component order and dependencies.',
      value: output.preview });
  }
  const formIr = output?.kind === 'evaluate' ? output.pipeline.ir : undefined;
  if (formIr && Object.keys(formIr).length) {
    sections.push({ label: 'Form IR', description: 'FormServer contract, linker and operation evidence from this evaluation.',
      value: formIr });
  }
  if (output) {
    sections.push({ label: 'Fact trace', description: 'The result and settings projected into the Agent context.', value: trace });
  }
  function clear() { setResult(undefined); setError(''); setAgent(false); }
  async function run() {
    setPending(true);
    clear();
    try {
      const response = await runAlgorithm({ graph, action, steps });
      if ('error' in response) setError(response.error);
      else setResult(response.result);
    } catch {
      setError('The Dashboard lost the response. Check Jobs before running again.');
    } finally { setPending(false); }
  }

  return <main className="mx-auto max-w-6xl space-y-5 [overflow-wrap:anywhere]">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">Algorithms</h1>
        <p className="mt-1 text-sm text-slate-600">Run a graph algorithm or build a pipeline.</p>
      </div>
      <div className="flex flex-wrap items-center gap-3 text-sm">
        <Link className="text-blue-700 hover:underline" href={'/doctrine/shell?component=' + steps[0].name}>Shell manual</Link>
        <span className={clsx('rounded-full px-3 py-1 text-xs font-medium', catalog ? 'bg-teal-50 text-teal-800' : 'bg-slate-100')}>
          {catalog ? 'Live · ' + options.length + ' algorithms' : 'Recorded example'}
        </span>
        <button type="button" className="flex items-center gap-1 text-blue-700" disabled={pending}
          onClick={() => window.location.reload()}><ArrowPathIcon className="size-4" />Refresh</button>
      </div>
    </header>
    {initialPipeline && !supported && <p role="alert" className="text-sm text-amber-800">
      The current catalog cannot run the referral pipeline. Choose an available algorithm below.
    </p>}
    {!catalog && <p className="rounded-lg border border-blue-100 bg-blue-50 px-4 py-3 text-sm text-blue-950">
      {unavailable ? 'Application Server unavailable. Check its port and token, then refresh.' :
        <>For live runs, start the Dashboard from the workspace root with <code>pnpm --filter dashboard-v4 workbench</code>.</>}
    </p>}
    <div className="grid items-start gap-5 lg:grid-cols-[minmax(19rem,2fr)_minmax(0,3fr)]">
      <section aria-label="Configure run" className="space-y-4 rounded-xl border border-slate-200 p-5">
        <div className="flex rounded-lg bg-slate-100 p-1">
          {['Direct Compute','Pipeline'].map((name,i) => <button key={name} type="button"
            disabled={pending} aria-pressed={pipeline === !!i} onClick={() => {
              if (pipeline !== !!i) { setPipeline(!!i); clear(); }
            }} className={clsx('flex-1 rounded-md px-1 py-2 text-sm font-semibold',
              pipeline === !!i ? 'bg-white text-blue-700 shadow-sm' : 'text-slate-600')}>{name}</button>)}
        </div>
        <fieldset className="min-w-0 space-y-4" disabled={!catalog || pending}>
          <label className="block text-sm font-medium">Graph
            <select aria-label="Graph" className={field+' mt-1.5'} value={graph ?? ''} onChange={e => { setGraph(e.target.value || null); clear(); }}>
              <option value="">Contact referrals · Sample</option>
              {catalog?.graphs.map(g => <option value={g.name} key={g.name}>{g.name}</option>)}
            </select>
          </label>
          <PipelineEditor steps={steps} options={options} pipeline={pipeline} change={updated => {
            (pipeline ? setPipelineSteps : setDirectSteps)(updated);
            clear();
          }} />
          {catalog && <button className={button+' w-full'} type="button" onClick={run}>
            <PlayIcon className="size-4" />{pending ? 'Working…' : action === 'direct' ? 'Run algorithm' :
              action === 'preview' ? 'Preview pipeline' : 'Run pipeline'}
          </button>}
        </fieldset>
      </section>
      <section aria-label="Output" className="min-w-0 overflow-hidden rounded-xl border border-slate-200">
        <GraphHeader graph={selected} sample={graph === null} />
        <div aria-live="polite" className="p-5">
          {error && <p role="alert" className="rounded-lg bg-amber-50 p-3 text-sm text-amber-950">{error}</p>}
          {!output && !error && <div className="space-y-2 py-3">
            <h3 className="font-semibold">{pending ? 'Waiting for the Kernel…' : pipeline ? 'Pipeline preview' : 'Direct Compute'}</h3>
            <p className="text-sm text-slate-600">{pipeline ?
              'Check the compiled components and their dependencies before submitting a job to TaskDaemon.' :
              'Stream and stats run directly against the selected graph. Results appear here without creating a job.'}</p>
          </div>}
          {output && <AlgorithmResults result={output} sample={graph === null} recorded={!catalog} />}
        </div>
        {output && <div className="border-t border-slate-200 p-4">
          <button type="button" aria-expanded={agent} onClick={() => setAgent(!agent)}
            className="flex items-center gap-2 text-sm font-medium text-blue-700"><CodeBracketIcon className="size-4" />Agent context</button>
          {agent && <pre className="mt-3 max-h-96 overflow-auto rounded-lg bg-slate-950 p-4 text-xs text-white">
            {JSON.stringify({ source: catalog ? 'live' : 'example', context: contextFromFactTrace(trace) }, null, 2)}
          </pre>}
        </div>}
      </section>
    </div>
    <IrInspector title={pipeline ? 'Pipeline IR' : 'Direct Compute IR'}
      source={(catalog ? 'Live workbench' : 'Recorded example') + ' · ' + selected.name} sections={sections} />
  </main>;
}
