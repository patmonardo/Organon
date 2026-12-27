'use client';

import Link from 'next/link';
import { useEffect, useMemo, useState } from 'react';
import { z } from 'zod';
import { RecordPlanSchema } from '@sdk/sdsl/record-plan';
import { blank, diagnostic, fields, graphHref, openSdsl, readSdsl, species, specificationFields,
  storageKey, type Draft, type Field } from '@/data/logic/sdsl';
import { widgetHref } from '@/data/pinakes/studio-links';

const control = 'w-full min-w-0 rounded-lg border-slate-300 bg-white px-3 py-2 text-sm text-slate-900 focus:ring-blue-600';
const button = 'rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50 disabled:opacity-40';
const tab = 'rounded-md px-3 py-2 text-sm font-medium text-slate-600 hover:bg-slate-100 aria-pressed:bg-blue-50 aria-pressed:text-blue-800';
const labels: Record<string, string> = {
  id: 'ID', mvc: 'MVC', iri: 'IRI', modelId: 'Model ID', maxLength: 'Maximum length', datatype: 'Data type',
  requiresModelData: 'Requires Model Data', gdslSource: 'GDSL source', udts: 'Types', udfs: 'Functions',
};
function title(key: string) {
  return labels[key] ?? (key[0].toUpperCase() + key.slice(1)).replace(/([a-z])([A-Z])/g, '$1 $2').replace(/ Id$/, ' ID');
}

type Input = { value: unknown; change: (value: unknown) => void; field: Field; label: string; optional?: boolean };
function FieldEditor({ value, change, field, label, optional }: Input) {
  if (field.type === 'object') {
    if (!field.properties) return null; // Open metadata stays in the JSON editor.
    if (optional && !value) return <button className={button + ' justify-self-start'} onClick={() => change(blank(field))}>Add {label}</button>;
    return <fieldset className="col-span-full min-w-0 border-t border-slate-200 pt-2">
      <legend className="pr-2 text-xs font-semibold uppercase tracking-wide text-slate-500">{label}</legend>
      <ObjectFields field={field} value={value as Draft ?? {}} change={change} />
      {optional && <button className="mt-2 text-sm text-rose-700" onClick={() => change(undefined)}>Remove {label}</button>}
    </fieldset>;
  }
  if (field.type === 'array') {
    const item = field.items;
    if (!item || typeof item !== 'object' || Array.isArray(item)) return null;
    const items = Array.isArray(value) ? value : [];
    return <fieldset className="col-span-full min-w-0 space-y-2">
      <legend className="text-sm font-medium">{label}</legend>
      {items.map((entry, index) => <div key={index} className="flex items-start gap-2">
        <div className="min-w-0 flex-1"><FieldEditor field={item} label={label + ' ' + (index + 1)} value={entry}
          change={next => change(items.map((v, i) => i === index ? next : v))} /></div>
        <button className="mt-6 text-sm text-rose-700" aria-label={'Remove ' + label + ' ' + (index + 1)}
          onClick={() => change(items.filter((_, i) => i !== index))}>Remove</button>
      </div>)}
      <button className={button} onClick={() => change([...items, blank(item)])}>+ Add to {label}</button>
    </fieldset>;
  }
  if (field.type === 'boolean') return <label className="flex items-center gap-2 self-end py-2 text-sm font-medium">
    <input type="checkbox" className="rounded border-slate-300 text-blue-700" checked={value === true}
      onChange={event => change(event.target.checked)} />{label}
  </label>;
  const text = String(value ?? '');
  const update = (v: string) => change(!v && optional ? undefined : field.type === 'integer' ? v ? Number(v) : undefined : v);
  return <label className="block min-w-0 text-sm font-medium text-slate-700">
    <span className="mb-1 block">{label}</span>
    {field.enum ? <select className={control} value={text} onChange={e => update(e.target.value)}>
      <option value="">{optional ? 'Default' : 'Select…'}</option>
      {field.enum.map(v => <option key={String(v)}>{String(v)}</option>)}
    </select> : <input className={control} value={text} type={field.type === 'integer' ? 'number' : 'text'}
      required={!optional} onChange={e => update(e.target.value)} />}
  </label>;
}

