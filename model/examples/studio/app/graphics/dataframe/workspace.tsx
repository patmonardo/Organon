'use client';

import { useEffect, useMemo, useState } from 'react';
import Link from 'next/link';
import { z } from 'zod';
import { ArrowPathIcon, CodeBracketIcon, PlayIcon } from '@heroicons/react/24/outline';
import { schemaOf, type Cell, type Program, type Result } from '@sdk/sdsl/dataframe';
import { initialScript, parseScript } from '@sdk/sdsl/dataframe/script';
import type { DataFrameModel } from '@/model/dataframe';
import { FrameInspector } from './frame';

const scriptKey = 'studio.dataframe.script';
const tab = 'border-b-2 border-transparent py-3 text-sm font-medium text-slate-600 aria-pressed:border-blue-600 aria-pressed:text-blue-700';
const label = 'text-xs font-semibold uppercase tracking-wider text-slate-500';
const card = 'min-w-0 overflow-hidden rounded-xl border border-slate-200 bg-white';
const code = 'max-h-96 overflow-auto rounded-lg bg-slate-950 p-4 font-mono text-xs leading-5 text-slate-100';

function message(error: unknown) {
  if (error instanceof z.ZodError) {
    const { path, message } = error.issues[0];
    return [path.join('.'), message].filter(Boolean).join(' · ');
  }
  if (error && typeof error === 'object' && 'message' in error) return String(error.message);
  return String(error);
}

function preview({ columns }: Program) {
  const rows: Record<string, Cell>[] = columns[0].values.map((_, i) =>
    Object.fromEntries(columns.map(c => [c.name, c.values[i]])));
  return {
    rows,
    columns: columns.map(({ name, dtype, values }) => ({
      name, dtype, distinct: new Set<Cell>(values).size, nulls: values.filter(v => v === null).length,
    })),
  };
}

function Plans({ result }: { result: Result }) {
  return <div className="space-y-3">
    <p className={label}>Authored</p><pre className={code}>{result.plan.authored}</pre>
    <p className={label}>Optimized</p><pre className={code}>{result.plan.optimized}</pre>
  </div>;
}

