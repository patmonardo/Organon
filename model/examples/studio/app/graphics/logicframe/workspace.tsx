'use client';

import Link from 'next/link';
import { useState } from 'react';
import { Collect, Idea, initialScript, parseScript, type Edit, type Program, type Result } from '@sdk/sdsl/logicframe';
import { runtimeHref } from '@/data/pinakes/entries';
import { componentSummary } from '@/data/logicframe/components';
import type { LogicFrameInput } from './index';
import { LogicFrameComponents } from './components';
import { Json } from '../operations';
import { FrameWorkspace, inspectRows } from '../dataframe/workspace';

const schema = [
  { name: 'id', dtype: 'str' }, { name: 'text', dtype: 'str' },
  { name: 'length', dtype: 'i64' }, { name: 'long', dtype: 'bool' },
] as const;

function compile(script: string) {
  const program = parseScript(script);
  return { program, schema: [...schema], summary: componentSummary(program).corpus + ' · length > ' + program.threshold };
}

function Domain({ documents, threshold, formulas }: Program) {
  const lengths = documents.map(s => Array.from(s).length);
  const scale = Math.max(1, threshold + 1, ...lengths);
  return <div className="space-y-4">
    <div className="flex items-center justify-between text-sm">
      <h3 className="font-semibold">Document domain</h3>
      <span className="text-xs text-slate-500">Length in characters</span>
    </div>
    <ol className="max-h-72 divide-y divide-slate-100 overflow-auto">
      {documents.map((text, i) => <li key={i} className="grid grid-cols-[3.5rem_1fr_2.5rem] items-center gap-2 py-2">
        <span className="font-mono text-xs text-slate-500">doc/{i}</span>
        <div className="min-w-0">
          <p className="truncate font-mono text-sm" title={text}>{text || '""'}</p>
          <div className="relative my-1 h-1.5 rounded-full bg-slate-100">
            <div className="h-full rounded-full bg-blue-500" style={{ width: lengths[i] / scale * 100 + '%' }} />
            <span className="absolute -top-1 h-3.5 border-l-2 border-slate-800" style={{ left: threshold / scale * 100 + '%' }} />
          </div>
        </div>
        <span className="text-right font-mono text-sm">{lengths[i]}</span>
      </li>)}
    </ol>
    <div className="space-y-2 rounded-lg bg-slate-50 p-3 text-sm">
      <p><strong>Long(x)</strong> holds above the marker at {threshold} characters.</p>
      {formulas.map((formula, i) => <p key={i} className="font-mono text-blue-800">{formula}</p>)}
    </div>
  </div>;
}

function Claims(_: Program, result: Result) {
  const { claims, rows } = result;
  const witnesses = rows.filter(row => row.long);
  return <div className="space-y-2">
    {claims.map(({ formula, truth }, i) => <div key={i} className="flex items-center justify-between rounded-lg bg-slate-50 px-3 py-2 text-sm">
      <code>{formula}</code>
      <strong className={truth ? 'text-teal-700' : 'text-amber-800'}>{String(truth)}</strong>
    </div>)}
    <p className="text-sm text-slate-600">{witnesses.length} of {rows.length} documents satisfy Long(x).</p>
    <Json title="Inspect logicframe.collect output" value={result} />
  </div>;
}

function table({ rows, claims }: Result, { threshold }: Program) {
  return inspectRows(schema, rows, [
    'Open a Corpus with ' + rows.length + ' document IDs.',
    'Realize the MetaFrame Feature long with len_chars(text) > ' + threshold + '.',
    'Interpret the true IDs as the unary relation Long in the LogicFrame model.',
    ...claims.map(c => c.formula + ' → ' + c.truth),
  ]);
}

export function Workspace({ model }: { model: Pick<LogicFrameInput, 'collect' | 'tokenize' | 'transport' | 'methods' | 'frameComponents'> }) {
  const [draft, change] = useState<Edit>();
  return <FrameWorkspace operation={Collect.call.shape.op.value} name={Idea.name} language="LF" example={initialScript} model={model}
    pending={!!draft} overview={(program, result, editor) =>
      <LogicFrameComponents program={program} result={result} editor={editor} draft={draft} change={change}
        load={model.frameComponents} tokenize={model.tokenize} />}
    compile={compile} input={program => <Domain {...program} />} table={table} report={Claims}
    trace={({ threshold }, { rows }, i) => <p className="text-sm text-slate-700">
      {rows[i].id} has {rows[i].length} characters. {rows[i].long
        ? 'It witnesses Long(x) above ' + threshold + '.'
        : 'It is a counterexample to the universal claim at threshold ' + threshold + '.'}
    </p>}>
    <details className="rounded-lg border border-slate-200 p-4 text-sm text-slate-600">
      <summary className="cursor-pointer font-medium text-slate-900">LF language reference and API</summary>
      <p className="mt-3">Pass 1–256 strings and a strict character threshold to <code>logic_frame</code>.
        The Kernel counts Unicode code points. Use one or both opening formulas in <code>evaluate</code>.</p>
      <p className="mt-2">Try 3 for a universal truth, or 9 for an empty predicate. Collect after each edit and select a result row to inspect its evidence.</p>
      <h3 className="mb-2 mt-4 font-semibold text-slate-900">Explore the LogicFrame API in Runtime</h3>
      <dl className="divide-y divide-slate-200">
        {model.methods.map(({ id, source, description }) =>
          <div key={id} className="grid gap-1 py-2 @xl/studio:grid-cols-[12rem_1fr]">
            <dt><Link prefetch={false} className="font-mono text-blue-700 hover:underline"
              href={runtimeHref(id)}>{id}</Link></dt>
            <dd>{source} · {description}</dd>
          </div>)}
      </dl>
    </details>
  </FrameWorkspace>;
}
