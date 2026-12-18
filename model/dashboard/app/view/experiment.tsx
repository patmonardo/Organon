'use client';

import Link from 'next/link';
import { useState } from 'react';
import { ArrowRightIcon, PlusIcon, XMarkIcon } from '@heroicons/react/24/outline';
import { featureForm, modelGraphName } from '@organon/model/sdsl/analytics-sml';
import { draftMatrix, RecognitionStudy, rules, type RecognitionReceipt, type Rule } from '@organon/model/sdsl/recognition';
import { runExperiment } from '@controller/experiment';
import type { ExperimentEvidence } from '@model/experiment';
import { IrInspector } from './ir-inspector';

const label = { lowercase: 'Lowercase', strip_period: 'Strip period', trim: 'Trim spaces' };
const operation = { lowercase: 'lowercasing', strip_period: 'removing a final period', trim: 'trimming whitespace' };
const short = { lowercase: 'Case', strip_period: 'Period', trim: 'Trim' };
const panel = 'min-w-0 rounded-xl border border-slate-200 bg-white';
const input = 'min-w-0 w-full rounded-md border border-slate-300 px-2 py-2 font-mono text-sm focus:outline-teal-600';
const title = 'text-base font-semibold tracking-tight';
type Run = RecognitionReceipt['experiment'];

function Editor({ study, update }: { study: RecognitionStudy; update: (study: RecognitionStudy) => void }) {
  const { tokens, test } = study;
  function change(rule: Rule, setting: RecognitionStudy['rules'][Rule]) {
    const next = { ...study.rules, [rule]: setting };
    const hypothesis = next[test] === 'vary' ? test : rules.find(r => next[r] === 'vary');
    if (hypothesis) update({ ...study, test: hypothesis, rules: next });
  }
  return <>
    <div className="space-y-3">
      <h2 className={title}>Factors</h2>
      {rules.map(rule => <div key={rule} className="flex flex-wrap items-center justify-between gap-1">
        <span className="font-medium">{label[rule]}</span>
        <div role="group" aria-label={label[rule]} className="flex gap-0.5 rounded-lg bg-slate-100 p-1 text-xs font-medium">
          {(['off', 'on', 'vary'] as const).map(value =>
            <button type="button" key={value} aria-pressed={study.rules[rule] === value}
              disabled={value !== 'vary' && rule === test && rules.every(r => r === rule || study.rules[r] !== 'vary')}
              className={'rounded-md px-3 py-1.5 capitalize disabled:opacity-40 ' + (study.rules[rule] === value
                ? 'bg-white text-teal-800 shadow-sm ring-1 ring-slate-200' : 'text-slate-600 hover:text-slate-950')}
              onClick={() => change(rule, value)}>{value}</button>)}
        </div>
      </div>)}
      <p className="text-xs leading-5 text-slate-600">Choose Vary to test both levels. The Plan applies enabled rules in order, trimming whitespace, lowercasing and removing one final period.</p>
      <label className="flex flex-wrap items-center justify-between gap-2 border-t border-slate-200 pt-3">
        <span className="font-medium">Test invariance under</span>
        <select className="rounded-md border border-slate-300 bg-white pl-3 pr-9 py-2 text-sm" value={test}
          onChange={e => update({ ...study, test: e.target.value as Rule })}>
          {rules.filter(r => study.rules[r] === 'vary').map(r => <option key={r} value={r}>{label[r]}</option>)}
        </select>
      </label>
    </div>
    <div className="space-y-3 border-t border-slate-200 pt-4">
      <div className="flex items-center justify-between">
        <h2 className={title}>Token occurrences</h2>
        <button type="button" disabled={tokens.length >= 24} className="inline-flex items-center gap-1 font-medium text-blue-700 disabled:opacity-50"
          onClick={() => update({ ...study, tokens: [...tokens, { token: '', spelling: '', expected: '' }] })}>
          <PlusIcon className="size-4" /> Add token
        </button>
      </div>
      <div className="grid grid-cols-[repeat(3,minmax(0,1fr))_1.5rem] items-center gap-1.5">
        {['Token ID', 'Spelling', 'Expected'].map(s => <span key={s} className="text-xs font-medium text-slate-600">{s}</span>)}<span />
        {tokens.map((t, i) => <div key={i} className="contents">
          {(['token', 'spelling', 'expected'] as const).map(k =>
            <input key={k} className={input} spellCheck={false} maxLength={64} aria-label={(k === 'token' ? 'Token ID' : k) + ' ' + (i + 1)}
              value={t[k]} onChange={e => update({ ...study, tokens: tokens.map((row, j) => i === j ? { ...row, [k]: e.target.value } : row) })} />)}
          <button type="button" aria-label={'Remove token ' + (i + 1)} disabled={tokens.length === 1}
            onClick={() => update({ ...study, tokens: tokens.filter((_, j) => j !== i) })}
            className="text-slate-500 hover:text-rose-800 disabled:opacity-30"><XMarkIcon className="size-5" /></button>
        </div>)}
      </div>
      <p className="text-xs leading-5 text-slate-600">Each ID follows one occurrence through every trial. Correct means an exact match with Expected.</p>
    </div>
  </>;
}

