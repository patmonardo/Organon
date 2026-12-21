'use client';

import { useState } from 'react';
import { DoctrineHelp } from './doctrine';
import type { doctrineReading } from '@model/doctrine';
import {
  ArrowDownTrayIcon, ArrowPathIcon, ArrowUpTrayIcon, CodeBracketIcon,
  CubeIcon, RectangleStackIcon, ShareIcon,
} from '@heroicons/react/24/outline';
import clsx from 'clsx';
import { formContext, formTrace, type FormReflection } from '@organon/model/sdsl/form-reflection';
import { openFormResponse, referralContext, referralEvidence } from '@controller/forms';
import type { ContactReferrals, FormSources, ReferralRun } from '@model/forms';
import { IrInspector, type IrSection } from './ir-inspector';

function Coordinate({ label, value }: { label: string; value: string }) {
  return (
    <div className="grid grid-cols-[5.5rem_minmax(0,1fr)] items-baseline gap-2 py-3 text-sm">
      <dt className="font-medium text-slate-600">{label}</dt>
      <dd className="break-words font-mono text-xs leading-5">{value || '—'}</dd>
    </div>
  );
}

function ReferralEvidence({ run }: { run: ReferralRun }) {
  const { preview, form, scores } = run;
  const task = preview.task;
  const judgment = form.run_report.returnJudgment;
  const maximum = Math.max(...(scores ?? []).map(row => row.score), Number.EPSILON);
  if (!task) return null;
  const mode = task.gdsl.components?.[0]?.mode;
  return (
    <section aria-label="Contact referrals" className={clsx('grid gap-6 rounded-xl border border-slate-200 p-5',
      scores && 'lg:grid-cols-2')}>
      <div>
        <h3 className="font-semibold">Who receives the most influential referrals?</h3>
        <p className="mt-1 text-sm text-slate-600">
          GraphFrame selected {task.nodeCount} synthetic contacts and {task.relationshipCount} directed referrals.
        </p>
        <p className="mt-3 text-sm">
          TaskFrame ran the {task.stages.length}-stage PageRank plan{mode && ' in ' + mode + ' mode'}.
          {' '}The job {form.task_job_receipt?.state}.
        </p>
        {judgment?.satisfied && <p className="mt-3 text-sm text-teal-800">
          AppFrame received the job receipt. No named output was requested, and the Form accepted the return.
        </p>}
        {judgment?.missingEvidenceKinds.includes('dataset_artifact') && <p className="mt-3 text-sm text-amber-900">
          The job receipt confirmed a named graph. The Form also required a Dataset artifact, so AppFrame
          returned a failed evaluation.
        </p>}
      </div>
      {scores && <figure>
        <figcaption className="mb-3 text-sm font-medium">PageRank read from {task.outputGraphName}</figcaption>
        <ol className="space-y-2 text-sm">
          {scores.map(({ name, score }) => (
            <li key={name} className="grid grid-cols-[3rem_1fr_3.5rem] items-center gap-3">
              <span>{name}</span>
              <div className="h-2 rounded-full bg-slate-100" aria-hidden="true">
                <div className="h-full rounded-full bg-teal-600" style={{ width: score / maximum * 100 + '%' }} />
              </div>
              <span className="text-right tabular-nums">{score.toFixed(3)}</span>
            </li>
          ))}
        </ol>
      </figure>}
    </section>
  );
}

