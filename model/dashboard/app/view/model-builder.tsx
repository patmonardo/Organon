'use client';

import Link from 'next/link';
import { useState } from 'react';
import { featureForm, ModelDraft, modelGraphName, smlComponent, type ModelReview, type StageVocabulary } from '@organon/model/sdsl/analytics-sml';
import { gqlComponent, stageForm } from '@organon/model/sdsl/analytics-gql';
import { StageDesigner, type Evidence } from './stage-designer';
import { contextFromFactTrace } from '@organon/model/sdsl/fact-trace';
import { runModel } from '@controller/model-builder';
import { IrInspector, type IrSection } from './ir-inspector';
import { StageResult } from './stage-result';

const fields = ['name', 'left', 'right', 'unit', 'provides', 'requires'] as const;
const inputStyle = 'min-w-0 w-full rounded-md border border-slate-300 bg-white px-2 py-2 font-mono text-sm text-slate-900 focus:outline-2 focus:outline-teal-600';
const secondary = 'rounded-md border border-slate-300 px-3 py-2 font-medium hover:bg-slate-50 disabled:opacity-50';

function edit(model: ModelDraft) {
  return {
    values: model.values.join(', '), units: model.schema.units.join(', '), sorts: model.schema.sorts.join(', '),
    features: model.features.map(f => ({ ...f, right: String(f.right), provides: f.provides ?? '', requires: f.requires ?? '' })),
  };
}

type Editor = ReturnType<typeof edit>;


const list = (text: string) => text.trim() ? text.split(',').map(part => part.trim()) : [];
const integer = (text: string) => /^[+-]?\d+$/.test(text) ? Number(text) : text;

function proposal(draft: Editor, previousSchema?: ModelDraft['schema']) {
  return ModelDraft.safeParse({
    kind: 'features', values: list(draft.values).map(integer),
    schema: { units: list(draft.units), sorts: list(draft.sorts) }, previousSchema,
    features: draft.features.map(f => ({
      name: f.name.trim(), left: f.left.trim(), right: integer(f.right.trim()), unit: f.unit.trim(),
      provides: f.provides.trim() || undefined, requires: f.requires.trim() || undefined,
    })),
  });
}

function Review({ review }: { review: ModelReview }) {
  const { features, order, links, revision } = review;
  return <section className="space-y-4 p-5">
    <div>
      <h2 className="text-lg font-semibold">Kernel analysis</h2>
      <p className="mt-2 text-xs font-medium uppercase tracking-wide text-slate-500">Plan order</p>
      <p className="mt-1 font-mono text-sm leading-6 text-teal-900">{order.join(' → ')}</p>
    </div>
    {revision && <div className="space-y-1 rounded-lg bg-slate-100 p-3">
      <h3 className="font-semibold">Schema change · {revision.compatibility}</h3>
      <p className="text-xs">The Kernel checked the current marks under both schemas.</p>
      <p>Newly inappropriate · {revision.newlyInappropriate.join(', ') || 'none'}</p>
      <p>Newly appropriate · {revision.newlyAppropriate.join(', ') || 'none'}</p>
    </div>}
    <div>
      <h3 className="font-semibold">Dependencies · provider → reader</h3>
      {!links.length && <p>No Feature reads another Feature.</p>}
      <ul className="mt-2 space-y-1">
        {links.map(({ provider, column, feature, typing }) =>
          <li key={[provider, column, feature].join('/')} className={'rounded-md px-3 py-2 ' +
            (typing.status === 'ill-typed' ? 'bg-amber-50 text-amber-950' : 'bg-slate-50')}>
            <div className="flex flex-wrap justify-between gap-1">
              <code>{provider} → {feature}</code><span className="text-xs">{typing.status}</span>
            </div>
            {typing.status === 'ill-typed' && <p className="mt-1 text-xs">
              {provider} provides {typing.provides}. {feature} requires {typing.requires}.
            </p>}
          </li>)}
      </ul>
    </div>
    <div>
      <h3 className="font-semibold">Marks in authored order</h3>
      <ul className="mt-2 divide-y divide-slate-200">
        {features.map(f => <li key={f.name} className="space-y-1 py-2">
          <div className="flex flex-wrap justify-between gap-1"><code>{f.name}</code><span>{f.modality}</span></div>
          <p className="text-xs leading-5 text-slate-600">{f.ground}</p>
          {f.downstream.length > 0 && <p className="text-xs text-teal-800">Downstream · {f.downstream.join(', ')}</p>}
        </li>)}
      </ul>
    </div>
  </section>;
}

