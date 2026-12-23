'use client';

import Link from 'next/link';
import { useState } from 'react';
import { ClipboardDocumentIcon, PlayIcon } from '@heroicons/react/24/outline';
import type { AutomationModel } from '@/controller/automation';
import type { Plan, Task } from '../../../automation';
import { H1 } from '@/runtime/ui';
import { FrameInspector } from '../dataframe/frame';
import { preview } from '../dataframe/workspace';
import { field, GraphSource, Json, message, primary, secondary, useGraphSource } from '../operations';

type Report = Extract<Awaited<ReturnType<AutomationModel['run']>>, { ok: true }>;
const card = 'min-w-0 space-y-4 rounded-xl border border-slate-200 bg-white p-5';
const link = 'font-medium text-blue-700 hover:underline';
const label = 'text-xs font-semibold uppercase tracking-wider text-slate-500';

function Code({ title, text }: { title: string; text: string }) {
  const [feedback, setFeedback] = useState('');
  return <details>
    <summary className={'cursor-pointer ' + link}>{title}</summary>
    <div className="mt-2 rounded-lg bg-slate-950 p-3 text-slate-100">
      <button className="mb-2 flex items-center gap-2 text-xs text-teal-200" onClick={async () => {
        try { await navigator.clipboard.writeText(text); setFeedback('Copied'); }
        catch { setFeedback('Select the text to copy it manually.'); }
      }}><ClipboardDocumentIcon className="size-4" />{feedback || 'Copy code'}</button>
      <pre className="max-h-64 overflow-auto text-xs leading-5">{text}</pre>
    </div>
  </details>;
}

function Workflow({ plan }: { plan: Plan }) {
  const [degree, evidence] = plan.steps;
  const end = plan.task.direction === 'incoming' ? 'target' : 'source';
  const descriptions = [
    'Use ' + degree.orientation + ' orientation to measure ' + plan.task.direction + ' degree.',
    plan.reason,
    'Studio compares the two counts by node ID, then compiles the rows as a typed DataFrame. Isolated nodes stay in the table.',
  ];
  const request = JSON.stringify(plan.task, null, 2);
  return <>
    <ol aria-label="Generated steps" className="space-y-4">
      {plan.steps.map(({ method }, index) => <li key={method} className="flex gap-3">
        <span className="flex size-7 shrink-0 items-center justify-center rounded-full bg-blue-50 font-semibold text-blue-800">{index + 1}</span>
        <div className="min-w-0 space-y-1 pt-1">
          <Link className={link + ' break-all font-mono'} href={'/generator?operation=' + method}>{method}</Link>
          <p className="leading-5 text-slate-600">{descriptions[index]}</p>
          {index === 0 && <Link className={link + ' text-xs'} href="/shell?component=degree_centrality">Shell · algo.degree_centrality</Link>}
          {index === 1 && <code className="block rounded bg-slate-50 px-2 py-1 text-xs leading-5">
            {evidence.method === 'analytics.query' ? evidence.query : 'Count each ' + end + ' · ' + evidence.field}
          </code>}
        </div>
      </li>)}
    </ol>
    <Json title="Plan · TSJSON" value={plan} />
    <Code title="TypeScript · repeat this task" text={'const plan = await api.generator.automation(' + request + ');\nconst report = await api.automation.run(plan);'} />
  </>;
}

function Comparison({ result }: { result: Report }) {
  const { differences, frame, degreeSource, evidenceSource } = result;
  return <section aria-label="Comparison" className={card}>
    <div role="status" className={differences ? 'font-semibold text-amber-800' : 'font-semibold text-teal-800'}>
      {differences ? differences + (differences === 1 ? ' node differs' : ' nodes differ') : 'Counts agree for every node'}
    </div>
    <p className="text-xs text-slate-600">Degree · {degreeSource.port} ({degreeSource.mode}) · Observations · {evidenceSource.port} ({evidenceSource.mode})</p>
    <FrameInspector title="Degree check" frame={preview(frame)} />
    <Code title="DF script for DataFrame" text={result.script} />
    <p>Copy the script to <Link className={link} href="/dataframe">DataFrame</Link> to refine the design.</p>
    <Json title="Run report" value={result} />
  </section>;
}