function PrincipleAndEffect({ form }: { form: FormReflection }) {
  const [index, setIndex] = useState(0);
  const forms = form.pre_eval.given_forms;
  const effect = forms[index];
  const application = form.contract.application_forms.find(item => item.name === effect?.application_form);
  const { shape, context, morph } = form.contract.form;
  const logic = form.linked_form?.linkReport.logicBinding;
  const optional = new Set(shape.optional_fields);
  const names = new Set([...shape.required_fields, ...optional, ...Object.keys(shape.type_constraints)]);
  const fields = Array.from(names, name => {
    const type = Object.hasOwn(shape.type_constraints, name) ? shape.type_constraints[name] : '';
    return name + (optional.has(name) ? '?' : '') + (type ? ': ' + type : '');
  });
  return (
    <section aria-label="GivenForm" className="overflow-hidden rounded-xl border border-slate-200">
      <div className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-200 px-5 py-4">
        <h3 className="text-lg font-semibold">GivenForm</h3>
        {effect && <div className="flex flex-wrap items-center gap-2 text-sm text-slate-600">
          <span>ApplicationForm</span>
          {forms.length > 1 ? (
            <select className="max-w-full rounded-md border-slate-300 py-1 text-sm" aria-label="ApplicationForm"
              value={index} onChange={event => setIndex(Number(event.target.value))}>
              {forms.map((entry, i) => <option value={i} key={i}>{entry.application_form}</option>)}
            </select>
          ) : <strong className="break-all text-slate-900">{effect.application_form}</strong>}
        </div>}
      </div>
      <div className="grid divide-y divide-slate-200 lg:grid-cols-2 lg:divide-x lg:divide-y-0">
        <section className="min-w-0 p-5">
          <h4 className="flex items-center gap-2 font-semibold text-blue-800">
            <CubeIcon className="h-5 w-5" />PureForm
          </h4>
          <p className="mt-1 text-xs text-slate-500">GDSL principle · {form.contract.gdsl.name}
            {logic && ' · ' + logic.name + (logic.version ? ' ' + logic.version : '')}
          </p>
          <dl className="mt-3 divide-y divide-slate-100">
            <Coordinate label="Shape" value={fields.join(', ') || 'No fields declared'} />
            <Coordinate label="Context" value={context.runtime_strategy} />
            <Coordinate label="Morph" value={morph.patterns.join(' → ')} />
          </dl>
          {Object.entries(shape.validation_rules).map(([name, rule]) =>
            <p className="text-xs" key={name}>{name} · {rule}</p>)}
          {context.dependencies.length > 0 && <p className="text-xs">Depends on {context.dependencies.join(', ')}</p>}
          {context.conditions.length > 0 && <p className="text-xs">Conditions · {context.conditions.join(' · ')}</p>}
          {context.execution_order.length > 0 && <p className="text-xs">Order · {context.execution_order.join(' → ')}</p>}
        </section>
        <section className="min-w-0 p-5">
          <h4 className="flex items-center gap-2 font-semibold text-teal-800">
            <RectangleStackIcon className="h-5 w-5" />Principled effect
          </h4>
          {effect ? <>
            <p className="mt-1 text-xs text-slate-500">SDSL projection{application && ' · ' + application.domain}</p>
            <dl className="mt-3 divide-y divide-slate-100">
              <Coordinate label="Entity" value={effect.effect_entity} />
              <Coordinate label="Property" value={effect.effect_property} />
              <Coordinate label="Aspect" value={effect.effect_aspect} />
            </dl>
            {application?.features.map((feature, i) => <span key={i}
              className="mr-1 inline-block max-w-full rounded-md bg-teal-50 px-2 py-1 font-mono text-xs text-teal-800">
              {feature}
            </span>)}
          </> : <p className="mt-4 text-sm text-slate-600">No application projection recorded.</p>}
        </section>
      </div>
      <div className="flex flex-wrap items-center justify-between gap-2 border-t border-slate-200 bg-slate-50 px-5 py-3 text-sm">
        <h4 className="font-medium">Monadic evaluation{effect && ' · ' + effect.application_form}</h4>
        <strong>{effect?.monadic_evaluation ?? form.evaluation_slot.state}</strong>
      </div>
    </section>
  );
}

function RunEvidence({ form }: { form: FormReflection }) {
  const { run_report: report, task_job_receipt: job, organic_unity: unity } = form;
  const judgment = report.returnJudgment;
  return (
    <section className="rounded-xl border border-slate-200">
      <div className="p-5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h3 className="font-semibold">Run evidence</h3>
          <span className="font-mono text-xs text-slate-500">{report.runId}</span>
        </div>
        <dl className="mt-4 grid grid-cols-2 gap-4 text-sm lg:grid-cols-4">
          {[
            ['Form evaluation', form.evaluation_slot.state],
            ['Task job', job?.state ?? 'No receipt'],
            ['Organic unity', unity.status],
            ['Return judgment', judgment ? judgment.satisfied ? 'Satisfied' : 'Unsatisfied' : 'None recorded'],
          ].map(([label, value]) => (
            <div key={label}>
              <dt className="text-xs text-slate-500">{label}</dt>
              <dd className="mt-1 font-medium first-letter:uppercase">{value}</dd>
            </div>
          ))}
        </dl>
        {unity.reasons.map((reason, i) => <p key={i} className="mt-2 text-sm">{reason}</p>)}
        {judgment && <p className="mt-3 text-sm">{judgment.rationale}</p>}
        {!!judgment?.missingEvidenceKinds.length && <p className="mt-2 text-sm text-amber-900">
          Missing evidence · {judgment.missingEvidenceKinds.join(', ')}
        </p>}
      </div>
      <details className="border-t border-slate-200 px-5 py-3 text-sm">
        <summary className="cursor-pointer font-medium">Operation receipts · {form.operation_receipts.length}</summary>
        <p className="mt-3 font-mono text-xs text-slate-600">Form · {report.linkedFormId}</p>
        {job && <p className="mt-1 font-mono text-xs text-slate-600">Job · {job.jobId}</p>}
        <ol className="mt-3 divide-y divide-slate-100">
          {form.operation_receipts.map(receipt => (
            <li key={receipt.operationSequence} className="flex items-baseline justify-between gap-3 py-2">
              <div className="min-w-0">
                <span className="capitalize">{receipt.operation.replaceAll('_', ' ')}</span>
                <span className="ml-2 font-mono text-xs text-slate-500">{receipt.evidenceKind}</span>
              </div>
              <span className="text-xs text-slate-600">{receipt.status}</span>
            </li>
          ))}
        </ol>
      </details>
    </section>
  );
}

