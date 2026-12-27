'use client';

import { useState } from 'react';
import * as MF from '@sdk/sdsl/metaframe';
import { Operator } from '@sdk/sdsl/dataframe';
import { components, objects, componentSummary } from '@/data/metaframe/components';
import { FrameComponents as ComponentBar, useFrameComponent } from '../frame-components';
import type { ScriptEditor } from '../dataframe/workspace';
import { field, Json, message, primary, secondary } from '../operations';

type Fields = ReturnType<typeof MF.fieldsOf>;
type Calculation = MF.Feature['expr'];
type Column = Extract<Calculation, { column: string }>;
const group = 'grid gap-3 @lg/studio:grid-cols-2';
const danger = 'font-medium text-rose-700 disabled:opacity-50';
const names = (fields: Fields, type: string) => [...fields.keys()].filter(name => fields.get(name) === type);

function Select({ title, value, options, empty, change }: {
  title: string; value: string; options: string[]; empty?: string; change: (value: string) => void;
}) {
  return <label className="block min-w-0 font-medium">{title}
    <select aria-label={title} className={field} value={value} onChange={e => change(e.target.value)}>
      {empty && <option value="">{empty}</option>}
      {value && !options.includes(value) && <option value={value}>{value} · missing</option>}
      {options.map(name => <option key={name}>{name}</option>)}
    </select>
  </label>;
}

function ColumnEditor({ expr, fields, change }: { expr: Column; fields: Fields; change: (expr: Column) => void }) {
  const { column, ops } = expr;
  const type = fields.get(column);
  const initial = type === 'str' ? '' : type === 'bool' ? true : 0;
  return <div className="space-y-3">
    <Select title="Input column" value={column} options={[...fields.keys()]} change={name =>
      change({ column: name, ops: fields.get(name) === type ? ops : [] })} />
    {ops.map(({ op, value }, i) => {
      const update = (step: Column['ops'][number]) =>
        change({ column, ops: ops.map((s, j) => i === j ? step : s) });
      return <div className="flex items-end gap-2" key={i}>
        <Select title={'Operator ' + (i + 1)} options={typeof value === 'number' ? Operator.options : ['eq', 'ne']}
          value={op} change={name => update({ op: Operator.parse(name), value })} />
        {typeof value === 'boolean'
          ? <Select title={'Value ' + (i + 1)} value={String(value)} options={['true', 'false']}
              change={v => update({ op, value: v === 'true' })} />
          : <label className="min-w-0 flex-1 font-medium">Value {i + 1}
              <input className={field} type={typeof value === 'number' ? 'number' : 'text'} step="any"
                value={Number.isNaN(value) ? '' : value}
                onChange={e => update({ op, value: typeof value === 'number' ? e.target.valueAsNumber : e.target.value })} />
            </label>}
        <button type="button" className={danger + ' py-2'} aria-label={'Remove operator ' + (i + 1)}
          onClick={() => change({ column, ops: ops.filter((_, j) => j !== i) })}>Remove</button>
      </div>;
    })}
    <button type="button" className={secondary} disabled={ops.length >= 8} onClick={() => {
      const last = ops.at(-1);
      const value = !last ? initial : ['add', 'sub', 'mul', 'div'].includes(last.op) ? 0 : true;
      change({ column, ops: [...ops, { op: 'eq', value }] });
    }}>Add operator</button>
  </div>;
}

