'use client';

import { useMemo, useState } from 'react';
import { LanguageReference } from './reference';
import { FrameComponents } from './components';
import { Collect, Idea, formatCalculation, inspect, parseScript, schemaOf, type Edit, type Program, type Result } from '@sdk/sdsl/metaframe';
import { examples, type Example } from '@/data/metaframe/programs';
import type { MetaFrameInput } from './index';
import { FrameInspector } from '../dataframe/frame';
import { FrameWorkspace, preview } from '../dataframe/workspace';

function compile(script: string) {
  const program = parseScript(script);
  const n = program.features.length;
  return { program, schema: schemaOf(program), summary: n + (n === 1 ? ' Feature' : ' Features') };
}

function Design({ program, result }: { program: Program; result?: Result }) {
  const { model, features, plan } = inspect(program, result);
  return <section aria-label={result ? 'Kernel admission' : 'Proposed Features'}
    className="overflow-hidden rounded-lg border border-slate-200 text-sm">
    <header className="flex flex-wrap items-center justify-between gap-2 bg-slate-50 px-3 py-2">
      <h3 className="font-semibold">Model · {model.id}{'pos' in model && ' · ' + model.pos}</h3>
      <span className="text-xs font-medium text-slate-600">{result
        ? result.admitted.length + ' admitted · ' + result.refused.length + ' refused'
        : features.filter(f => f.requiredByPlan).length + ' of ' + features.length + ' Features used by Plan'}</span>
    </header>
    <ul className="divide-y divide-slate-100">
      {features.map(({ feature: { name, expr, pos }, inputs, uses, usedBy, requiredByPlan, refusal }) => {
        const missing = inputs.filter(input => input.kind === 'missing');
        return <li key={name} className="px-3 py-2 [overflow-wrap:anywhere]">
          <div className="flex flex-wrap items-center justify-between gap-1.5">
            <code className="text-xs font-semibold">{name}<span className="font-normal text-slate-500"> ← {formatCalculation(expr)}{pos && ' · ' + pos}</span></code>
            {result && (refusal
              ? <span className="text-xs font-medium text-amber-800">Refused · {refusal.reason}</span>
              : <span className="text-xs font-medium text-teal-700">Admitted</span>)}
          </div>
          <p className="mt-1 text-xs text-slate-600">
            {uses.length ? 'Plan · ' + uses.join(', ') : requiredByPlan ? 'Plan · indirect' : 'Outside Plan'}
            {usedBy.length > 0 && <> · Used by <code>{usedBy.join(', ')}</code></>}
          </p>
          {!result && missing.length > 0 && <p className="mt-1 text-xs text-amber-800">
            Missing input · {missing.map(input => input.name).join(', ')}
          </p>}
          {refusal && <p className="mt-1 text-xs leading-5 text-slate-600">{refusal.ground}</p>}
        </li>;
      })}
    </ul>
    <footer className="border-t border-slate-200 bg-slate-50 px-3 py-2 text-xs leading-5 text-slate-600">
      <strong>Plan</strong> · {plan.select_where && <>Keep <code>{plan.select_where}</code> → </>}
      <code>{plan.project.join(', ')}</code>
      {plan.image && <p>{plan.image.relation ? 'Relation' : 'Function'} <code>{plan.image.input} → {plan.image.output}</code> for {plan.image.predicates.join(', ')}</p>}
    </footer>
    {result?.images?.map(({ predicate, values, preimage }) =>
      <details key={predicate} className="border-t border-slate-200 px-3 py-2 text-xs">
        <summary className="cursor-pointer font-medium">{predicate} · Image ({values.length}) · Preimage ({preimage.length})</summary>
        <div className="mt-2 max-h-48 space-y-1 overflow-auto break-words">
          <p>Image · <code>{values.length ? JSON.stringify(values) : '∅'}</code></p>
          <p>Preimage · <code>{preimage.length ? JSON.stringify(preimage) : '∅'}</code></p>
        </div>
      </details>)}

  </section>;
}

export function Workspace({ model, example, choose }: {
  model: MetaFrameInput; example: Example; choose: (example: Example) => void;
}) {
  const [draft, change] = useState<Edit>();
  const script = useMemo(() => examples[example].script(), [example]);
  return <FrameWorkspace operation={Collect.call.shape.op.value} name={Idea.name} language="MF" example={script} model={model}
    draftId={example === 'terms' ? undefined : example}
    actions={disabled => <select aria-label="MetaFrame example" className="max-w-full rounded-lg border-slate-600 bg-slate-800 py-2 pl-3 pr-9 text-sm text-white"
      value={example} disabled={disabled} onChange={e => choose(e.target.value as Example)}>
      {Object.entries(examples).map(([key, row]) => <option key={key} value={key}>{row.title}</option>)}
    </select>}
    planLabel="Execution" pending={!!draft} overview={(program, result, editor) =>
      <FrameComponents load={model.frameComponents} program={program} result={result} editor={editor} draft={draft} change={change} />}
    compile={compile} table={result => result.table}
    input={program => <div className="space-y-4">
      <Design program={program} />
      <FrameInspector frame={preview(program)} title="Source DataFrame" />
    </div>}
    report={(program, result) => <Design program={program} result={result} />}>
    <LanguageReference example={example} script={script} />
  </FrameWorkspace>;
}