export function Workspace({ model }: { model: DataFrameModel }) {
  const [script, setScript] = useState(initialScript);
  const [storageUnavailable, setStorageUnavailable] = useState(false);
  const [view, setView] = useState<'Input' | 'Schema' | 'Result' | 'Plan'>('Input');
  const [json, setJson] = useState(false);
  const [busy, setBusy] = useState(false);
  const [result, setResult] = useState<Result>();
  const [error, setError] = useState('');
  useEffect(() => {
    try {
      const saved = sessionStorage.getItem(scriptKey);
      if (saved !== null) setScript(saved);
    } catch {
      setStorageUnavailable(true);
    }
  }, []);

  const draft = useMemo(() => {
    try {
      const program = parseScript(script);
      return { program, input: preview(program), schema: schemaOf(program) };
    } catch (error) { return { error: message(error) }; }
  }, [script]);

  function edit(value: string) {
    setScript(value);
    // Save the source immediately, including incomplete edits before navigation.
    try {
      if (value === initialScript) sessionStorage.removeItem(scriptKey);
      else sessionStorage.setItem(scriptKey, value);
      setStorageUnavailable(false);
    } catch {
      setStorageUnavailable(true);
    }
    setError('');
    setResult(undefined);
    if (view !== 'Schema') setView('Input');
  }

  async function collect() {
    if (!draft.program || busy) return;
    setBusy(true);
    setResult(undefined);
    setView('Input');
    setError('');
    try {
      const reply = await model.collect(draft.program);
      if (!reply.ok) setError(message(reply.error));
      else { setResult(reply.output); setView('Result'); }
    } catch (error) { setError(message(error)); }
    finally { setBusy(false); }
  }

  return <div className="space-y-4">
    <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl bg-slate-950 px-4 py-3 text-white">
      <div className="flex items-center gap-3">
        <CodeBracketIcon className="size-5 text-teal-300" />
        <div>
          <h2 className="text-sm font-semibold">DF · TypeScript</h2>
          <p className="text-xs text-slate-300" role="status">{busy ? 'Awaiting Kernel · check Logic Monitor if paused'
            : result ? 'Collected · ' + model.transport : 'Kernel · ' + model.transport}</p>
        </div>
      </div>
      <div className="flex items-center gap-4">
        <Link href="/generator?operation=dataframe.collect" prefetch={false} className="text-xs text-teal-200 hover:underline">View API</Link>
        <button onClick={collect} disabled={!draft.program || busy}
          className="inline-flex items-center gap-2 rounded-lg bg-blue-600 px-4 py-2 text-sm font-semibold hover:bg-blue-500 disabled:opacity-50">
          <PlayIcon className="size-4" />{busy ? 'Collecting…' : 'Collect'}
        </button>
      </div>
    </div>
    <div className="grid min-w-0 items-start gap-4 @4xl/studio:grid-cols-[minmax(0,1.1fr)_minmax(0,1fr)]">
      <section className={card} aria-label="DataFrame authoring">
        <div className="flex items-center gap-5 border-b border-slate-200 px-4">
          <button className={tab} aria-pressed={!json} onClick={() => setJson(false)}>Script</button>
          <button className={tab} aria-pressed={json} disabled={!draft.program} onClick={() => setJson(true)}>TSJSON</button>
          <button disabled={busy || script === initialScript} className="ml-auto flex items-center gap-1 text-xs text-blue-700 disabled:text-slate-400"
            onClick={() => { setJson(false); edit(initialScript); }}><ArrowPathIcon className="size-3.5" />Reset</button>
        </div>
        {json ? <pre className="h-80 overflow-auto bg-slate-950 p-4 font-mono text-xs leading-5 text-slate-100">{JSON.stringify(draft.program, null, 2)}</pre>
          : <textarea aria-label="DataFrame script" value={script} readOnly={busy} spellCheck={false} wrap="off"
              className="block h-80 w-full resize-y border-0 bg-slate-950 p-4 font-mono text-sm leading-6 text-slate-100 focus:ring-inset"
              onChange={event => edit(event.target.value)}
              onKeyDown={event => {
                if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
                  event.preventDefault();
                  void collect();
                }
              }} />}
        <div className="flex flex-wrap items-center justify-between gap-2 px-4 py-3 text-xs text-slate-500">
          <span className={draft.program ? 'text-teal-800' : 'text-rose-700'}>{draft.program
            ? 'Valid · ' + draft.program.steps.length + (draft.program.steps.length === 1 ? ' step' : ' steps')
            : 'Invalid program'}</span>
          <span>Ctrl / ⌘ + Enter to collect</span>
        </div>
        {storageUnavailable && <p role="status" className="px-4 pb-3 text-xs text-amber-800">
          Browser storage unavailable. Copy your script before leaving this page.
        </p>}
      </section>
      <section className={card} aria-label="DataFrame inspection">
        <div className="flex gap-4 border-b border-slate-200 px-4">
          {(['Input', 'Schema', 'Result', 'Plan'] as const).map(name =>
            <button key={name} aria-pressed={view === name} disabled={!result && (name === 'Result' || name === 'Plan')}
              className={tab + ' disabled:text-slate-400'} onClick={() => setView(name)}>{name}</button>)}
        </div>
        <div className="space-y-4 p-4">
          {(draft.error || error) && <p role="alert" className="break-words rounded-lg bg-rose-50 p-3 text-sm text-rose-800">{draft.error || error}</p>}
          {view === 'Input' && draft.input && <FrameInspector key={script} frame={draft.input} title="Input DataFrame" />}
          {view === 'Result' && result && <FrameInspector frame={result} title="Collected DataFrame" />}
          {view === 'Plan' && result && <Plans result={result} />}
          {view === 'Schema' && draft.schema && <>
            <h3 className={label}>{result ? 'Verified output schema' : 'Projected output schema'}</h3>
            <dl className="divide-y divide-slate-100">{draft.schema.map(f =>
              <div className="flex justify-between gap-2 py-2 font-mono text-sm" key={f.name}>
                <dt className="break-all">{f.name}</dt><dd className="text-blue-700">{f.dtype}</dd>
              </div>)}</dl>
          </>}
        </div>
      </section>
    </div>
    <details className="rounded-lg border border-slate-200 p-4 text-sm text-slate-600">
      <summary className="cursor-pointer font-medium text-slate-900">DF language reference</summary>
      <div className="mt-3 space-y-2 leading-6">
        <p>Declare an inline table with <code>tbl_def</code> and equal-length <code>i64</code>, <code>f64</code>, <code>str</code> or <code>bool</code> columns. Values may include <code>null</code>.</p>
        <p>Use <code>filter</code> and <code>select</code> with <code>col("name")</code>. Compare with <code>eq, ne, gt, ge, lt, le</code> or calculate with <code>add, sub, mul, div</code>. Use <code>alias</code> to name an output column.</p>
        <p>The editor accepts DF calls and const declarations. The last statement supplies the result. Numeric calculations produce f64. Limits are 1,000 input rows, 32 columns and 16 steps.</p>
      </div>
    </details>
  </div>;
}