function ObjectFields({ field, value, change }: { field: Field; value: Draft; change: (value: Draft) => void }) {
  return <div className="grid min-w-0 gap-3 @sm/fields:grid-cols-2">
    {fields(field).map(({ key, field: child, required }) => <FieldEditor key={key} field={child}
      label={title(key)} optional={!required} value={value[key]} change={next => change({ ...value, [key]: next })} />)}
  </div>;
}

// Model supplies the SDSL. Its Record schema supplies the extra fields for
// its operations, such as the ordering Feature and page size of a list Plan.
const plans = z.toJSONSchema(RecordPlanSchema, { io: 'input' }).oneOf ?? [];
const sections = fields(specificationFields).filter(({ key, field }) => field.type === 'array' && key !== 'tags');
const definition = { ...specificationFields, properties: Object.fromEntries(fields(specificationFields)
  .filter(({ key }) => !sections.some(s => s.key === key)).map(({ key, field }) => [key, field])) };

function Entries({ group, draft, change }: { group: typeof sections[number]; draft: Draft; change: (value: Draft) => void }) {
  const [selected, select] = useState(0);
  const { key, field } = group;
  const items = (draft[key] ?? []) as Draft[];
  const index = Math.min(selected, items.length - 1);
  const active = items[index];
  const plan = key === 'plans' && (draft.classification as Draft)?.genus === 'record'
    ? plans.find(p => (p.properties?.id as Field)?.const === active?.id) : undefined;
  function replace(list: Draft[]) { change({ ...draft, [key]: list }); }
  function add() {
    const item = blank(field.items as Field) as Draft;
    if (key === 'features' || key === 'plans') item.modelId = (draft.models as Draft[])[0]?.id;
    if (key === 'features' && draft.requiresModelData) item.required = false;
    replace([...items, item]);
    select(items.length);
  }
  return <div className="space-y-4">
    <div className="flex flex-wrap items-center gap-2">
      {items.map((v, i) => <button key={i} aria-pressed={i === index} className={tab + ' border border-slate-200'}
        onClick={() => select(i)}>{String(v.label || v.id || 'New entry')}</button>)}
      <button className={button} onClick={add}>+ Add</button>
    </div>
    {active && <>
      <ObjectFields field={plan ?? field.items as Field} value={active}
        change={next => replace(items.map((item, i) => i === index ? next : item))} />
      <button className="text-sm font-medium text-rose-700 hover:underline"
        onClick={() => replace(items.filter((_, i) => i !== index))}>Remove selected entry</button>
    </>}
  </div>;
}

function count(values: unknown[] | undefined, name: string) {
  const n = values?.length ?? 0;
  return n + ' ' + name + (n === 1 ? '' : 's');
}

const pretty = (value: unknown) => JSON.stringify(value, null, 2);

