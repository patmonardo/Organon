'use client';

import { useState } from 'react';
import { Collect, Idea, parseScript, type Edit, type Program, type Result } from '@sdk/sdsl/logicframe';
import { examples, type Example } from '@/data/logicframe/programs';
import { LanguageReference } from './reference';
import { componentSummary, evidence } from '@/data/logicframe/components';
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
      <h3 className="font-semibold">Corpus · Document IDs</h3>
      <span className="text-xs text-slate-500">Preview · Unicode code points</span>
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
      <p><strong>Language</strong> · <code>Long(x)</code> means length &gt; {threshold}.</p>
      <p><strong>Logic</strong> · Claims to evaluate</p>
      {formulas.map((formula, i) => <p key={i} className="font-mono text-blue-800">{formula}</p>)}
    </div>
  </div>;
}

function Claims(_: Program, result: Result) {
  const { claims, rows } = result;
  const witnesses = rows.filter(row => row.long).map(row => row.id);
  return <div className="space-y-2 text-sm">
    <div className="flex flex-wrap items-center justify-between gap-2">
      <h3 className="font-semibold">Extension of Long</h3>
      <span className="text-xs text-slate-600">{witnesses.length} of {rows.length} documents</span>
    </div>
    <p className="max-h-24 overflow-auto font-mono text-xs leading-5 text-blue-800">
      {witnesses.length ? '{ ' + witnesses.join(', ') + ' }' : '∅'}
    </p>
    {claims.map(({ formula, truth }, i) => <div key={i} className="rounded-lg bg-slate-50 px-3 py-2">
      <div className="flex items-center justify-between">
        <code>{formula}</code>
        <strong className={truth ? 'text-teal-700' : 'text-amber-800'}>{String(truth)}</strong>
      </div>
      <p className="mt-1 text-xs text-slate-600">{evidence(formula, rows)}</p>
    </div>)}
    <Json title="Inspect logicframe.collect output" value={result} />
  </div>;
}

function table({ rows, claims }: Result, { threshold }: Program) {
  return inspectRows(schema, rows, [
    'Open a Corpus with ' + rows.length + ' document IDs.',
    'Measure each document and set long when len_chars(text) > ' + threshold + '.',
    'Interpret the true IDs as the unary relation Long in the LogicFrame model.',
    ...claims.map(c => c.formula + ' → ' + c.truth),
  ]);
}

export function Workspace({ model, example, choose }: {
  model: LogicFrameInput; example: Example; choose: (example: Example) => void;
}) {
  const [draft, change] = useState<Edit>();
  return <FrameWorkspace operation={Collect.call.shape.op.value} name={Idea.name} language="LF" example={examples[example].script} model={model}
    draftId={example === 'terms' ? undefined : example} planLabel="Execution"
    actions={disabled => <select aria-label="LogicFrame example" className="max-w-full rounded-lg border-slate-600 bg-slate-800 py-2 pl-3 pr-9 text-sm text-white"
      value={example} disabled={disabled} onChange={e => choose(e.target.value as Example)}>
      {Object.entries(examples).map(([key, row]) => <option key={key} value={key}>{row.title}</option>)}
    </select>}
    pending={!!draft} overview={(program, result, editor) =>
      <LogicFrameComponents program={program} result={result} editor={editor} draft={draft} change={change}
        load={model.frameComponents} tokenize={model.tokenize} />}
    compile={compile} input={program => <Domain {...program} />} table={table} report={Claims}
    trace={({ threshold }, { rows }, i) => <p className="text-sm text-slate-700">
      {rows[i].id} · {rows[i].length} {rows[i].long ? '>' : '≤'} {threshold} · {rows[i].long
        ? 'This document satisfies Long(x).'
        : 'This document falls outside the extension of Long.'}
    </p>}>
    <LanguageReference example={example} methods={model.methods} />
  </FrameWorkspace>;
}