export default function Automation({ model }: { model: AutomationModel; route: string }) {
  const [direction, setDirection] = useState(model.initial.task.direction);
  const [evidence, setEvidence] = useState(model.initial.task.evidence);
  const [plan, setPlan] = useState<Plan | undefined>(model.initial);
  const [result, setResult] = useState<Report>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  function reset() {
    setPlan(undefined);
    setResult(undefined);
    setError('');
  }
  const source = useGraphSource(reset);
  async function submit() {
    setBusy(true);
    setError('');
    setResult(undefined);
    try {
      if (!plan) {
        const generated = await model.generate({ graph: source.graph, direction, evidence });
        if (!generated.ok) throw generated.error;
        setPlan(generated.plan);
      } else {
        const answer = await model.run(plan);
        if (!answer.ok) {
          setError(('method' in answer ? answer.method + ' · ' : '') + message(answer.error));
          return;
        }
        setResult(answer);
      }
    } catch (cause) { setError(message(cause)); }
    finally { setBusy(false); }
  }
  return <main className="mx-auto w-full min-w-0 max-w-6xl space-y-5 pb-16 text-sm text-slate-900">
    <header className="space-y-2">
      <p className="text-xs font-semibold uppercase tracking-widest text-blue-700">Operations · Automation</p>
      <H1 className="text-3xl font-semibold md:text-3xl">Automation Generator</H1>
      <p className="text-slate-600">Does the degree of each node agree with the links in your design? Review the generated workflow before running it.</p>
    </header>
    <div className="grid items-start gap-5 @3xl/studio:grid-cols-[minmax(16rem,2fr)_minmax(0,3fr)]">
      <div className="min-w-0 space-y-5">
        <fieldset className={card} disabled={busy}>
          <h2 className={label}>Task · Check degree</h2>
          <div className="flex flex-wrap gap-2">
            {(['incoming', 'outgoing'] as const).map(value =>
              <button className={secondary} key={value} aria-pressed={value === direction}
                onClick={() => { setDirection(value); reset(); }}>{value === 'incoming' ? 'Incoming' : 'Outgoing'}</button>)}
          </div>
          <label className="block">Evidence source
            <select className={field} value={evidence} onChange={e => { setEvidence(e.target.value as Task['evidence']); reset(); }}>
              <option value="auto">Let Generator choose</option>
              <option value="relationships">Full GraphFrame stream</option>
            </select>
          </label>
        </fieldset>
        <GraphSource state={source} busy={busy} />
      </div>
      <div className="min-w-0 space-y-5">
        <section className={card}>
          <div className="flex flex-wrap items-center justify-between gap-2">
            <h2 className={label}>Workflow</h2>
            <Link className={link + ' font-mono text-xs'} href="/generator?operation=generator.automation">generator.automation</Link>
          </div>
          {plan ? <Workflow plan={plan} /> : <p className="text-slate-600">Generate a new plan for the current task. This step makes no Kernel calls.</p>}
          <div className="flex flex-wrap items-center gap-3 border-t border-slate-100 pt-4">
            <button className={primary + ' inline-flex items-center gap-2'} disabled={busy || !!source.graphError} onClick={submit}>
              {plan && <PlayIcon className="size-4" />}
              {busy ? (plan ? 'Running…' : 'Generating…') : plan ? 'Run workflow' : 'Generate plan'}
            </button>
            {plan && <Link className={link + ' font-mono text-xs'} href="/generator?operation=automation.run">automation.run</Link>}
          </div>
          {error && <p role="alert" className="whitespace-pre-wrap text-rose-800 [overflow-wrap:anywhere]">{error}</p>}
        </section>
        {result && <Comparison result={result} />}
      </div>
    </div>
  </main>;
}