function FeatureEditor({ program, index, feature, change }: {
  program: MF.Program; index: number; feature: MF.Feature; change: (feature: MF.Feature) => void;
}) {
  const fields = MF.fieldsOf(program, index);
  const text = names(fields, 'str');
  const flags = names(fields, 'bool');
  const { expr } = feature;
  const update = (expr: Calculation) => change({ ...feature, expr });
  const kind = 'len_chars' in expr ? 'len_chars' : 'set_op' in expr ? 'set_op' : 'col';
  const original = program.features[index]?.name;
  return <div className="space-y-3">
    <div className={group}>
      <label className="font-medium">Feature name
        <input className={field} value={feature.name} onChange={e => change({ ...feature, name: e.target.value })} />
      </label>
      {'pos' in program.model && <Select title="Required mark" options={MF.Pos.options} empty="Any"
        value={feature.pos ?? ''} change={pos => change({ name: feature.name, expr, ...(pos && { pos: MF.Pos.parse(pos) }) })} />}
    </div>
    {original && original !== feature.name && <p className="text-slate-600">Renaming updates dependent Features and the Plan.</p>}
    <Select title="Calculation" value={kind} options={['col', ...(text.length || kind === 'len_chars' ? ['len_chars'] : []),
      ...(flags.length ? ['set_op'] : [])]} change={value => update(value === 'len_chars' ? MF.len_chars(text[0])
        : value === 'set_op' ? MF.set_op('intersection', flags[0], flags[1] ?? flags[0])
        : { column: program.columns[0].name, ops: [] })} />
    {'len_chars' in expr ? <Select title="Text column" value={expr.len_chars} options={text}
      change={name => update(MF.len_chars(name))} />
    : 'set_op' in expr ? <>
        <Select title="Set operation" value={expr.set_op} options={MF.SetOperation.options}
          change={op => update({ ...expr, set_op: MF.SetOperation.parse(op) })} />
        <div className={group}>
          <Select title="Left predicate" value={expr.left} options={flags} change={left => update({ ...expr, left })} />
          <Select title="Right predicate" value={expr.right} options={flags} change={right => update({ ...expr, right })} />
        </div>
      </> : <ColumnEditor fields={fields} expr={expr} change={update} />}
  </div>;
}

function Checks({ legend, options, selected, change }: {
  legend: string; options: string[]; selected: string[]; change: (names: string[]) => void;
}) {
  return <fieldset>
    <legend className="font-medium">{legend}</legend>
    <div className="mt-2 flex flex-wrap gap-2">
      {options.map(name => <label key={name} className="flex min-w-0 items-center gap-2 rounded-lg border border-slate-200 px-3 py-2 has-checked:border-blue-300 has-checked:bg-blue-50">
        <input type="checkbox" className="rounded text-blue-700" checked={selected.includes(name)}
          onChange={e => change(e.target.checked ? [...selected, name] : selected.filter(n => n !== name))} />
        <code className="break-all text-xs">{name}</code>
      </label>)}
    </div>
  </fieldset>;
}

function PlanEditor({ program, plan, change }: { program: MF.Program; plan: MF.Plan; change: (plan: MF.Plan) => void }) {
  const fields = MF.fieldsOf(program);
  const flags = names(fields, 'bool');
  const text = names(fields, 'str');
  const { project, image, select_where } = plan;
  return <>
    <Select title="Filter" value={select_where ?? ''} empty="All rows" options={flags}
      change={name => change({ project, ...(image && { image }), ...(name && { select_where: name }) })} />
    <Checks legend="Output columns" selected={project} options={[...fields.keys()]} change={project => change({ ...plan, project })} />
    <p className="break-words text-xs text-slate-600">Projection order · {project.join(' → ') || 'Choose a column'}</p>
    {text.length >= 2 && flags.length > 0 && <Select title="Mapping" empty="None"
      options={['image', 'relation']} value={image ? image.relation ? 'relation' : 'image' : ''} change={kind => {
        const { input, output, predicates } = image ?? { input: text[0], output: text[1], predicates: [flags[0]] };
        const base = { project, ...(select_where && { select_where }) };
        change(!kind ? base : { ...base, image: { input, output, predicates, ...(kind === 'relation' && { relation: true }) } });
      }} />}
    {image && <>
      <div className={group}>
        <Select title="Mapping input" value={image.input} options={text}
          change={input => change({ ...plan, image: { ...image, input } })} />
        <Select title="Mapping output" value={image.output} options={text}
          change={output => change({ ...plan, image: { ...image, output } })} />
      </div>
      <Checks legend="Mapping predicates" options={flags} selected={image.predicates}
        change={predicates => change({ ...plan, image: { ...image, predicates } })} />
      <p className="text-slate-600">Include both text columns and all mapping predicates in the projection.</p>
    </>}
  </>;
}

function prepare(script: string, edit: MF.Edit) {
  if (edit.component === 'plan' && !edit.plan.project.length) return { error: 'Choose an output column.' };
  try { return { script: MF.editScript(script, edit) }; }
  catch (error) { return { error: message(error) }; }
}

