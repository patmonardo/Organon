'use client';

import { useState } from 'react';
import { Formula, editScript, type Edit, type Program, type Result } from '@sdk/sdsl/logicframe';
import { TokenStrip, type TokenSpan } from '@sdk/graphics/text/token-strip';
import { components, componentSummary, evidence, saved, titles } from '@/data/logicframe/components';
import { FrameComponents, useFrameComponent } from '../frame-components';
import type { ScriptEditor } from '../dataframe/workspace';
import { field, Json, message, primary, secondary } from '../operations';
import type { LogicFrameInput } from './index';

type Language = Pick<LogicFrameInput, 'tokenize'>;
type Change = (draft?: Edit) => void;

// Token spans belong to this document only. Collect measures the original
// text in Unicode code points independently of tokenization.
function DocumentTokens({ text, tokenize }: Language & { text: string }) {
  const [tokens, show] = useState<TokenSpan[]>();
  const [selected, select] = useState(0);
  const [busy, wait] = useState(false);
  const [error, fail] = useState('');
  async function run() {
    wait(true);
    fail('');
    try {
      const reply = await tokenize(text);
      if (!reply.ok) throw reply.error;
      show(reply.output.tokens);
    } catch (error) { fail(message(error)); }
    finally { wait(false); }
  }
  return <div className="min-w-0 space-y-2">
    {tokens ? tokens.length ? <TokenStrip source={text} tokens={tokens} selected={selected} onSelect={select} />
      : <p>No tokens in this document.</p> : <>
      <p dir="auto" className="max-h-28 overflow-auto whitespace-pre-wrap break-words rounded-lg bg-slate-50 p-3">{text || '""'}</p>
      <button type="button" className={secondary} disabled={busy || !text} onClick={run}>{busy ? 'Tokenizing…' : 'Tokenize document'}</button>
    </>}
    {tokens && <Json title="Inspect logicframe.tokenize output" value={{ tokens }} />}
    {error && <p role="alert" className="text-rose-700">{error}</p>}
  </div>;
}

function prepare(script: string, draft: Edit) {
  if (draft.component === 'language' && !Number.isInteger(draft.threshold)) return { error: 'Enter a whole number.' };
  if (draft.component === 'logic' && !draft.formulas.length) return { error: 'Choose at least one claim.' };
  try { return { script: editScript(script, draft) }; }
  catch (error) { return { error: message(error) }; }
}

export function LogicFrameComponents({ program, result, editor, draft, change, tokenize, load }: Language & {
  load: LogicFrameInput['frameComponents'];
  program?: Program; result?: Result; editor: ScriptEditor; draft?: Edit; change: Change;
}) {
  const selected = useFrameComponent(components);
  const active = draft?.component ?? selected;
  const [index, select] = useState(0);
  const [undo, setUndo] = useState<{ before: string; after: string }>();
  const summary = program && componentSummary(program, result);
  const docs = program?.documents ?? [];
  const row = draft?.component === 'corpus' ? draft.index : Math.min(index, docs.length - 1);
  const text = draft?.component === 'corpus' ? draft.text : docs[row];
  const threshold = draft?.component === 'language' ? draft.threshold : program?.threshold;
  const formulas = draft?.component === 'logic' ? draft.formulas : program?.formulas ?? [];
  const preview = draft && prepare(editor.script, draft);

  function apply() {
    if (!preview?.script) return;
    if (draft?.component === 'corpus') select(draft.index);
    setUndo({ before: editor.script, after: preview.script });
    editor.apply(preview.script);
    change();
  }

  return <FrameComponents frame="LogicFrame" components={components} active={active} pending={!!draft}
    storage={{ load, description: key => saved[key] }}
    title={key => titles[key]} summary={key => key === draft?.component ? 'Editing' : summary?.[key] ?? 'Check script'}>
    {active && <fieldset disabled={editor.busy} className="min-w-0 space-y-4">
      <div className="flex flex-wrap items-center gap-3">
        <h2 className="font-semibold">LogicFrame.{titles[active]}</h2>
        {program && active !== 'logic' && <select aria-label="Selected document" className="max-w-full rounded-lg border-slate-300 py-2 text-sm"
          value={row} disabled={!!draft} onChange={e => select(Number(e.target.value))}>
          {docs.map((_, i) => <option key={i} value={i}>doc/{i}</option>)}
          {row === docs.length && <option value={row}>New document</option>}
        </select>}
        {program && active === 'corpus' && !draft && <>
          <button type="button" className={secondary} disabled={docs.length >= 256}
            onClick={() => change({ component: 'corpus', index: docs.length, text: '' })}>Add document</button>
          <button type="button" className="ml-auto font-medium text-rose-700 disabled:opacity-50" disabled={docs.length === 1}
            onClick={() => change({ component: 'corpus', index: row, text: null })}>Delete document</button>
        </>}
      </div>
      {!program ? <p>Fix the LF script below to edit this Component.</p> : active === 'corpus' ?
        text === null ? <p>Remove doc/{row}? Later documents will be renumbered.</p> :
          <label className="block font-medium">Document text
            <textarea aria-label="Document text" dir="auto" className={field} rows={3} value={text}
              onChange={e => change({ component: 'corpus', index: row, text: e.target.value })} />
            <span className="mt-1 block text-xs font-normal text-slate-600">{Array.from(text).length} Unicode code points · doc/{row}</span>
          </label>
      : active === 'language' ? <div className="min-w-0 space-y-3">
        <div className="space-y-3">
          <label className="block max-w-48 font-medium">Length threshold
            <input className={field} type="number" min={0} max={4096} step={1}
              value={Number.isFinite(threshold) ? threshold : ''}
              onChange={e => change({ component: 'language', threshold: e.target.valueAsNumber })} />
          </label>
          <p>Interpret the MetaFrame Feature <code>long</code> as <strong>Long(x)</strong> when the document exceeds this many Unicode code points.</p>
          <p className="text-slate-600">doc/{row} · {Array.from(docs[row]).length} code points. Token spans use UTF-8 bytes.</p>
        </div>
        <DocumentTokens key={row + ':' + docs[row]} text={docs[row]} tokenize={tokenize} />
      </div> : <div className="grid gap-3">
        {Formula.options.map(formula => {
          const claim = !draft && result?.claims.find(c => c.formula === formula);
          return <label key={formula} className="flex items-start gap-3 rounded-lg border border-slate-200 p-3">
            <input type="checkbox" aria-label={formula} className="mt-0.5 rounded text-blue-700"
              checked={formulas.includes(formula)} onChange={e => change({ component: 'logic',
                formulas: e.target.checked ? [...formulas, formula] : formulas.filter(f => f !== formula) })} />
            <span className="space-y-1">
              <code className="block">{formula}</code>
              <span className="block text-slate-600">{formula === 'all x.Long(x)' ? 'Every document' : 'At least one document'} exceeds the threshold.</span>
              {claim && result && <span className="block font-medium">{String(claim.truth)} · {evidence(formula, result.rows)}</span>}
            </span>
          </label>;
        })}
      </div>}
      {draft && <div className="flex flex-wrap items-center gap-3">
        <button type="button" className={primary} disabled={!preview?.script} onClick={apply}>Apply to script</button>
        <button type="button" className={secondary} onClick={() => change()}>Cancel</button>
        {preview?.error && <p role="alert" className="text-rose-700">{preview.error}</p>}
      </div>}
      {!draft && undo?.after === editor.script && <button type="button" className="font-medium text-blue-700 hover:underline"
        onClick={() => { editor.apply(undo.before); setUndo(undefined); }}>Undo last edit</button>}
    </fieldset>}
  </FrameComponents>;
}
