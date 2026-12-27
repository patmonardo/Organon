'use client';

import { useState } from 'react';
import { ZodError } from 'zod';
import { formatScript, notation, parseGql, parseScript, type Program, type Result } from '@sdk/sdsl/baseframe';
import {
  columns, components, editRow, required, rowFields, titles, type Fields, type Source,
} from '@/data/baseframe/components';
import { FrameComponents, useFrameComponent } from '../frame-components';
import type { ScriptEditor } from '../dataframe/workspace';
import { Guide } from './guide';
import { Walk } from './walk';

const input = 'w-full min-w-0 rounded-lg border-slate-300 py-2 text-sm text-slate-900 disabled:bg-slate-100';
const button = 'rounded-lg border border-slate-300 bg-white px-3 py-2 font-medium hover:bg-slate-50 disabled:opacity-50';

export type Draft = { component: Source; index: number; fields: Fields | null } | { component: 'path'; gql: string };
type SetDraft = (draft?: Draft) => void;

function RowEditor({ program, component, draft, select, index, change }: {
  program: Program; component: Source; draft?: Extract<Draft, { component: Source }>;
  index: number; select: (index: number) => void; change: SetDraft;
}) {
  const table = columns(program, component);
  const ids = table.find(c => c.name === 'id')!.values;
  const nodes = program.nodes.find(c => c.name === 'id')!.values;
  const title = titles[component];
  const adding = index === ids.length;
  const fields = draft ? draft.fields : rowFields(table, index);
  const update = (name: string, value: string | null) =>
    change({ component, index, fields: { ...fields, [name]: value } });
  return <>
    <div className="flex flex-wrap items-center gap-2">
      <h2 className="mr-2 font-semibold">BaseFrame.{title}</h2>
      <select aria-label={'Selected ' + title} disabled={!!draft} value={index}
        className="min-w-0 max-w-60 rounded-lg border-slate-300 py-2 text-sm" onChange={e => select(Number(e.target.value))}>
        {ids.map((id, i) => <option key={i} value={i}>{String(id)}</option>)}
        {adding && <option value={ids.length}>New {title}</option>}
      </select>
      {!adding && <>
        <button type="button" className={button} disabled={!!draft || ids.length >= 1000}
          onClick={() => change({ component, index: ids.length, fields: rowFields(table, ids.length) })}>Add {title}</button>
        <button type="button" className="ml-auto font-medium text-rose-700 disabled:opacity-50" disabled={!!draft}
          onClick={() => change({ component, index, fields: null })}>Delete {title}</button>
      </>}
    </div>
    {!fields ? <p>Remove {title} <strong>{String(ids[index])}</strong> from this graph?</p> :
      <div className="grid gap-3 @xl/studio:grid-cols-2 @4xl/studio:grid-cols-4">
        {table.map(({ name, dtype }) => {
          const value = fields[name];
          const optional = !required[component].includes(name);
          const endpoint = component === 'link' && (name === 'source' || name === 'target');
          const label = title + ' ' + name;
          return <div key={name} className="min-w-0 space-y-1">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <label htmlFor={'bf-' + name} className="font-medium">{name} <span className="font-mono text-xs text-slate-500">{dtype}</span></label>
              {optional && <label className="flex items-center gap-1 text-xs text-slate-600">
                <input type="checkbox" aria-label={label + ' null'} checked={value === null}
                  onChange={e => update(name, e.target.checked ? null : dtype === 'bool' ? 'false' : '')} />null</label>}
            </div>
            {endpoint || dtype === 'bool' ? <select id={'bf-' + name} aria-label={label} className={input}
              value={value ?? ''} disabled={optional && value === null} onChange={e => update(name, e.target.value)}>
              {value === null && <option value="" disabled>{endpoint ? 'Choose Node' : 'null'}</option>}
              {(endpoint ? nodes : ['true', 'false']).map(v => <option key={String(v)}>{String(v)}</option>)}
            </select> : <input id={'bf-' + name} aria-label={label} className={input} autoComplete="off"
              placeholder={optional && value === null ? 'null' : undefined}
              value={value ?? ''} onChange={e => update(name, e.target.value)} />}
          </div>;
        })}
      </div>}
    {component === 'node' && !adding && fields && fields.id !== ids[index] &&
      <p className="text-slate-600">Renaming updates Link endpoints and exact Node matches. Check any literals in WHERE.</p>}
  </>;
}