function Results({ evidence }: { evidence: Evidence }) {
  const { model, preview, stage, jobId, query, receipt } = evidence;
  const op = stage ? 'evaluate' : 'preview';
  const form = query ? stageForm(modelGraphName, model, query, op) : featureForm(modelGraphName, model, op);
  const sections: IrSection[] = [
    { label: 'Form', description: 'The submitted Model and Dataset.', value: form },
    { label: 'AppFrame', description: 'The Kernel review before Fit.', value: preview },
  ];
  if (stage) sections.push({ label: 'Agent context', description: 'The live MetaFrame receipt and its input.',
    value: contextFromFactTrace([
      { kind: smlComponent, payload: { source: 'live', form, stage, jobId } },
      ...(receipt ? [{ kind: gqlComponent, payload: { source: 'live', query, receipt, jobId } }] : []),
    ],
      { schema: { id: smlComponent, name: 'Model fit' } }) });
  return <>
    <div role="status" className="flex flex-wrap justify-between gap-2 bg-teal-50 px-5 py-3 text-teal-950">
      {stage ? 'Fit complete' : 'Model prepared · no job started'}
      {jobId && <Link className="font-medium hover:underline" href={{ pathname: '/jobs', query: { job: jobId } }}>Inspect job →</Link>}
    </div>
    {stage && <StageResult stage={stage} />}
    {preview.task?.modelReview && <Review review={preview.task.modelReview} />}
    <div className="px-5 pb-5"><IrInspector title="Model IR" source="Live Kernel" sections={sections} /></div>
  </>;
}