function Matrix({ study, evidence }: { study: RecognitionStudy; evidence?: ExperimentEvidence }) {
  const trials = evidence?.review.trials ?? draftMatrix(study);
  const run = evidence?.receipt?.experiment;
  return <div className="space-y-3">
    <div className="flex flex-wrap items-center justify-between gap-2">
      <h2 className={title}>Trial matrix</h2>
      <span className="text-xs font-medium text-slate-600">{trials.length} trials × {study.tokens.length} {study.tokens.length === 1 ? 'token' : 'tokens'}</span>
    </div>
    <table className="w-full table-fixed text-center text-xs tabular-nums">
      <thead><tr className="bg-slate-100 text-slate-600">
        <th className="rounded-l-md py-2">Trial</th>
        {rules.map(r => <th key={r} className={r === study.test ? 'bg-teal-100 text-teal-950' : ''}>{short[r]}</th>)}
        <th className="rounded-r-md">Correct</th>
      </tr></thead>
      <tbody>{trials.map(({ settings }, i) => <tr key={i} className="border-b border-slate-100">
        <th scope="row" className="py-2 font-mono font-medium">{i}</th>
        {rules.map(r => <td className={r === study.test ? 'bg-teal-50' : ''} key={r}>
          <span className={'inline-flex items-center gap-1 ' + (settings[r] ? 'font-semibold text-teal-800' : 'text-slate-500')}>
            <span className={'hidden size-2 rounded-full border sm:block ' + (settings[r] ? 'border-teal-700 bg-teal-700' : 'border-slate-400')} />
            {settings[r] ? 'On' : 'Off'}
          </span>
        </td>)}
        <td className="font-semibold">{run ? run.observations[i].filter(row => row.correct).length + ' / ' + study.tokens.length : '—'}</td>
      </tr>)}</tbody>
    </table>
    {evidence ? <details className="text-xs text-slate-600">
      <summary className="cursor-pointer font-medium text-teal-800">Inspect Feature admissions by trial</summary>
      {evidence.review.trials.map((t, i) => <p className="mt-2 break-words" key={i}>{i} · {t.admitted.join(', ')}</p>)}
    </details> : <p className="text-xs leading-5 text-slate-600">The highlighted column varies within each pair. Review checks every combination before the Kernel computes a response.</p>}
  </div>;
}

function Effects({ run }: { run: Run }) {
  const changes = run.comparisons.filter(c => c.changed).length;
  return <div className={panel + ' space-y-4 p-4 sm:p-5'}>
    <div className="flex flex-wrap items-center justify-between gap-2">
      <h2 className={title}>Invariance · {run.verdict}</h2>
      <a href="#pairs" className="font-medium text-blue-700 hover:underline">{changes} of {run.comparisons.length} pairs changed ↓</a>
    </div>
    <div className="space-y-2 border-t border-slate-200 pt-3">
      <h3 className="font-medium">Effects on accuracy</h3>
      {run.effects.map(({ factors, estimate }) =>
        <div key={factors.join()} className="grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)_3.2rem] items-center gap-2 text-xs">
          <span>{factors.map(r => short[r]).join(' × ')}</span>
          <div className="relative h-4 rounded-sm bg-slate-100">
            <div className="absolute inset-y-0 left-1/2 w-px bg-slate-400" />
            <div className={'absolute inset-y-0.5 rounded-sm ' + (estimate < 0 ? 'bg-amber-600' : 'bg-teal-600')}
              style={{ left: (50 + Math.min(0, estimate) * 50) + '%', width: Math.abs(estimate) * 50 + '%' }} />
          </div>
          <span className="text-right font-mono">{estimate > 0 ? '+' : ''}{estimate.toFixed(3)}</span>
        </div>)}
      <p className="text-xs leading-5 text-slate-600">The scale runs from −1 to +1. Main effects average the change from off to on. A two-rule interaction is half the difference between those changes.</p>
    </div>
  </div>;
}

