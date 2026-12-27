'use client';

import { useEffect, useMemo, useState, type ReactNode } from 'react';
import { z } from 'zod';
import { ArrowPathIcon, CodeBracketIcon, PlayIcon } from '@heroicons/react/24/outline';
import { Collect, schemaOf, type Cell, type Program, type Result } from '@sdk/sdsl/dataframe';
import { initialScript, parseScript } from '@sdk/sdsl/dataframe/script';
import type { DataFrameInput } from './index';
import { windowScript } from '@/data/dataframe/windows';
import { FrameInspector } from './frame';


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

export function preview({ columns }: Pick<Program, 'columns'>) {
  const rows: Record<string, Cell>[] = columns[0].values.map((_, i) =>
    Object.fromEntries(columns.map(c => [c.name, c.values[i]])));
  return inspectRows(columns.map(({ name, dtype }) => ({ name, dtype })), rows);
}

type Inspection = Omit<Result, 'plan'> & { plan: Result['plan'] | string[] };

// A typed row stream can use the DataFrame inspector without inventing a
// Polars optimizer plan. Derive the profile from the verified Kernel rows.
export function inspectRows(schema: readonly Pick<Result['columns'][number], 'name' | 'dtype'>[],
  rows: Result['rows'], plan: string[] = []): Inspection {
  const columns = schema.map(field => {
    const values = rows.map(row => row[field.name]);
    return { ...field, distinct: new Set(values).size, nulls: values.filter(v => v === null).length };
  });
  return { columns, rows, plan };
}

function Plans({ result }: { result: Inspection }) {
  if (Array.isArray(result.plan)) return <div className="space-y-3">
    <p className={label}>Collection steps</p>
    <ol className="list-decimal space-y-2 pl-5 text-sm marker:text-blue-700">
      {result.plan.map((step, i) => <li key={i} className="break-words pl-1">{step}</li>)}
    </ol>
  </div>;
  return <div className="space-y-3">
    <p className={label}>Authored</p><pre className={code}>{result.plan.authored}</pre>
    <p className={label}>Optimized</p><pre className={code}>{result.plan.optimized}</pre>
  </div>;
}

function compile(script: string) {
  const program = parseScript(script);
  const summary = program.steps.map(step => step.op).join(' → ') || 'Source table';
  return { program, schema: schemaOf(program), summary };
}

export function Workspace({ model, example }: { model: DataFrameInput; example: DataFrameInput['example'] }) {
  const basic = example === 'basic';
  return <FrameWorkspace operation={Collect.call.shape.op.value} name="DataFrame" language="DF" model={model}
    engine="Polars" planLabel="Query plan" describe
    example={basic ? initialScript : windowScript(model.studies.windows, example)}
    draftId={basic ? undefined : example}
    compile={compile} table={result => result}
    input={program => <FrameInspector frame={preview(program)} title="Input DataFrame" describe />}>
    <details className="rounded-lg border border-slate-200 p-4 text-sm text-slate-600">
      <summary className="cursor-pointer font-medium text-slate-900">DF language reference</summary>
      <div className="mt-3 space-y-2 leading-6">
        <p>Write a query with the TypeScript DF functions. <strong>Collect</strong> runs it in Polars.
          Open <strong>Query plan</strong> to compare the authored and optimized plans.</p>
        <p>Declare an inline table with <code>tbl_def</code> and equal-length <code>i64</code>, <code>f64</code>, <code>str</code> or <code>bool</code> columns. Values may include <code>null</code>.</p>
        <p>Use <code>filter</code> and <code>select</code> with <code>col("name")</code>. Compare with <code>eq, ne, gt, ge, lt, le</code> or calculate with <code>add, sub, mul, div</code>. Use <code>alias</code> to name an output column.</p>
        <p>In <code>select</code>, use <code>.mean().over("run")</code> or <code>.count().over("run")</code> for a numeric mean or a non-null count per run. <code>.shift(1).over("run", "tick")</code> finds the preceding value by ascending tick within each run. All three keep the input row order.</p>
        <p>The editor accepts DF calls and const declarations. The last statement supplies the result. Arithmetic produces f64. Limits are 1,000 input rows, 32 columns and 16 steps. Each example keeps its own draft in this tab.</p>
      </div>
    </details>
  </FrameWorkspace>;
}

export type ScriptEditor = { script: string; busy: boolean; apply: (script: string) => void };

type WorkspaceProps<P, R> = {
  operation: string;
  name: string;
  language: string;
  example: string;
  draftId?: string;
  model: {
    transport: string;
    collect: (program: P) => Promise<{ ok: true; output: R } | { ok: false; error: unknown }>;
  };
  compile: (script: string) => {
    program: P; schema: { name: string; dtype: string }[]; summary: string; notation?: string;
  };
  overview?: (program: P | undefined, result: R | undefined, editor: ScriptEditor) => ReactNode;
  pending?: boolean;
  actions?: (disabled: boolean) => ReactNode;
  engine?: string;
  planLabel?: string;
  describe?: boolean;
  input: (program: P) => ReactNode;
  table: (result: R, program: P) => Inspection;
  report?: (program: P, result: R) => ReactNode;
  trace?: (program: P, result: R, row: number) => ReactNode;
  children: ReactNode;
};