export function ModelWorkbench({ initial, enabled, design = false }: { initial: ModelDraft; enabled: boolean; design?: boolean }) {
  const [visible, setVisible] = useState(design);
  const [graph, setGraph] = useState<StageVocabulary>();
  const [queryError, setQueryError] = useState('');
  const [draft, setDraft] = useState(() => edit(initial));
  const [previous, setPrevious] = useState<ModelDraft['schema']>();
  const [evidence, setEvidence] = useState<Evidence>();
  const [pending, setPending] = useState(false);
  const [error, setError] = useState('');
  const ready = evidence && !evidence.stage && !evidence.query;
  function showDesigner() {
    setVisible(true);
    requestAnimationFrame(() => document.getElementById('designer')?.scrollIntoView?.({ block: 'start' }));
  }
  function editFeature(name: string) {
    const index = draft.features.findIndex(f => f.name.trim() === name);
    const input = document.getElementById('provides-' + index);
    input?.scrollIntoView?.({ block: 'center' });
    input?.focus({ preventScroll: true });
  }
  function update(patch: Partial<Editor>) {
    setEvidence(undefined);
    setError('');
    setQueryError('');
    setDraft({ ...draft, ...patch });
  }
  async function submit(query?: string) {
    setQueryError('');
    setError('');
    const fail = query ? setQueryError : setError;
    const evaluate = evidence && !evidence.stage && evidence.query === query;
    const input = proposal(draft, previous);
    if (!input.success) {
      const issue = input.error.issues[0];
      fail(issue.path.join('.') + ' · ' + issue.message);
      return;
    }
    setPending(true);
    try {
      const model = input.data;
      const response = await runModel({ action: evaluate ? 'evaluate' : 'preview', model, ...(query ? { query } : {}) });
      if ('error' in response) { setEvidence(undefined); fail(response.error); return; }
      setEvidence({ ...response.result, model, query });
      setGraph(response.result.preview.task?.modelReview?.graph);
      if (response.result.stage) setPrevious(model.schema);
    } catch {
      setEvidence(undefined);
      fail('Lost contact with the Dashboard. Check Jobs before retrying.');
    } finally { setPending(false); }
  }
  return <main className="mx-auto max-w-6xl space-y-5 text-sm text-slate-900">
    <header className="flex flex-wrap items-end justify-between gap-4">
      <div>
        <p className="font-semibold uppercase tracking-widest text-teal-800">Doctrine · MetaFrame</p>
        <h1 className="mt-1 text-3xl font-semibold tracking-tight">Model builder</h1>
      </div>
      <nav className="flex flex-wrap gap-4 font-medium text-blue-700">
        <a href="#analysis" className="lg:hidden">Jump to analysis ↓</a>
        <button type="button" aria-expanded={visible} aria-controls="designer" onClick={() => visible ? setVisible(false) : showDesigner()}>
          {visible ? 'Hide GQL designer' : 'GQL designer'}
        </button>
        <Link href="/doctrine/experiments">Experimental design</Link>
        <Link href="/analytics/gql?model=measure">GQL → Model</Link>
        <Link href="/doctrine/shell?component=analytics.sml">Shell Analytics</Link>
        <Link href="/doctrine/features">Recording 038</Link>
        <Link href="/doctrine?view=library">Recorded library</Link>
      </nav>
    </header>
    {!enabled && <p role="status" className="rounded-lg bg-amber-50 p-4">Open the local Dashboard with ORGANON_APP_TOKEN set for the Application Server to analyze a Model.</p>}
    <div id="designer" hidden={!visible} className="min-w-0 scroll-mt-4">
      <StageDesigner graph={graph} evidence={evidence} enabled={enabled} pending={pending} error={queryError}
        submit={submit} edit={editFeature} invalidate={() => { if (evidence?.query) setEvidence(undefined); setQueryError(''); }} />
    </div>
    <div className="grid items-start gap-5 lg:grid-cols-[3fr_2fr]">
      <fieldset disabled={pending} className="min-w-0 space-y-5 rounded-xl border border-slate-200 bg-white p-5">
        <div className="flex items-center justify-between gap-2">
          <h2 className="text-lg font-semibold">Dataset &amp; schema</h2>
          <button type="button" className="text-blue-700 hover:underline" onClick={() => { update(edit(initial)); setPrevious(undefined); }}>Reset example</button>
        </div>
        <div className="grid gap-3 sm:grid-cols-2">
          {(['values', 'units', 'sorts'] as const).map(key => <label key={key} className={'space-y-1 ' + (key === 'sorts' ? 'sm:col-span-2' : '')}>
            <span className="block font-medium">{{ values: 'value · integers', units: 'Licensed units', sorts: 'Sorts · general to specific' }[key]}</span>
            <input className={inputStyle} value={draft[key]} onChange={e => update({ [key]: e.target.value })} />
          </label>)}
        </div>
        <p className="text-xs leading-5 text-slate-600">Separate entries with commas. The seed unit is <code>count</code>. For an untyped Model, clear Sorts, Provides and Requires.</p>
        {previous && <p className="break-words rounded-md bg-teal-50 p-3 text-xs leading-5 text-teal-950">
          Last fit in this editor · {previous.units.join(', ')} · {previous.sorts.join(' → ') || 'untyped'}. Analyze again to compare schemas.
        </p>}
        <div className="space-y-2 border-t border-slate-200 pt-4">
          <h2 className="text-lg font-semibold">Additive Features</h2>
          <p className="leading-5 text-slate-600">Left names a column. Right adds an integer or another column. Requires applies to each input from another Feature.</p>
        </div>
        <div className="space-y-3">
          {draft.features.map((feature, i) => <div key={i} className="grid grid-cols-2 items-end gap-2 rounded-lg bg-slate-50 p-3 sm:grid-cols-3 lg:grid-cols-2 xl:grid-cols-3">
            {fields.map(field => <label key={field} className="min-w-0 space-y-1">
              <span className="block text-xs font-medium capitalize">{field}</span>
              <input id={field + '-' + i} aria-label={field + ' ' + (i + 1)} className={inputStyle} value={feature[field]} placeholder={field === 'provides' || field === 'requires' ? 'optional' : ''}
                onChange={e => update({ features: draft.features.map((f, j) => i === j ? { ...f, [field]: e.target.value } : f) })} />
            </label>)}
            <button type="button" aria-label={'Remove Feature ' + (i + 1)} disabled={draft.features.length === 1}
              className="col-span-full justify-self-end text-xs text-slate-600 hover:text-rose-800 disabled:opacity-40"
              onClick={() => update({ features: draft.features.filter((_, j) => j !== i) })}>Remove</button>
          </div>)}
          <button type="button" className={secondary} disabled={draft.features.length >= 16}
            onClick={() => update({ features: [...draft.features, { name: '', left: 'value', right: '1', unit: 'count', provides: '', requires: '' }] })}>+ Add Feature</button>
        </div>
      </fieldset>
      <aside id="analysis" className="min-w-0 rounded-xl border border-slate-200 bg-white [overflow-wrap:anywhere]">
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-200 p-5">
          <code className="text-xs font-semibold text-teal-800">shell.analytics.sml</code>
          <button type="button" disabled={!enabled || pending} onClick={() => submit()}
            className="rounded-lg bg-blue-700 px-4 py-2 font-semibold text-white hover:bg-blue-800 disabled:opacity-50">
            {pending ? 'Working…' : ready ? 'Run Model' : 'Analyze Model'}
          </button>
        </div>
        <button type="button" onClick={showDesigner} className="px-5 py-3 font-medium text-blue-700 hover:underline">
          {visible ? 'Return to GQL designer ↑' : 'Query this Model →'}
        </button>
        {error && <p role="alert" className="p-5 text-rose-800">{error}</p>}
        {evidence ? <Results evidence={evidence} /> : <div className="space-y-3 p-5 leading-6">
          <h2 className="text-lg font-semibold">Inspect the Plan before Fit</h2>
          <p>Analyze the Model to see how the Kernel orders Features and checks their dependencies. Run it to see the columns that survive.</p>
          <p className="rounded-lg bg-teal-50 p-4 text-teal-950">Try the example, then change what <code>citations</code> provides from <code>CitationCount</code> to <code>Quantity</code>. Which Features can still run?</p>
        </div>}
      </aside>
    </div>
  </main>;
}
