import { useState } from 'react';
import Link from 'next/link';
import clsx from 'clsx';
import {
  ArrowPathIcon, ArrowRightIcon, CodeBracketIcon, PlayIcon,
} from '@heroicons/react/24/outline';
import { contextFromFactTrace } from '@organon/model/sdsl/fact-trace';
import { runAlgorithm } from '@controller/algorithms';
import { compileRequest, examples, requestSchema, sampleName, type Algorithm, type Catalog, type Step, type WorkResult } from '@data/schema/algorithms';
import { referrals } from '@data/referrals';
import recording from '@data/algorithm-examples.json';
import { AlgorithmResults, GraphHeader } from './algorithm-results';
import { IrInspector, type IrSection } from './ir-inspector';

const field = 'w-full rounded-lg border-slate-300 bg-white px-3 py-2 text-sm text-slate-900 disabled:bg-slate-50';
const button = 'flex items-center justify-center gap-2 rounded-lg bg-blue-700 px-4 py-2.5 text-sm font-semibold text-white hover:bg-blue-800 disabled:opacity-60';

const recorded = examples.parse(recording);
const sample = { name: sampleName, nodeCount: referrals.nodes.length, relationshipCount: referrals.relationships.length };
export const exampleAlgorithms: Algorithm[] = [
  { name: 'pagerank', modes: ['stream', 'stats', 'mutate'] },
  { name: 'wcc', modes: ['stream', 'stats'] },
];

export type CatalogProps = {
  catalog?: Catalog;
  unavailable?: boolean;
  purposes?: Record<string, string>;
  help?: React.ReactNode;
};

export type EditorProps = {
  steps: Step[];
  options: Algorithm[];
  change: (steps: Step[]) => void;
  disabled: boolean;
  purposes?: Record<string, string>;
};

export function AlgorithmRun({ catalog, unavailable, purposes, help, options, application, initialSteps, editor: Editor, warning }: CatalogProps & {
  application: 'algorithms' | 'form_eval';
  options: Algorithm[];
  initialSteps: Step[];
  editor: React.ComponentType<EditorProps>;
  warning?: string;
}) {
  const pipeline = application === 'form_eval';
  const [steps, setSteps] = useState(initialSteps);
  const [graph, setGraph] = useState<string | null>(null);
  const [result, setResult] = useState<WorkResult>();
  const [error, setError] = useState('');
  const [pending, setPending] = useState(false);
  const [agent, setAgent] = useState(false);
  const selected = catalog?.graphs.find(g => g.name === graph) ?? sample;
  const output: WorkResult | undefined = catalog ? result : pipeline
    ? { kind: 'evaluate', preview: recorded.preview, pipeline: recorded.pipeline }
    : { kind: 'direct', direct: recorded.direct };
  const action = !pipeline ? 'direct' : result?.kind === 'preview' ? 'evaluate' : 'preview';
  const trace = output ? [{
    kind: 'algorithm.' + output.kind, payload: { application, graph: selected, steps, output },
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
      setError(action === 'evaluate'
        ? 'The Dashboard lost the response. Check Jobs before running again.'
        : 'The Dashboard lost the response. Check the Application Server.');
    } finally { setPending(false); }
  }

  return <main className="mx-auto max-w-6xl space-y-5 [overflow-wrap:anywhere]">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">{pipeline ? 'Automation' : 'Algorithms'}</h1>
        <p className="mt-1 text-sm text-slate-600">{pipeline
          ? 'Compose algorithm calls in a Form. Preview the plan, then submit one job.'
          : 'Run one algorithm on a graph and inspect the result here.'}</p>
      </div>
      <div className="flex flex-wrap items-center gap-3 text-sm">
        {help}
        <Link className="flex items-center gap-1 font-medium text-blue-700 hover:underline" href={pipeline ? '/algorithms' : '/automation'}>
          {pipeline ? 'Direct Compute in Algorithms' : 'Build a pipeline in Automation'} <ArrowRightIcon className="size-4" />
        </Link>
        <span className={clsx('rounded-full px-3 py-1 text-xs font-medium', catalog ? 'bg-teal-50 text-teal-800' : 'bg-slate-100')}>
          {catalog ? 'Live · ' + options.length + ' algorithms' : 'Recorded example'}
        </span>
        <button type="button" className="flex items-center gap-1 text-blue-700" disabled={pending}
          onClick={() => window.location.reload()}><ArrowPathIcon className="size-4" />Refresh</button>
      </div>
    </header>
    {warning && <p role="alert" className="text-sm text-amber-800">{warning}</p>}
    {!catalog && <p className="rounded-lg border border-blue-100 bg-blue-50 px-4 py-3 text-sm text-blue-950">
      {unavailable ? 'Application Server unavailable. Check its port and token, then refresh.' :
        <>For live runs, start the Dashboard from the workspace root with <code>pnpm --filter dashboard-v4 workbench</code>.</>}
    </p>}
    <div className="grid items-start gap-5 lg:grid-cols-[minmax(19rem,2fr)_minmax(0,3fr)]">
      <section aria-label="Configure run" className="space-y-4 rounded-xl border border-slate-200 p-5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h2 className="font-semibold">{pipeline ? 'Form program' : 'Direct Compute'}</h2>
          <code className="rounded-md bg-slate-100 px-2 py-1 text-xs text-slate-600">{application}</code>
        </div>
        <fieldset className="min-w-0 space-y-4" disabled={pending}>
          <label className="block text-sm font-medium">Graph
            <select aria-label="Graph" disabled={!catalog} className={field+' mt-1.5'} value={graph ?? ''} onChange={e => { setGraph(e.target.value || null); clear(); }}>
              <option value="">Contact referrals · Sample</option>
              {catalog?.graphs.map(g => <option value={g.name} key={g.name}>{g.name}</option>)}
            </select>
          </label>
          <Editor disabled={!catalog || pending} steps={steps} options={options} purposes={purposes} change={next => { setSteps(next); clear(); }} />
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
            <h3 className="font-semibold">{pending ? 'Waiting for the Kernel…' : pipeline ? 'Pipeline preview' : 'Algorithm result'}</h3>
            <p className="text-sm text-slate-600">{pipeline ?
              'Preview to see which steps depend on each other. Running the Form returns a job receipt for the working graph.' :
              'The Algorithms application returns results directly. No job is created.'}</p>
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
