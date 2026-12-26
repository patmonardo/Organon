'use client';

import { useState } from 'react';
import { MajorMode } from './major-mode';
import { Choices } from '../baseframe/choices';
import { SupplierQuestions } from './supplier-questions';
import { TokenInspector } from './token-inspector';
import { LanguageStudies } from './studies';
import { initialScript, parseScript, type Program, type Result } from '@sdk/sdsl/logicframe';
import type { LogicFrameData } from '@/model/logicframe';
import { H1 } from '@/runtime/ui';
import { FrameWorkspace, inspectRows } from '../dataframe/workspace';

export type LogicFrameInput = LogicFrameData & typeof import('@/(controller)/logicframe/actions');

const schema = [
  { name: 'id', dtype: 'str' }, { name: 'text', dtype: 'str' },
  { name: 'length', dtype: 'i64' }, { name: 'long', dtype: 'bool' },
] as const;

function compile(script: string) {
  const program = parseScript(script);
  return { program, schema: [...schema], summary: program.documents.length + ' documents · length > ' + program.threshold };
}

function Corpus({ documents, threshold, formulas }: Program) {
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

function claims(_: Program, { claims, rows }: Result) {
  const witnesses = rows.filter(row => row.long);
  return <div className="space-y-2">
    {claims.map(({ formula, truth }, i) => <div key={i} className="flex items-center justify-between rounded-lg bg-slate-50 px-3 py-2 text-sm">
      <code>{formula}</code>
      <strong className={truth ? 'text-teal-700' : 'text-amber-800'}>{String(truth)}</strong>
    </div>)}
    <p className="text-sm text-slate-600">{witnesses.length} of {rows.length} documents satisfy Long(x).</p>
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

export default function LogicFrame({ model, route }: { model: LogicFrameInput; route: string }) {
  const [selection, setSelection] = useState(model.initial);
  const [mode, show] = useState(model.mode);
  const [grammar, setGrammar] = useState(model.grammarOpen);
  function toggleGrammar(open: boolean) {
    setGrammar(open);
    window.history.replaceState(null, '', route + '?study=dhatu' + (open ? '&mode=grammar' : ''));
  }
  return <main className="mx-auto w-full min-w-0 max-w-7xl space-y-5 text-slate-900">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <H1 className="text-3xl font-semibold md:text-3xl">LogicFrame</H1>
      <Choices label="LogicFrame mode" options={{ workspace: 'Workspace', dhatu: 'Major Mode', studies: 'Language studies', tokens: 'Token inspector', suppliers: 'Supplier questions' }}
        value={mode} select={next => {
          show(next);
          if (next === 'dhatu') setGrammar(false);
          const query = next === 'workspace' ? '' : next === 'studies' ? '?study=' + selection.study + '&row=' + selection.index : '?study=' + next;
          window.history.replaceState(null, '', route + query);
        }} />
    </header>
    <div hidden={mode !== 'dhatu'}>
      {model.dhatu ? <MajorMode source={model.dhatu} check={model.checkDhatu} parse={model.parseDhatu}
        grammarOpen={grammar} toggleGrammar={toggleGrammar} /> :
        <p role="alert">Open local Studio with the Dhātu 1.01 study available.</p>}
    </div>
    {mode === 'tokens' && <TokenInspector tokenize={model.tokenize} />}
    {mode === 'suppliers' && <SupplierQuestions askSupplier={model.askSupplier} />}
    {mode === 'studies' && <LanguageStudies model={model} route={route} selection={selection} setSelection={setSelection} />}
    <div hidden={mode !== 'workspace'}>
    <FrameWorkspace name="LogicFrame" language="LF" example={initialScript} model={model}
      compile={compile} input={program => <Corpus {...program} />} table={table} report={claims}
      trace={({ threshold }, { rows }, i) => <p className="text-sm text-slate-700">
        {rows[i].id} has {rows[i].length} characters. {rows[i].long
          ? 'It witnesses Long(x) above ' + threshold + '.'
          : 'It is a counterexample to the universal claim at threshold ' + threshold + '.'}
      </p>}>
      <details className="rounded-lg border border-slate-200 p-4 text-sm text-slate-600">
        <summary className="cursor-pointer font-medium text-slate-900">LF language reference</summary>
        <p className="mt-3">Pass 1–256 strings and a strict character threshold to <code>logic_frame</code>.
          The Kernel counts Unicode code points. Use one or both opening formulas in <code>evaluate</code>.</p>
        <p className="mt-2">Try 3 for a universal truth, or 9 for an empty predicate. Collect after each edit and select a result row to inspect its evidence.</p>
      </details>
    </FrameWorkspace>
    </div>
  </main>;
}