function prepare(program: Program, draft: Draft) {
  try {
    const next = draft.component === 'path' ? parseGql(draft.gql, program) :
      editRow(program, draft.component, draft.index, draft.fields);
    const script = formatScript(next);
    // Check the source limit and the same parser used by the script editor.
    parseScript(script);
    return { next, script };
  } catch (error) {
    return { error: error instanceof ZodError ? error.issues[0].message :
      error instanceof Error ? error.message : String(error) };
  }
}

export function BaseFrameComponents({ program, result, editor, draft, change }: {
  program?: Program; result?: Result; editor: ScriptEditor; draft?: Draft; change: SetDraft;
}) {
  const selected = useFrameComponent(components);
  const active = draft?.component ?? selected;
  const [indices, setIndices] = useState({ node: 0, link: 0 });
  const [undo, setUndo] = useState<{ before: string; after: string }>();
  const count = (source: Source) => program?.[source === 'node' ? 'nodes' : 'links'][0]?.values.length ?? 0;
  const hops = program?.path.links.length ?? 0;
  const quantity = (n: number, label: string) => n + ' ' + label + (n === 1 ? '' : 's');
  const summary = {
    node: quantity(count('node'), 'Node'), link: quantity(count('link'), 'Link'),
    path: (hops ? quantity(hops, 'hop') : 'Node match') + (result ? ' · ' + quantity(result.table.rows.length, 'row') : ''),
  };
  const preview = program && draft ? prepare(program, draft) : undefined;
  function apply() {
    if (!draft || !preview?.script) return;
    if (draft.component !== 'path') setIndices({ ...indices, [draft.component]: draft.index });
    setUndo({ before: editor.script, after: preview.script });
    editor.apply(preview.script);
    change();
  }
  return <FrameComponents frame="BaseFrame" components={components} active={active} pending={!!draft}
    title={key => titles[key]} summary={key => program ? summary[key] : 'Check script'}>
    {active && <fieldset disabled={editor.busy} className="min-w-0 space-y-4 border-t border-slate-200 p-4">
      {!program ? <p>Fix the BF script below to edit this Component.</p> : active === 'path' ? <>
        <div className="grid items-start gap-4 @3xl/studio:grid-cols-2">
          <label className="min-w-0 space-y-2 font-semibold">BaseFrame.Path
            <textarea aria-label="Path GQL" spellCheck={false} rows={7}
              value={draft?.component === 'path' ? draft.gql : notation(program)}
              onChange={e => change({ component: 'path', gql: e.target.value })}
              className="mt-2 block w-full rounded-lg border-0 bg-slate-950 p-3 font-mono text-sm font-normal leading-6 text-slate-100" />
          </label>
          {(!draft || preview?.next) && <Walk program={preview?.next ?? program} />}
        </div>
        <Guide graph={program} />
      </> : <RowEditor component={active} program={program} draft={draft?.component === active ? draft : undefined}
        index={draft && draft.component !== 'path' ? draft.index : Math.min(indices[active], Math.max(0, count(active) - 1))}
        select={index => setIndices({ ...indices, [active]: index })} change={change} />}
      {draft && <div className="flex flex-wrap items-center gap-3">
        <button type="button" disabled={!preview?.script} onClick={apply}
          className="rounded-lg bg-blue-700 px-4 py-2 font-semibold text-white hover:bg-blue-600 disabled:opacity-50">Apply to script</button>
        <button type="button" className={button} onClick={() => change()}>Cancel</button>
        {preview?.error ? <p role="alert" className="text-rose-700">{preview.error}</p> :
          program && editor.script !== formatScript(program) && <p className="text-slate-600">Applying rewrites BF with standard names and formatting, without comments.</p>}
      </div>}
      {!draft && undo?.after === editor.script && <button type="button" className="font-medium text-blue-700 hover:underline"
        onClick={() => { editor.apply(undo.before); setUndo(undefined); }}>Undo last edit</button>}
    </fieldset>}
  </FrameComponents>;
}