export function SdslEditor() {
  const [draft, edit] = useState<Draft>(species);
  const [section, choose] = useState('definition');
  const [source, write] = useState<string>();
  const [saved, remember] = useState('');
  const [message, report] = useState('');
  const [preview, show] = useState('Model Data');
  const result = useMemo(() => {
    try { return readSdsl(source === undefined ? draft : JSON.parse(source)); }
    catch (error) { return { error: diagnostic(error), value: undefined }; }
  }, [draft, source]);
  const current = result.value;
  const clean = !!current && saved === JSON.stringify(current.spec);
  const group = sections.find(s => s.key === section);
  useEffect(() => {
    try {
      const raw = localStorage.getItem(storageKey);
      if (!raw) return;
      const { spec } = openSdsl(JSON.parse(raw));
      edit(spec);
      remember(JSON.stringify(spec));
    } catch (error) { report('Could not read the local copy. ' + diagnostic(error)); }
  }, []);
  function update(next: Draft) {
    edit(next);
    report('');
  }
  function save() {
    if (!current) return;
    try {
      const json = JSON.stringify(current.spec);
      localStorage.setItem(storageKey, json);
      remember(json);
      edit(current.spec);
      if (source !== undefined) write(pretty(current.spec));
      report('Saved in this browser.');
    } catch { report('Storage unavailable. Download the declaration to keep your changes.'); }
  }
  const outputs: Record<string, string | undefined> = {
    'Model Data': current?.schema ?? (current?.modelError ? undefined : 'This SDSL does not request Model Data.'),
    GDSL: pretty(current?.program), SDSL: pretty(current?.spec),
  };
  return <main className="mx-auto max-w-7xl space-y-5 text-slate-900 [overflow-wrap:anywhere]">
    <nav className="flex flex-wrap gap-4 text-sm font-medium text-blue-700">
      <Link href="/logic">← Logic</Link>
      <Link href={widgetHref({ widget: 'sdsl' })}>Widget catalog</Link>
      <Link href="/runtime/source?file=model/src/sdsl/specification.ts">SDSL schema ↗</Link>
    </nav>
    <header className="flex flex-wrap items-center justify-between gap-3">
      <div><p className="text-xs font-semibold uppercase tracking-widest text-blue-700">Logic Widgets · FormDB</p>
        <h1 className="mt-1 text-2xl font-semibold">SDSL editor</h1></div>
      <div className="flex flex-wrap gap-2">
        <button className={button} onClick={() => { update(species); write(undefined); choose('definition'); }}>Restore example</button>
        {current && <a className={button} download="sdsl.json" href={'data:application/json;charset=utf-8,' + encodeURIComponent(pretty(current.spec))}>Download JSON</a>}
        <button onClick={save} disabled={!current || clean} className="rounded-lg bg-blue-700 px-4 py-2 text-sm font-semibold text-white disabled:opacity-50">Save locally</button>
      </div>
    </header>
    <p className="text-sm text-slate-600">Edit the SDSL for <code>supplier.contact</code>. The installed Plugin and database stay unchanged.</p>
    <div className="grid items-start gap-4 @4xl/studio:grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)]">
      <section aria-label="SDSL declaration" className="@container/fields min-w-0 rounded-xl border border-slate-200 bg-white">
        <div className="flex flex-wrap gap-1 border-b border-slate-200 p-3">
          {['definition', ...sections.map(s => s.key), 'JSON'].map(key => <button key={key} className={tab}
            aria-pressed={section === key} disabled={source !== undefined && !current && key !== 'JSON'}
            onClick={() => {
              if (key === section) return;
              if (source !== undefined && current) edit(current.spec);
              write(key === 'JSON' ? pretty(draft) : undefined);
              choose(key);
            }}>{title(key)}</button>)}
        </div>
        <div className="p-4">
          {source !== undefined ? <><textarea aria-label="Edit SDSL JSON" spellCheck={false} value={source}
            className="h-[28rem] w-full rounded-lg border-slate-300 font-mono text-xs leading-5"
            onChange={e => { write(e.target.value); report(''); }} />
            <button className={button} onClick={() => { write(undefined); choose('definition'); report(''); }}>Discard JSON edits</button></>
            : group ? <Entries key={section} group={group} draft={draft} change={update} />
              : <ObjectFields field={definition} value={draft} change={update} />}
        </div>
      </section>
      <section aria-label="Declaration preview" className="min-w-0 space-y-3 rounded-xl border border-slate-200 bg-white p-4">
        <div className="flex flex-wrap items-center gap-1">
          {Object.keys(outputs).map(key => <button key={key} className={tab} aria-pressed={preview === key} onClick={() => show(key)}>{key}</button>)}
        </div>
        {current ? <>
          <p className="text-sm font-medium text-teal-800">{current.spec.classification.genus} → {current.spec.classification.species}
            {' · '}{count(current.spec.models, 'Model')} · {count(current.spec.features, 'Feature')} · {count(current.spec.plans, 'Plan')}</p>
          {outputs[preview] && <pre aria-label={preview + ' preview'} className="max-h-[28rem] overflow-auto rounded-lg bg-slate-950 p-4 font-mono text-xs leading-5 text-slate-100">{outputs[preview]}</pre>}
          {current.modelError && <p role="alert" className="whitespace-pre-line text-sm text-amber-800">Model Data · {current.modelError}</p>}
        </> : <p role="alert" className="whitespace-pre-line rounded-lg bg-rose-50 p-3 text-sm text-rose-800">{result.error}</p>}
        <div className="flex flex-wrap justify-between gap-2 text-sm">
          <span role="status" className="text-slate-600">{message || (clean ? 'Saved in this browser.' : 'Working copy')}</span>
          {clean && <Link href={graphHref} className="font-semibold text-blue-700">Open in BaseFrame →</Link>}
        </div>
      </section>
    </div>
  </main>;
}