function Comparisons({ run }: { run: Run }) {
  const [onlyChanges, setOnlyChanges] = useState(false);
  const [selected, setSelected] = useState<number>();
  const groups = run.comparisons.filter(p => p.token === run.study.tokens[0].token);
  const visible = run.comparisons.filter(p => (selected === undefined || selected === p.from) && (!onlyChanges || p.changed));
  return <section id="pairs" className={panel + ' scroll-mt-4 space-y-3 p-4 sm:p-5'}>
    <div className="flex flex-wrap items-center justify-between gap-2">
      <h2 className={title}>Matched comparisons · {label[run.factor]}</h2>
      <label className="flex items-center gap-2"><input type="checkbox" className="rounded text-teal-700"
        checked={onlyChanges} onChange={e => setOnlyChanges(e.target.checked)} />Changes only</label>
    </div>
    <p className="text-xs text-slate-600">Each pair holds the other settings fixed. Quotation marks make spaces visible. The verdict covers these occurrences only.</p>
    {groups.length > 1 && <div role="group" aria-label="Compare trials" className="flex flex-wrap gap-2 text-xs">
      <button type="button" aria-pressed={selected === undefined} onClick={() => setSelected(undefined)}
        className="rounded-lg border border-slate-200 px-3 py-2 aria-pressed:border-teal-700 aria-pressed:bg-teal-50">All pairs</button>
      {groups.map(({ from, to }) => {
        const changes = run.comparisons.filter(p => p.from === from && p.changed);
        const gained = changes.filter(p => run.observations[to].some(row => row.token === p.token && row.correct)).length;
        return <button type="button" key={from} aria-pressed={selected === from} onClick={() => setSelected(from)}
          className="rounded-lg border border-slate-200 px-3 py-2 aria-pressed:border-teal-700 aria-pressed:bg-teal-50">
          <strong>{from} → {to}</strong> · {gained} gained · {changes.length - gained} lost
        </button>;
      })}
    </div>}
    <div className="max-h-96 overflow-auto">
      <table className="w-full text-left text-xs">
        <thead className="sticky top-0 bg-slate-100 text-slate-700"><tr>
          {['Trials', 'Token ID', 'Expected', 'Off', 'On', 'Recognition'].map(s => <th key={s} className="whitespace-nowrap px-3 py-2">{s}</th>)}
        </tr></thead>
        <tbody>{visible.map(({ token, from, to, changed }) => {
          const before = run.observations[from].find(t => t.token === token)!;
          const after = run.observations[to].find(t => t.token === token)!;
          const expected = run.study.tokens.find(t => t.token === token)!.expected;
          return <tr key={from + '-' + token} className="border-b border-slate-100">
            <td className="whitespace-nowrap px-3 py-2">{from} → {to}</td>
            <th scope="row" className="px-3 font-medium">{token}</th>
            <td className="whitespace-pre px-3 font-mono">{JSON.stringify(expected)}</td>
            {[before, after].map((t, i) => <td key={i} className="whitespace-pre px-3 font-mono">
              {JSON.stringify(t.candidate)} <span className={t.correct ? 'text-teal-700' : 'text-rose-700'}>{t.correct ? '✓' : '✗'}</span>
            </td>)}
            <td className={'px-3 font-medium ' + (!changed ? 'text-slate-500' : after.correct ? 'text-teal-700' : 'text-rose-700')}>
              {changed ? after.correct ? 'Gained' : 'Lost' : 'Unchanged'}
            </td>
          </tr>;
        })}</tbody>
      </table>
      {visible.length === 0 && <p className="p-3">No changes observed.</p>}
    </div>
  </section>;
}

