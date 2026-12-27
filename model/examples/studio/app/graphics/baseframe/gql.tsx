import { useEffect, useMemo, useState } from 'react';
import type { ReactNode } from 'react';
import { PlayIcon } from '@heroicons/react/24/outline';
import { ZodError } from 'zod';
import { Guide } from './guide';
import { notation, parseGql, schemaOf, type Program, type Result } from '@sdk/sdsl/baseframe';
import type { BaseFrameInput } from './index';
import { FrameInspector } from '../dataframe/frame';
import { inspectRows } from '../dataframe/workspace';
import { PathTrace, Walk } from './walk';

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

export function Query({ model, study, summary, examples, openRow, hint, name, editor }: {
  model: Pick<BaseFrameInput, 'collect' | 'transport'>; summary: string; editor: string;
  study: {
    program: Program; gql: string; script?: string;
    expected: Result['table']['rows']; verifyResult: (result: Result) => void;
  };
  name: string; hint?: ReactNode;
  examples?: { label: string; text: string }[];
  openRow?: (row: Result['table']['rows'][number]) => ReactNode;
}) {
  const initial = study.gql.replace(/\)(?=<?-\[)/g, ')\n  ');
  const storageKey = 'studio.' + editor.toLowerCase() + '.gql.' + name;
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
      if (original) study.verifyResult(reply.output);
      setResult(reply.output);
    } catch (cause) { setError(message(cause)); }
    finally { setBusy(false); }
  }

  return <div className="grid items-start gap-4 @4xl/studio:grid-cols-[minmax(0,1fr)_minmax(0,1.1fr)]">
    <div className="min-w-0 space-y-4">
      <section className="overflow-hidden rounded-xl bg-slate-950 text-white">
        <header className="flex flex-wrap items-center gap-4 border-b border-slate-700 px-4 py-3">
          <h3 className="mr-auto font-mono text-sm font-semibold text-teal-300">GQL</h3>
          {(source === initial || examples?.some(example => example.text === source)) &&
            examples?.filter(example => example.text !== source).map(example =>
              <button key={example.label} type="button" disabled={busy} className="text-sm text-teal-200 hover:underline"
                onClick={() => edit(example.text)}>{example.label}</button>)}
          <button type="button" className="text-sm disabled:text-slate-500"
            disabled={busy || source === initial} onClick={() => edit(initial)}>Reset</button>
          <button type="button" disabled={busy || !program} onClick={collect}
            className="flex items-center gap-2 rounded-lg bg-blue-600 px-4 py-2 text-sm font-semibold hover:bg-blue-500 disabled:opacity-50">
            <PlayIcon className="size-4" />{busy ? 'Collecting…' : 'Collect'}
          </button>
        </header>
        <textarea aria-label={'GQL query for ' + editor} rows={Math.max(7, initial.split('\n').length + 1)} value={source} spellCheck={false} readOnly={busy}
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
          <pre className="mt-3 max-h-64 overflow-auto text-xs leading-5">{JSON.stringify({ ...program, nodes: undefined, links: undefined }, null, 2)}</pre>
        </details>}
        <details className="border-t border-slate-700 p-4 text-sm text-slate-300">
          <summary className="cursor-pointer">{study.script ? 'Original BaseFrame script' : editor + ' Nodes and Links'}</summary>
          <pre className="mt-3 max-h-64 overflow-auto text-xs leading-5">{study.script ?? JSON.stringify({ nodes: study.program.nodes, links: study.program.links }, null, 2)}</pre>
        </details>
      </section>
      {temporary && <p role="status">Session storage unavailable. Copy edits before leaving this page.</p>}
      {original && hint}
      <Guide graph={study.program} />
    </div>
    <section className="min-w-0 space-y-4 rounded-xl border border-slate-200 p-4 [&_table]:[overflow-wrap:normal]">
      <h3 className="font-semibold">{original ? summary : 'Query result'}</h3>
      {(draft.error || error) ? <p role="alert" className="rounded-lg bg-rose-50 p-3 text-sm text-rose-900">{draft.error || error}</p>
        : <p role="status" className="text-sm text-slate-600">{busy ? 'Awaiting Kernel' : result
          ? original ? 'Verified · All paths agree with TypeScript' : 'Collected · Custom query'
          : original ? 'Collect to check the TypeScript preview' : 'Collect to run this query'} · {model.transport}</p>}
      {program && (frame ? <FrameInspector key={result ? 'result' : 'preview'} frame={frame}
        title={!result ? 'TypeScript preview' : program.distinct ? 'Distinct rows'
          : program.returns.some(p => p.aggregate) ? 'Grouped rows' : 'Kernel paths'}
        trace={row => <>
          {original && openRow?.(frame.rows[row])}
          {result ? <PathTrace key={row} program={program} result={result} row={row} /> : <Walk program={program} />}
        </>} /> : <>
        <Walk program={program} />
        <h4 className="text-sm font-semibold">Projected columns</h4>
        <dl className="divide-y divide-slate-100">{draft.schema.map(field =>
          <div key={field.name} className="flex justify-between gap-2 py-2 font-mono text-sm">
            <dt>{field.name}</dt><dd className="text-blue-700">{field.dtype}</dd>
          </div>)}</dl>
      </>)}
    </section>
  </div>;
}
