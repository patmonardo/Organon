'use client';

import Link from 'next/link';
import { z } from 'zod';
import { useState, type ReactNode } from 'react';
import { initialScript, parseScript, type Program } from '@sdk/sdsl/graphframe';
import { H1 } from '@/runtime/ui';
import { exampleGraph, selectedGraph } from '../../operation-graph';
import { Topology } from './graphframe/topology';

export const field = 'mt-1.5 block w-full rounded-lg border-slate-300 text-sm text-slate-900';
export const primary = 'rounded-lg bg-blue-700 px-4 py-2 font-semibold text-white hover:bg-blue-800 disabled:opacity-50';
export const secondary = 'rounded-lg border border-slate-300 px-3 py-2 font-medium hover:bg-slate-50 aria-pressed:border-blue-600 aria-pressed:bg-blue-50 aria-pressed:text-blue-800';
const card = 'min-w-0 space-y-4 rounded-xl border border-slate-200 bg-white p-5';
const link = 'font-medium text-blue-700 hover:underline';

export function message(error: unknown) {
  if (error instanceof z.ZodError) return error.issues[0].message;
  if (error && typeof error === 'object' && 'message' in error) return String(error.message);
  return String(error);
}

type Response = { ok: false; error: unknown } | { ok: true; source: { port: string; mode: string }; output: unknown };

export function useOperation<R extends Response>() {
  type Success = Extract<R, { ok: true }>;
  const [response, setResponse] = useState<Success>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  function reset() {
    setError('');
    setResponse(undefined);
  }
  async function run(call: () => Promise<Success | { ok: false; error: unknown }>) {
    reset();
    setBusy(true);
    try {
      const result = await call();
      if (!result.ok) throw result.error;
      setResponse(result);
    } catch (cause) {
      setError(message(cause));
    } finally { setBusy(false); }
  }
  const source = useGraphSource(reset);
  return { ...source, reset, response, error, busy, run };
}

export function Json({ title, value }: { title: string; value: unknown }) {
  return <details className="min-w-0">
    <summary className={'cursor-pointer ' + link}>{title}</summary>
    <pre className="mt-3 max-h-80 overflow-auto rounded-lg bg-slate-950 p-4 text-xs leading-5 text-slate-100">
      {JSON.stringify(value, null, 2)}
    </pre>
  </details>;
}

export function useGraphSource(reset: () => void) {
  const [graph, setGraph] = useState<Program>(exampleGraph);
  const [graphError, setGraphError] = useState('');
  function select(draft: boolean) {
    reset();
    setGraphError('');
    try {
      setGraph(draft ? parseScript(sessionStorage.getItem('studio.graphframe.script') ?? initialScript) : exampleGraph);
    } catch (cause) {
      setGraphError('Could not load GraphFrame. ' + message(cause));
    }
  }
  return { graph, graphError, select };
}

export function GraphSource({ state, busy }: { state: ReturnType<typeof useGraphSource>; busy: boolean }) {
  const { graph, graphError, select } = state;
  const snapshot = selectedGraph(graph);
  const types = [...new Set(snapshot.relationships.map(edge => edge.type))];
  return <section className={card}>
    <fieldset disabled={busy} className="flex flex-wrap gap-2">
      <legend className="mb-3 font-semibold">Graph source</legend>
      <button className={secondary} aria-pressed={!graphError && graph === exampleGraph} onClick={() => select(false)}>Example</button>
      <button className={secondary} aria-pressed={!!graphError || graph !== exampleGraph} onClick={() => select(true)}>This tab’s GraphFrame</button>
    </fieldset>
    {graphError ? <p role="alert" className="text-rose-800 [overflow-wrap:anywhere]">
      {graphError} <Link className={link} href="/graphframe">Edit GraphFrame</Link>
    </p> : <>
      <Topology key={String(graph === exampleGraph)} {...snapshot} types={types} />
      <p className="leading-6 text-slate-600">
        {graph === exampleGraph ? 'All edges in the example. ' : 'Using this tab’s relationship selection. '}
        <Link href="/graphframe" className={link}>Edit GraphFrame</Link>
      </p>
      <Json title="Selected nodes and edges" value={snapshot} />
    </>}
  </section>;
}

export function Operations({ title, description, state, operations, request, component, controls, children }: {
  title: 'Algorithms' | 'Analytics'; description: string; operations: string[]; request: unknown; component: string;
  state: Pick<ReturnType<typeof useOperation>, 'graph' | 'graphError' | 'select' | 'response' | 'error' | 'busy'>;
  controls: ReactNode; children: ReactNode;
}) {
  const { graphError, response, error, busy } = state;
  return <main className="mx-auto w-full min-w-0 max-w-6xl space-y-5 pb-16 text-sm text-slate-900">
    <header className="space-y-2">
      <p className="text-xs font-semibold uppercase tracking-widest text-blue-700">Operations</p>
      <H1 className="text-3xl font-semibold md:text-3xl">{title}</H1>
      <p className="text-slate-600">{description}</p>
    </header>
    <div className="grid items-start gap-5 @3xl/studio:grid-cols-[minmax(16rem,2fr)_minmax(0,3fr)]">
      <GraphSource state={state} busy={busy} />
      <div className="min-w-0 space-y-5">
        <section className={card}>
          <fieldset className="min-w-0 space-y-4" disabled={busy || !!graphError}>{controls}</fieldset>
          <div className="flex flex-wrap items-center gap-x-4 gap-y-2 border-t border-slate-100 pt-4 text-xs">
            {operations.map(operation => <Link key={operation} className={link} href={'/generator?operation=' + operation}>
              <code>{operation}</code>
            </Link>)}
            <Link className={link} href={'/shell?component=' + component}>Shell manual</Link>
          </div>
          {!graphError && <Json title="API request" value={request} />}
        </section>
        {busy && <p role="status">Waiting for the Kernel…</p>}
        {error && <p role="alert" className="rounded-lg bg-rose-50 p-4 whitespace-pre-wrap text-rose-900 [overflow-wrap:anywhere]">{error}</p>}
        {response && <section aria-label="Kernel result" className={card}>
          <p role="status" className="text-xs font-medium text-slate-500">{response.source.port} · {response.source.mode}</p>
          {children}
          <Json title="API response" value={response} />
        </section>}
      </div>
    </div>
  </main>;
}