export function ExperimentWorkbench({ initial, enabled }: { initial: RecognitionStudy; enabled: boolean }) {
  const [study, setStudy] = useState(initial);
  const [evidence, setEvidence] = useState<ExperimentEvidence>();
  const [pending, setPending] = useState(false);
  const [error, setError] = useState('');
  const valid = RecognitionStudy.safeParse(study).success;
  const run = evidence?.receipt?.experiment;
  const ready = evidence && !run;
  const changed = run?.comparisons.filter(p => p.changed);
  const effect = run?.effects.find(e => e.factors.length === 1 && e.factors[0] === study.test);
  function update(next: RecognitionStudy) {
    setStudy(next);
    setEvidence(undefined);
    setError('');
  }
  async function submit() {
    setPending(true);
    setError('');
    try {
      const response = await runExperiment({ study, action: ready ? 'evaluate' : 'preview' });
      if ('error' in response) {
        setEvidence(undefined);
        setError(response.error);
      } else setEvidence(response.result);
    } catch {
      setEvidence(undefined);
      setError('Lost contact with the Dashboard. Check Jobs before retrying.');
    } finally { setPending(false); }
  }
  return <main className="mx-auto max-w-6xl space-y-5 text-sm text-slate-900">
    <header className="flex flex-wrap items-end justify-between gap-3">
      <div>
        <p className="text-xs font-semibold uppercase tracking-widest text-teal-800">Doctrine · MetaFrame / Plan</p>
        <h1 className="mt-1 text-3xl font-semibold tracking-tight">Experimental design</h1>
      </div>
      <nav className="flex flex-wrap gap-4 font-medium text-blue-700">
        <Link href="/doctrine?view=model">Model builder</Link>
        <Link href="/doctrine?view=library">Recorded library</Link>
      </nav>
    </header>
    <section className="rounded-xl border border-teal-200 bg-teal-50 px-5 py-4">
      <p className="text-xs font-semibold uppercase tracking-widest text-teal-800">Token recognition · Invariance</p>
      <h2 className="mt-1 text-xl font-semibold tracking-tight text-teal-950">Does {operation[study.test]} leave recognition unchanged for every token?</h2>
      <p className="mt-1 leading-6 text-teal-900">{run && effect && changed
        ? (run.verdict === 'Refuted'
          ? 'One counterexample refutes the claim. ' + changed.length + ' of ' + run.comparisons.length + ' pairs changed' +
            (effect.estimate === 0 ? ' even though the average effect was zero.' : '.')
          : run.verdict === 'Supported' ? 'Every observed pair agreed for these tokens and settings.'
            : 'The available comparisons leave the claim open.')
        : 'Predict which tokens will gain or lose a match. A zero average effect can hide changes in both directions.'}</p>
    </section>
    {!enabled && <p role="status" className="rounded-lg bg-amber-50 p-4">Draft mode. Start the local Dashboard with <code>pnpm workbench</code> to review and run this study.</p>}
    <div className="grid items-start gap-5 lg:grid-cols-[minmax(0,5fr)_minmax(0,6fr)]">
      <fieldset disabled={pending} className={panel + ' space-y-4 p-4 sm:p-5'}>
        <Editor study={study} update={update} />
        <div className="flex flex-wrap justify-between gap-2 text-sm font-medium text-blue-700">
          <button type="button" onClick={() => update(initial)}>Reset example</button>
          <button type="button" onClick={() => update({ rules: { ...initial.rules, trim: 'vary' }, test: 'trim',
            tokens: initial.tokens.map((t, i) => i === 0 ? { ...t, spelling: ' Apple. ' } : t) })}>Try three factors →</button>
        </div>
      </fieldset>
      <section className="min-w-0 space-y-4" aria-label="Plan and evidence">
        <div className={panel + ' overflow-hidden'}>
          <div className="p-4 sm:p-5"><Matrix study={study} evidence={evidence} /></div>
          <div className="flex flex-wrap items-center justify-between gap-3 border-t border-slate-200 bg-slate-50 px-5 py-3">
            <span role="status" className="text-sm font-medium text-slate-700">{run ? 'Fit complete' : ready ? 'Kernel reviewed · no Fit yet' : 'Draft · local preview'}</span>
            {run ? <Link className="font-medium text-blue-700" href={{ pathname: '/jobs', query: { job: evidence?.jobId } }}>Inspect job →</Link> :
              <button type="button" disabled={!valid || !enabled || pending} onClick={submit}
                className="inline-flex items-center gap-2 rounded-lg bg-teal-700 px-4 py-2.5 font-semibold text-white hover:bg-teal-800 disabled:opacity-50">
                {pending ? ready ? 'Running…' : 'Reviewing…' : ready ? 'Run experiment' : 'Review design'} <ArrowRightIcon className="size-4" />
              </button>}
          </div>
        </div>
        {!valid && <p role="alert">Fill all three fields for each occurrence. Give each token a unique ID without leading or trailing spaces.</p>}
        {error && <p role="alert" className="break-words rounded-lg bg-rose-50 p-4 text-rose-900">{error}</p>}
        {run && <Effects run={run} />}
        {!run && <div className={panel + ' space-y-2 p-4 sm:p-5'}>
          <h2 className={title}>What counts as a change?</h2>
          <p className="leading-6 text-slate-600">Compare the same token with the tested rule off and on. A change in correctness refutes invariance, even if another token offsets it.</p>
          {evidence && <p className="break-words text-xs leading-5 text-teal-800">Plan order · {evidence.preview.task?.modelReview?.order.join(' → ')}</p>}
        </div>}
      </section>
    </div>
    {run && <Comparisons run={run} />}
    {evidence && <IrInspector title="Experiment IR" source="Live Kernel" sections={[
      { label: 'Form', description: 'SML study submitted to the Kernel.', value: featureForm(modelGraphName, { kind: 'recognition', study }, run ? 'evaluate' : 'preview') },
      { label: 'AppFrame', description: 'Review of the design before Fit.', value: evidence.preview },
      ...(run ? [{ label: 'Execution', description: 'Trial ' + run.publishedTrial + ' supplies the stage for a subsequent GQL query. All trials contribute evidence.', value: evidence.receipt }] : []),
    ]} />}
  </main>;
}