export function FrameWorkspace<P extends object, R extends object>({ operation, name, language, example, draftId, model, compile, overview, pending, actions, engine, planLabel, describe, input, table, report, trace, children }: WorkspaceProps<P, R>) {
  const scriptKey = 'studio.' + name.toLowerCase() + '.script' + (draftId ? '.' + draftId : '');
  const editorHeight = example.split('\n').length > 14 ? 'h-80 @4xl/studio:h-[35rem]' : 'h-80';
  const [script, setScript] = useState(example);
  const [storageUnavailable, setStorageUnavailable] = useState(false);
  const [view, setView] = useState<'Input' | 'Schema' | 'Result' | 'Plan'>('Input');
  const [source, setSource] = useState<'Script' | 'TSJSON' | 'GQL'>('Script');
  const [busy, setBusy] = useState(false);
  const [result, setResult] = useState<R>();
  const [error, setError] = useState('');
  useEffect(() => {
    try {
      const saved = sessionStorage.getItem(scriptKey);
      if (saved !== null) setScript(saved);
    } catch {
      setStorageUnavailable(true);
    }
  }, [scriptKey]);

  const draft = useMemo<Partial<ReturnType<typeof compile>> & { error?: string }>(() => {
    try {
      return compile(script);
    } catch (error) { return { error: message(error) }; }
  }, [compile, script]);

  function edit(value: string) {
    setScript(value);
    // Save the source immediately, including incomplete edits before navigation.
    try {
      if (value === example) sessionStorage.removeItem(scriptKey);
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
    if (!draft.program || busy || pending) return;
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

  const program = draft.program;
  const status = result ? 'Collected' : engine ?? 'Kernel';
  return <div className="space-y-4">
    <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl bg-slate-950 px-4 py-3 text-white">
      <div className="flex items-center gap-3">
        <CodeBracketIcon className="size-5 text-teal-300" />
        <div>
          <h2 className="text-sm font-semibold">{language} · TypeScript</h2>
          <p className="text-xs text-slate-300" role="status">{busy ? 'Awaiting Kernel · check Monitor if paused'
            : status + ' · ' + model.transport}</p>
        </div>
      </div>
      <div className="flex flex-wrap items-center gap-3">
        {actions?.(busy || !!pending)}
        <button onClick={collect} disabled={!draft.program || busy || pending}
          className="inline-flex items-center gap-2 rounded-lg bg-blue-600 px-4 py-2 text-sm font-semibold hover:bg-blue-500 disabled:opacity-50">
          <PlayIcon className="size-4" />{busy ? 'Collecting…' : 'Collect'}
        </button>
      </div>
    </div>
    <div className="grid min-w-0 items-start gap-4 @4xl/studio:grid-cols-[minmax(0,1.1fr)_minmax(0,1fr)]">
      <section className={card} aria-label={name + ' authoring'}>
        <div className="flex flex-wrap items-center gap-x-4 border-b border-slate-200 px-4">
          <button className={tab} aria-pressed={source === 'Script'} onClick={() => setSource('Script')}>Script</button>
          <button className={tab} aria-pressed={source === 'TSJSON'} disabled={!draft.program} onClick={() => setSource('TSJSON')}>TSJSON</button>
          {draft.notation && <button className={tab} aria-pressed={source === 'GQL'} onClick={() => setSource('GQL')}>GQL</button>}
          <button disabled={busy || pending || script === example} className="ml-auto flex items-center gap-1 text-xs text-blue-700 disabled:text-slate-400"
            onClick={() => { setSource('Script'); edit(example); }}><ArrowPathIcon className="size-3.5" />Reset</button>
        </div>
        {source !== 'Script' ? <pre className={editorHeight + ' overflow-auto bg-slate-950 p-4 font-mono text-xs leading-5 text-slate-100'}>{source === 'GQL' ? draft.notation : JSON.stringify(draft.program, null, 2)}</pre>
          : <textarea aria-label={name + ' script'} value={script} readOnly={busy || pending} spellCheck={false} wrap="off"
              className={editorHeight + ' block w-full resize-y border-0 bg-slate-950 p-4 font-mono text-sm leading-6 text-slate-100 focus:ring-inset'}
              onChange={event => edit(event.target.value)}
              onKeyDown={event => {
                if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
                  event.preventDefault();
                  void collect();
                }
              }} />}
        <div className="flex flex-wrap items-center justify-between gap-2 px-4 py-3 text-xs text-slate-500">
          <span className={draft.program ? 'text-teal-800' : 'text-rose-700'}>{draft.program
            ? 'Valid · ' + draft.summary
            : 'Invalid program'}</span>
          {source === 'TSJSON' ? <code>collections · {operation}</code> : <span>Ctrl / ⌘ + Enter to collect</span>}
        </div>
        {storageUnavailable && <p role="status" className="px-4 pb-3 text-xs text-amber-800">
          Browser storage unavailable. Copy your script before leaving this page.
        </p>}
      </section>
      <section className={card} aria-label={name + ' inspection'}>
        <div className="flex gap-4 border-b border-slate-200 px-4">
          {(['Input', 'Schema', 'Result', 'Plan'] as const).map(name =>
            <button key={name} aria-pressed={view === name} disabled={!result && (name === 'Result' || name === 'Plan')}
              className={tab + ' disabled:text-slate-400'} onClick={() => setView(name)}>{name === 'Plan' && planLabel ? planLabel : name}</button>)}
        </div>
        <div className="space-y-4 p-4">
          {(draft.error || error) && <p role="alert" className="break-words rounded-lg bg-rose-50 p-3 text-sm text-rose-800">{draft.error || error}</p>}
          {view === 'Input' && draft.program && <div key={script}>{input(draft.program)}</div>}
          {view === 'Result' && result && program && report?.(program, result)}
          {view === 'Result' && result && program && <FrameInspector frame={table(result, program)} title={'Collected ' + name} describe={describe}
            trace={trace ? row => trace(program, result, row) : undefined} />}
          {view === 'Plan' && result && program && <Plans result={table(result, program)} />}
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
    {overview?.(program, result, { script, busy, apply: edit })}
    {children}
  </div>;
}