export function FrameComponents({ program, result, load, editor, draft, change }: {
  program?: MF.Program; result?: MF.Result; load: () => Promise<MF.Component[]>;
  editor: ScriptEditor; draft?: MF.Edit; change: (edit?: MF.Edit) => void;
}) {
  const selected = useFrameComponent(components);
  const active = draft?.component ?? selected;
  const [selection, select] = useState(0);
  const [undo, setUndo] = useState<{ before: string; after: string }>();
  const summary = program && componentSummary(program, result);
  const preview = draft && prepare(editor.script, draft);
  const count = program?.features.length ?? 0;
  const index = draft?.component === 'feature' ? draft.index : Math.min(selection, count - 1);
  const feature = draft?.component === 'feature' ? draft.feature : program?.features[index];
  const model: MF.Model | undefined = draft?.component === 'model' ? draft.model : program?.model;
  const plan = draft?.component === 'plan' ? draft.plan : program?.plan;
  function apply() {
    if (!preview?.script) return;
    if (draft?.component === 'feature') select(draft.index);
    setUndo({ before: editor.script, after: preview.script });
    editor.apply(preview.script);
    change();
  }
  return <ComponentBar frame="MetaFrame" components={components} active={active} pending={!!draft}
    storage={{ load, description: name => objects[name].saved }}
    title={name => objects[name].title} summary={name => draft?.component === name ? 'Editing' : summary?.[name] ?? 'Check script'}>
    {active && <fieldset disabled={editor.busy} className="min-w-0 space-y-3">
      <h2 className="font-semibold text-slate-950">MetaFrame.{objects[active].title}</h2>
      {!program || !model || !plan ? <p>Fix the MF script to edit this Component.</p> : <>
        {active === 'model' && <>
          <div className={group}>
            <label className="font-medium">Model identifier
              <input className={field} value={model.id}
                onChange={e => change({ component: 'model', model: { ...model, id: e.target.value } })} />
            </label>
            <Select title="Part of speech" value={'pos' in model && typeof model.pos === 'string' ? model.pos : ''} options={MF.Pos.options}
              empty="Plain Model" change={pos => change({ component: 'model', model: pos
                ? { id: model.id, pos: MF.Pos.parse(pos) } : MF.model(model.id) })} />
          </div>
          <p className="text-slate-600">The tagger declares a mark. Collect to see which Features the Kernel admits.</p>
        </>}
        {active === 'feature' && <>
          <div className="flex flex-wrap items-center gap-3">
            <select aria-label="Selected Feature" disabled={!!draft} value={index} className="max-w-full rounded-lg border-slate-300 py-2 text-sm"
              onChange={e => select(Number(e.target.value))}>
              {program.features.map((f, i) => <option key={f.name} value={i}>{f.name}</option>)}
              {index === count && <option value={count}>New Feature</option>}
            </select>
            {!draft && <>
              <button type="button" className={secondary} disabled={count >= 16} onClick={() =>
                change({ component: 'feature', index: count, feature: { name: '', expr: { column: program.columns[0].name, ops: [] } } })}>Add Feature</button>
              <button type="button" className={danger + ' ml-auto'} disabled={count === 1}
                onClick={() => change({ component: 'feature', index, feature: null })}>Delete Feature</button>
            </>}
          </div>
          {feature ? <FeatureEditor program={program} index={index} feature={feature}
            change={feature => change({ component: 'feature', index, feature })} />
          : <p>Remove <strong>{program.features[index].name}</strong> from the Model?</p>}
        </>}
        {active === 'plan' && <PlanEditor program={program} plan={plan} change={plan => change({ component: 'plan', plan })} />}
        {draft ? <div className="flex flex-wrap items-center gap-3">
          <button type="button" className={primary} disabled={!preview?.script} onClick={apply}>Apply to script</button>
          <button type="button" className={secondary} onClick={() => change()}>Cancel</button>
          {preview?.error && <p role="alert" className="text-rose-700">{preview.error}</p>}
        </div> : <>
          {undo?.after === editor.script && <button type="button" className="font-medium text-blue-700 hover:underline"
            onClick={() => { editor.apply(undo.before); setUndo(undefined); }}>Undo last edit</button>}
          <Json title="Current declaration" value={program[active === 'feature' ? 'features' : active]} />
        </>}
      </>}
    </fieldset>}
  </ComponentBar>;
}