function formSections(form: FormReflection, run?: ReferralRun, sources?: FormSources) {
  const sections: IrSection[] = [];
  if (sources && run) {
    sections.push(
      { label: 'Record SDSL', description: 'Current Contact Model, Features and controller Plans in the Dashboard.',
        value: sources.contact.specification },
      { label: 'Program', description: 'Current GDSL and MVC declarations shared with the Contact CLI. Select Contract to compare the recorded result.',
        value: sources.contact.program },
    );
  } else if (sources) {
    sections.push({ label: 'Program', description: 'PageRank program from the recorded request.', value: sources.pageRank });
  }
  sections.push({ label: 'Contract', description: 'FormServer contract as retained in this response.', value: form.contract });
  if (run) sections.push({ label: 'AppFrame', description: 'Recorded preview with the logic binding and compiled GDSL components.',
    value: run.preview });
  if (form.linked_form) sections.push({ label: 'Linker', description: 'Link report and VM operations retained by this recording.',
    value: form.linked_form });
  sections.push(
    { label: 'Evaluation', description: 'Application projections, operation receipts, job and return judgment.',
      value: {
        pre_eval: form.pre_eval, evaluation_slot: form.evaluation_slot, operation_receipts: form.operation_receipts,
        task_job_receipt: form.task_job_receipt, organic_unity: form.organic_unity, run_report: form.run_report,
      } },
    { label: 'Fact trace', description: 'Events used to build the Agent context, including their origin and identity.',
      value: formTrace(form, run ? referralEvidence(run) : []) },
  );
  return sections;
}

function FormInspector({ form, run, sources, local }: {
  form: FormReflection;
  run?: ReferralRun;
  sources?: FormSources;
  local: boolean;
}) {
  return (
    <section aria-labelledby="form-inspector" className="space-y-5">
      <h2 id="form-inspector" className="text-xl font-semibold">Form Inspector</h2>
      <IrInspector title="GDSL / SDSL IR"
        source={(local ? 'Local response' : 'Recorded evaluation') + ' · ' + form.run_report.runId}
        sections={formSections(form, run, local ? undefined : sources)} />
      {run && <ReferralEvidence run={run} />}
      <PrincipleAndEffect form={form} />
      <RunEvidence form={form} />
    </section>
  );
}

