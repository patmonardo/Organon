import Link from 'next/link';
import { useEffect, useState, useTransition } from 'react';
import { previewFormDB } from '@/(controller)/baseframe/actions';
import { formPillars } from '@organon/logic/dist/schema/form-trace.js';
import { original, openSdsl, storageKey, diagnostic, type SdslStudy } from '@/data/logic/sdsl';
import { formDBPairs, formDBQueries, formDBStudy, inspectPillar, pillarLabel, type Pillar } from '@/data/baseframe/formdb';
import type { BaseFrameInput } from './index';
import { Choices } from './choices';
import { Query } from './gql';

function GivenForm({ source }: { source: SdslStudy }) {
  const [active, select] = useState<Pillar>('context');
  const [mode, setMode] = useState<'record' | 'program'>('record');
  const reading = inspectPillar(active, source.program);
  const [pending, start] = useTransition();
  const [trace, show] = useState<Awaited<ReturnType<typeof previewFormDB>>>();
  const [error, fail] = useState(false);

  function preview() {
    show(undefined);
    fail(false);
    start(async () => {
      try {
        show(await previewFormDB(source === original ? undefined : source.spec));
      } catch { fail(true); }
    });
  }

  function row(side: 'principleStage' | 'lawStage') {
    return <div className="grid grid-cols-3 gap-4 sm:gap-8">
      {formDBPairs.map((pair, i) => {
        const stage = pair[side];
        const pillar = pillarLabel(stage);
        const style = active === stage ? 'border-indigo-700 bg-indigo-700 text-white shadow-sm'
          : reading.counterpart === stage ? 'border-indigo-400 bg-indigo-50 text-indigo-900'
          : 'border-slate-300 bg-white text-slate-800 hover:border-indigo-400';
        return <div key={stage} className="relative flex min-w-0">
          <button type="button" aria-pressed={active === stage} onClick={() => select(stage)}
            className={'w-full rounded-lg border px-1 py-3 text-center transition-colors ' + style}>
            <span className="block text-sm font-semibold sm:text-base">{pillar.title}</span>
            <span className="mt-1 block text-xs leading-4 opacity-90">{pillar.name}</span>
          </button>
          {i + 1 < formDBPairs.length && <span aria-hidden className="absolute left-full top-1/2 w-4 -translate-y-1/2 text-center text-slate-500 sm:w-8 sm:text-xl">→</span>}
        </div>;
      })}
    </div>;
  }
  return <section aria-label="GivenForm" className="grid overflow-hidden rounded-xl border border-slate-200 bg-white @4xl/studio:grid-cols-[1.3fr_1fr]">
    <div className="min-w-0 p-3 sm:p-5">
      <h3 className="mb-2 text-xs font-semibold uppercase tracking-wider text-slate-500">Principle</h3>
      {row('principleStage')}
      <div aria-hidden className="grid grid-cols-3 gap-4 text-center text-xl sm:gap-8">
        {formDBPairs.map(pair => <span key={pair.principleStage}
          className={active === pair.principleStage || active === pair.lawStage ? 'text-indigo-700' : 'text-slate-400'}>↓</span>)}
      </div>
      {row('lawStage')}
      <h3 className="mt-2 text-xs font-semibold uppercase tracking-wider text-slate-500">Law · Principled Effect</h3>
      <p aria-live="polite" className="mt-4 border-l-2 border-indigo-500 pl-3 text-sm leading-6 text-slate-700">
        {reading.reason[0].toUpperCase() + reading.reason.slice(1)}.
      </p>
    </div>
    <div className="min-w-0 border-slate-200 bg-slate-50 p-4 @4xl/studio:border-l">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h3 className="font-semibold">{reading.title}</h3>
        <Choices label="Pillar view" options={{ record: 'Record', program: 'GDSL' }} value={mode} select={setMode} />
      </div>
      <p className="my-2 font-mono text-xs text-indigo-800">{reading.key} → {reading.binding}</p>
      <pre key={active + mode} aria-label="Pillar details" className="h-48 overflow-auto rounded-lg bg-slate-950 p-3 text-xs leading-5 text-slate-100">
        {mode === 'record' ? reading.record : reading.projection}
      </pre>
    </div>
    <div className="flex flex-wrap items-center gap-3 border-t border-slate-200 p-4 text-sm @4xl/studio:col-span-2">
      <button type="button" disabled={pending} onClick={preview}
        className="rounded-lg bg-blue-700 px-4 py-2 font-semibold text-white hover:bg-blue-800 disabled:opacity-60">
        {pending ? 'Preparing…' : 'Preview in Kernel'}
      </button>
      <span role="status" className="text-slate-600">
        {error ? 'Could not verify the six references. Check the Kernel connection and FormDB support.'
          : trace ? <>Six Pillars verified · SDSL {trace.binding.name} · Evaluation {trace.row.monadic_evaluation} · <code>{formPillars[active].trace} = {trace.row[formPillars[active].trace]}</code></>
          : 'Compare the Kernel trace with the six IDs declared by Logic.'}
      </span>
    </div>
  </section>;
}

