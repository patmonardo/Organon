'use client';

import { FrameComponents } from './components';
import { Collect, Idea, inspect, parseScript, schemaOf, type Program, type Result } from '@sdk/sdsl/metaframe';
import { initialScript } from '@sdk/sdsl/metaframe/script';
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
        const source = 'len_chars' in expr ? expr.len_chars
          : 'set_op' in expr ? [expr.left, expr.set_op, expr.right].join(' ') : expr.column;
        const missing = inputs.filter(input => input.kind === 'missing');
        return <li key={name} className="px-3 py-2 [overflow-wrap:anywhere]">
          <div className="flex flex-wrap items-center justify-between gap-1.5">
            <code className="text-xs font-semibold">{name}<span className="font-normal text-slate-500"> ← {source}{pos && ' · ' + pos}</span></code>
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

export function Workspace({ model }: { model: MetaFrameInput }) {
  return <FrameWorkspace operation={Collect.call.shape.op.value} name={Idea.name} language="MF" example={initialScript} model={model}
    planLabel="Execution" overview={(program, result) =>
      <FrameComponents load={model.frameComponents} program={program} result={result} />}
    compile={compile} table={result => result.table}
    input={program => <div className="space-y-4">
      <Design program={program} />
      <FrameInspector frame={preview(program)} title="Source DataFrame" />
    </div>}
    report={(program, result) => <Design program={program} result={result} />}>
    <aside className="rounded-lg border border-slate-200 p-4 text-sm leading-6 text-slate-600">
      <p><strong className="text-slate-900">Try changing only the Model.</strong> Collect once, then change
        {' '}<code>noun</code> to <code>verb</code> in the tagger and collect again. Watch <code>verb_flag</code>
        {' '}in the admission record. The Plan still selects the same long words.</p>
      <details className="mt-3 border-t border-slate-100 pt-3">
        <summary className="cursor-pointer font-medium text-slate-900">MF language reference · experimental</summary>
        <div className="mt-3 space-y-2">
          <p>Begin with one inline <code>tbl_def</code> table of up to 1,000 rows and 32 columns.
            Use <code>i64</code>, <code>f64</code>, <code>str</code> or <code>bool</code> with equal-length arrays.</p>
          <p>Declare <code>logic(model, features, plan)</code> with a <code>model</code> or <code>tagger</code> and 1–16 Features.
            Only the tagger declares a part of speech. It does no linguistic inference.</p>
          <p>Use <code>bind(terms, design)</code> to check that Logic against the source.
            The inline spelling <code>meta_frame(terms, model, features, plan)</code> produces the same TSJSON.</p>
          <p>Each <code>feature</code> adds a named column. Use <code>len_chars</code> on text, or
            {' '}<code>col</code> with DF comparisons and arithmetic on source columns or prior Features.
            A third argument requires a matching <code>noun</code> or <code>verb</code> mark.</p>
          <p>Combine two Boolean columns with <code>set_op("intersection", "a", "b")</code>.
            Other operations are <code>union</code>, <code>difference</code> and <code>symmetric</code>.</p>
          <p>The Kernel can refuse a Feature and still return the others. Try adding
            {' '}<code>lemma: str(["concept", "judge", "syllogism"])</code> to the source.
            A Plan that reads a refused column cannot run.</p>
          <p>Optionally filter with <code>select_where</code> on a Boolean column.
            Use <code>image("id", "word", "a")</code> to map selected IDs to Words and return every matching ID.
            Use <code>relation("supplier", "product", "active")</code> for many-to-many links.
            Each supplier must have one consistent active flag.
            Finish with <code>project</code> to name up to 32 output columns.</p>
        </div>
      </details>
    </aside>
  </FrameWorkspace>;
}