export function FormsView({ example, reading, study, sources, initial = 'original' }: {
  initial?: keyof ContactReferrals | 'original';
  example: FormReflection;
  reading?: ReturnType<typeof doctrineReading>;
  study?: ContactReferrals;
  sources?: FormSources;
}) {
  const [selection, setSelection] = useState<keyof ContactReferrals | 'original'>(initial);
  const [local, setLocal] = useState<{ form: FormReflection; name: string }>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [json, setJson] = useState('');
  const run = !local && selection !== 'original' ? study?.[selection] : undefined;
  const form = local?.form ?? run?.form ?? example;
  const { graph, run_report: report } = form;
  const disposition = report.terminalDisposition;
  async function open(file: File) {
    setBusy(true);
    setError('');
    try {
      setLocal({ form: await openFormResponse(file), name: file.name });
      setJson('');
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Unable to read the selected file.');
    } finally {
      setBusy(false);
    }
  }

  return (
    <main className="mx-auto max-w-6xl space-y-5 [overflow-wrap:anywhere]">
      <header className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Form Manager</h1>
          <p className="mt-1 text-sm text-slate-600">Choose a recorded run or open a FormServer response.</p>
        </div>
        <div className="flex flex-wrap items-center gap-3 text-sm">
          {reading && <DoctrineHelp reading={reading} />}
          <button type="button" aria-pressed={!!json} className="flex items-center gap-1.5 text-blue-700 hover:underline"
            onClick={() => setJson(json ? '' : JSON.stringify(
              run ? referralContext(run) : formContext(form, local ? 'file' : 'example'), null, 2))}>
            <CodeBracketIcon className="w-4" />{json ? 'Form Inspector' : 'Agent context'}
          </button>
          <label className="flex cursor-pointer items-center gap-2 rounded-lg border px-3 py-2 hover:bg-slate-50 focus-within:ring-2">
            <ArrowUpTrayIcon className="w-4" />{busy ? 'Reading…' : 'Open JSON'}
            <input type="file" accept=".json,application/json" className="sr-only" disabled={busy}
              aria-label="Open JSON" onChange={event => {
                const file = event.target.files?.[0];
                event.target.value = '';
                if (file) void open(file);
              }} />
          </label>
        </div>
      </header>
      {study && !local && <div role="group" aria-label="Recorded runs" className="flex flex-wrap gap-2 text-sm">
        {([['original', 'PageRank'], ['ephemeral', 'Contact · In memory'], ['published', 'Contact · Named graph']] as const)
          .map(([id, label]) => <button key={id} type="button" disabled={busy} aria-pressed={selection === id}
            className={clsx('rounded-lg px-3 py-2 font-medium', selection === id
              ? 'bg-blue-700 text-white' : 'bg-slate-100 text-slate-700 hover:bg-slate-200')}
            onClick={() => {
              setSelection(id);
              setJson('');
              setError('');
              const url = new URL(window.location.href);
              if (url.pathname === '/forms') {
                if (id === 'original') url.searchParams.delete('run');
                else url.searchParams.set('run', id);
                window.history.replaceState(null, '', url);
              }
            }}>{label}</button>)}
      </div>}
      {error && <p role="alert" className="rounded-lg bg-amber-50 p-3 text-sm text-amber-950">{error}</p>}
      <section className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-blue-100 bg-blue-50 p-5">
        <div className="flex min-w-0 items-center gap-3">
          <ShareIcon className="hidden w-8 shrink-0 text-blue-700 sm:block" />
          <div>
            <p className="text-xs text-blue-800">{local ? 'Local file · ' + local.name : 'Recorded example · PageRank'}</p>
            <h2 className="mt-1 font-semibold">{graph.name}</h2>
            <p className="mt-1 text-xs tabular-nums text-slate-600">{graph.nodes} nodes · {graph.links} links</p>
          </div>
        </div>
        <div className="flex flex-wrap items-center gap-3">
          {local && <button type="button" className="flex gap-1 text-sm text-blue-800" disabled={busy}
            onClick={() => { setLocal(undefined); setJson(''); setError(''); }}>
            <ArrowPathIcon className="w-4" />Show example
          </button>}
          <span className={clsx('rounded-full px-3 py-1 text-xs font-medium first-letter:uppercase',
            disposition === 'succeeded' ? 'bg-emerald-100 text-emerald-900' :
            disposition === 'running' ? 'bg-blue-100 text-blue-900' : 'bg-amber-100 text-amber-900')}>
            {disposition.replaceAll('_', ' ')}
          </span>
        </div>
      </section>
      {json ? <section aria-labelledby="agent-context">
        <h2 id="agent-context" className="mb-3 text-xl font-semibold">Agent context</h2>
        <a className="mb-3 inline-flex items-center gap-1 text-sm text-blue-700" download="form-context.json"
          href={'data:application/json;charset=utf-8,' + encodeURIComponent(json)}>
          <ArrowDownTrayIcon className="w-4" />Download Agent context
        </a>
        <pre className="max-h-[60vh] overflow-auto rounded-xl bg-slate-900 p-5 text-xs leading-5 text-slate-100">{json}</pre>
      </section> : <FormInspector key={`${local ? 'local' : selection}-${report.runId}`}
        form={form} run={run} sources={sources} local={!!local} />}
      <p className="text-xs text-slate-500">Open a form_eval.evaluate response up to 4 MiB. Files stay in this browser.</p>
    </main>
  );
}