export function FormDBStudy({ model }: { model: BaseFrameInput }) {
  const [local, setLocal] = useState<SdslStudy | string>();
  useEffect(() => {
    if (!model.localSdsl) return;
    try {
      const saved = localStorage.getItem(storageKey);
      setLocal(saved ? openSdsl(JSON.parse(saved)) : 'Save the SDSL in Logic to open it here.');
    } catch (error) { setLocal(diagnostic(error)); }
  }, [model.localSdsl]);
  if (model.localSdsl && (!local || typeof local === 'string')) return <p role="status">
    {local || 'Opening the local SDSL…'} <Link className="text-blue-700" href="/logic?view=sdsl">Edit in Logic →</Link>
  </p>;
  return <Study model={model} source={model.localSdsl && typeof local === 'object' ? local : original} />;
}

function Study({ model, source }: { model: BaseFrameInput; source: SdslStudy }) {
  const [view, choose] = useState<keyof typeof formDBQueries>(model.sdsl ? 'species' : 'pillars');
  const { spec: species, schema: dataModel, program: formDBProgram } = source;
  let study;
  try { study = formDBStudy(view, source); }
  catch (error) { return <p role="alert">BaseFrame · {diagnostic(error)} <Link href="/logic?view=sdsl">Edit in Logic →</Link></p>; }
  return <div className="space-y-4">
    <div className="flex flex-wrap items-center justify-between gap-3">
      <h2 className="text-xl font-semibold">FormDB · Supplier contact</h2>
      <Choices label="FormDB query" options={formDBQueries} value={view} select={choose} />
    </div>
    <div className="flex flex-wrap items-center justify-between gap-2 text-sm text-slate-600">
      <span>{source === original ? 'Example' : 'Local copy'} · {species.title} · <code>{species.id}</code></span>
      <Link className="font-semibold text-blue-700 hover:underline" href="/logic?view=sdsl">Edit SDSL in Logic →</Link>
    </div>
    <GivenForm source={source} />
    <p className="max-w-4xl text-sm leading-6 text-slate-600">
      {view === 'pillars' && 'Follow Shape → Context → Morph, cross to Aspect and trace the Law back through Property to Entity. Each Link belongs to the same GivenForm.'}
      {view === 'correspondence' && 'Read the three correspondences declared by Logic. Select a row after collection to inspect both Pillars and the Link between them.'}
      {view === 'species' && 'Follow the Shape to its SDSL declaration, then follow each Model to its Features.'}
      {view === 'fields' && 'Inspect the fields under Shape. The graph contains the Form definition and leaves supplier values in the application.'}
      {' '}Collect checks the graph against the declaration. It does not evaluate the Form.
    </p>
    <details open={view === 'species'} className="rounded-lg border border-slate-200 bg-white p-4 text-sm">
      <summary className="cursor-pointer font-semibold">
        SDSL · {species.classification.genus} → {species.classification.species} · Model Data
      </summary>
      <p className="my-3 text-slate-600">
        <code>{species.id}</code> declares {species.features.length} Features and {species.plans?.length ?? 0} Plans.
      </p>
      <div className="grid min-w-0 gap-4 @4xl/studio:grid-cols-2">
        {Object.entries({ 'FormDB declaration': JSON.stringify(species, null, 2), 'Generated Prisma schema': dataModel ?? source.modelError ?? 'This SDSL does not request Model Data.' }).map(([label, text]) =>
          <div key={label} className="min-w-0">
            <h3 className="mb-2 font-semibold">{label}</h3>
            <pre aria-label={label} className="h-80 overflow-auto rounded-lg bg-slate-950 p-3 text-xs leading-5 text-slate-100">{text}</pre>
          </div>)}
      </div>
    </details>
    <details className="rounded-lg border border-slate-200 bg-white p-4 text-sm">
      <summary className="cursor-pointer font-semibold">GivenForm · GDSL Program (TSJSON)</summary>
      <p className="mt-3 text-slate-600">The Application Form names all six Pillars. This example declares only
        <code> form.return</code>. Email normalization remains a description in Logic.</p>
      <pre className="mt-3 max-h-96 overflow-auto rounded-lg bg-slate-950 p-4 text-xs text-slate-100">
        {JSON.stringify(formDBProgram, null, 2)}
      </pre>
    </details>
    <Query editor="FormDB" key={view} name={'formdb-' + view} model={model} study={study} summary={study.title} />
  </div>;
}
