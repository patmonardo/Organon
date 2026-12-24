import { useEffect, useMemo, useState } from 'react';
import Link from 'next/link';
import { PlayIcon } from '@heroicons/react/24/outline';
import { ZodError } from 'zod';
import { notation, parseGql, schemaOf, type Program, type Result } from '@sdk/sdsl/baseframe';
import type { BaseFrameModel } from '@/controller/baseframe';
import type { registrationStudy } from '@/data/pinakes/baseframe';
import { FrameInspector } from '../dataframe/frame';
import { inspectRows } from '../dataframe/workspace';
import { Walk } from './workspace';

function message(error: unknown) {
  if (error instanceof ZodError) return error.issues[0].message;
  return error && typeof error === 'object' && 'message' in error ? String(error.message) : String(error);
}

function compile(text: string, graph: Program) {
  try {
    const program = parseGql(text, graph);
    return { program, schema: schemaOf(program) };
  } catch (error) {
    return { error: message(error) };
  }
}

function Guide({ graph }: { graph: Program }) {
  const fields = (columns: Program['nodes']) => columns.map(c => c.name).join(', ');
  const values = (columns: Program['nodes'], name: string) =>
    [...new Set(columns.find(c => c.name === name)?.values.map(String))].join(', ');
  return <details className="rounded-lg border border-slate-200 p-4 text-sm text-slate-700">
    <summary className="cursor-pointer font-semibold">Graph fields and GQL syntax</summary>
    <div className="mt-3 space-y-2 leading-6">
      <p>Node labels · <code>{values(graph.nodes, 'label')}</code><br />Fields · <code>{fields(graph.nodes)}</code></p>
      <p>Link types · <code>{values(graph.links, 'kind')}</code><br />Fields · <code>{fields(graph.links)}</code></p>
      <p>Use one MATCH with named Nodes and directed Links. Filter a Node by label or exact id.
        A bare variable in RETURN gives its id. Use AS to name a column.</p>
      <pre className="overflow-auto rounded bg-slate-50 p-3 text-xs">{'MATCH (n)\nRETURN n.label AS kind, n.id AS id'}</pre>
      <p>BaseFrame supports up to two hops. Two hops require a graph with at most 31 Links.</p>
    </div>
  </details>;
}

export function Query({ model, study, summary, open, topic, name }: {
  model: BaseFrameModel; study: ReturnType<typeof registrationStudy>; summary: string;
  open?: (path: string) => void; topic?: string; name: string;
}) {
  const initial = study.gql.replace(')-[', ')\n  -[').replace(')<-[', ')\n  <-[');
  const storageKey = 'studio.directory.gql.' + name;
  const [source, setSource] = useState(initial);
  const [temporary, setTemporary] = useState(false);
  const [result, setResult] = useState<Result>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  useEffect(() => {
    try {
      setSource(sessionStorage.getItem(storageKey) ?? initial);
    } catch { setTemporary(true); }
  }, [initial, storageKey]);

  const draft = useMemo(() => compile(source, study.program), [source, study.program]);
  const { program } = draft;
  // Only the original pattern and projection have independently derived expected rows.
  const original = program && notation(program) === study.gql;
  const frame = result?.table ?? (original ? inspectRows(draft.schema, study.expected) : undefined);

  function edit(value: string) {
    setSource(value);
    setResult(undefined);
    setError('');
    try {
      if (value === initial) sessionStorage.removeItem(storageKey);
      else sessionStorage.setItem(storageKey, value);
      setTemporary(false);
    } catch { setTemporary(true); }
  }

  async function collect() {
    if (!program || busy) return;
    setBusy(true);
    setError('');
    setResult(undefined);
    try {
      const reply = await model.collect(program);
      if (!reply.ok) throw reply.error;
      if (original) study.verify(reply.output.table.rows);
      setResult(reply.output);
    } catch (cause) { setError(message(cause)); }
    finally { setBusy(false); }
  }

  return <div className="grid items-start gap-4 @4xl/studio:grid-cols-[minmax(0,1fr)_minmax(0,1.1fr)]">
    <div className="min-w-0 space-y-4">
      <section className="overflow-hidden rounded-xl bg-slate-950 text-white">
        <header className="flex flex-wrap items-center gap-4 border-b border-slate-700 px-4 py-3">
          <h3 className="mr-auto font-mono text-sm font-semibold text-teal-300">GQL</h3>
          <button type="button" className="text-sm disabled:text-slate-500"
            disabled={busy || source === initial} onClick={() => edit(initial)}>Reset</button>
          <button type="button" disabled={busy || !program} onClick={collect}
            className="flex items-center gap-2 rounded-lg bg-blue-600 px-4 py-2 text-sm font-semibold hover:bg-blue-500 disabled:opacity-50">
            <PlayIcon className="size-4" />{busy ? 'Collecting…' : 'Collect'}
          </button>
        </header>
        <textarea aria-label="Directory GQL" rows={7} value={source} spellCheck={false} readOnly={busy}
          className="block w-full resize-y border-0 bg-slate-950 p-4 font-mono text-sm leading-6 text-slate-100 focus:ring-inset"
          onChange={event => edit(event.target.value)}
          onKeyDown={event => {
            if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
              event.preventDefault();
              void collect();
            }
          }} />
        <div className="flex flex-wrap justify-between gap-2 border-t border-slate-700 px-4 py-2 text-xs text-slate-300">
          <span className={program ? 'text-teal-300' : 'text-rose-300'}>{!program ? 'Invalid query' : original ? 'Study query' : 'Custom query'}</span>
          <span>Ctrl / ⌘ + Enter to collect</span>
        </div>
        {program && <details className="border-t border-slate-700 p-4 text-sm text-slate-300">
          <summary className="cursor-pointer">Compiled BaseFrame · TSJSON</summary>
          <pre className="mt-3 max-h-64 overflow-auto text-xs leading-5">{JSON.stringify({ path: program.path, returns: program.returns }, null, 2)}</pre>
        </details>}
        <details className="border-t border-slate-700 p-4 text-sm text-slate-300">
          <summary className="cursor-pointer">Original BaseFrame script</summary>
          <pre className="mt-3 max-h-64 overflow-auto text-xs leading-5">{study.script}</pre>
        </details>
      </section>
      {temporary && <p role="status">Session storage unavailable. Copy edits before leaving this page.</p>}
      <Guide graph={study.program} />
      <div className="flex gap-5 text-sm font-medium text-blue-700">
        <Link href={topic ? '/runtime/map?topic=' + topic : '/runtime/map'} className="hover:underline">Runtime map →</Link>
        <Link href="/catalog" className="hover:underline">Open Catalog →</Link>
      </div>
    </div>
    <section className="min-w-0 space-y-4 rounded-xl border border-slate-200 p-4">
      <h3 className="font-semibold">{original ? summary : 'Query result'}</h3>
      {(draft.error || error) ? <p role="alert" className="rounded-lg bg-rose-50 p-3 text-sm text-rose-900">{draft.error || error}</p>
        : <p role="status" className="text-sm text-slate-600">{busy ? 'Awaiting Kernel' : result
          ? original ? 'Verified · All paths agree with TypeScript' : 'Collected · Custom query'
          : original ? 'Collect to check the TypeScript preview' : 'Collect to run this query'} · {model.transport}</p>}
      {program && (frame ? <FrameInspector key={result ? 'result' : 'preview'} frame={frame}
        title={result ? 'Kernel paths' : 'TypeScript preview'}
        trace={row => <>
          {original && open && <button type="button" className="text-sm font-medium text-blue-700 hover:underline"
            onClick={() => open(String(frame.rows[row].path))}>Open {frame.rows[row].entry} →</button>}
          <Walk path={program.path} ids={result?.bindings[row]} />
        </>} /> : <>
        <Walk path={program.path} />
        <h4 className="text-sm font-semibold">Projected columns</h4>
        <dl className="divide-y divide-slate-100">{draft.schema.map(field =>
          <div key={field.name} className="flex justify-between gap-2 py-2 font-mono text-sm">
            <dt>{field.name}</dt><dd className="text-blue-700">{field.dtype}</dd>
          </div>)}</dl>
      </>)}
    </section>
  </div>;
}
