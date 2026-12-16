'use client';

import { useState } from 'react';
import Link from 'next/link';
import clsx from 'clsx';
import {
  ArrowLeftIcon, ArrowRightIcon, ChartBarIcon, ClipboardDocumentIcon, CodeBracketIcon,
  CommandLineIcon, DocumentMagnifyingGlassIcon, MagnifyingGlassIcon, ShareIcon, Squares2X2Icon,
} from '@heroicons/react/24/outline';
import { ReferralPlanStudy } from './referral-study';
import type { ShellManual } from '@model/shell-manual';

type Entry = ShellManual['components'][number];
type Guide = ShellManual['guides'][number];
const icons = { cluster: Squares2X2Icon, referrals: ShareIcon, classify: ChartBarIcon, documents: DocumentMagnifyingGlassIcon, gql: MagnifyingGlassIcon };
const label = 'text-xs font-semibold uppercase tracking-widest text-slate-500';
const groups = ['All', 'Algorithms', 'GML', 'Analytics'] as const;
function group(entry: Entry) {
  return entry.intension === 'analytic' ? 'Analytics' : entry.intension === 'synthetic' ? 'GML' : 'Algorithms';
}

function Copy({ value, subject }: { value: string; subject: 'command' | 'operator' }) {
  const [feedback, setFeedback] = useState('');
  async function copy() {
    try {
      await navigator.clipboard.writeText(value);
      setFeedback('Copied');
    } catch { setFeedback('Select the text to copy it manually.'); }
  }
  return <div className="flex items-center gap-2">
    <button type="button" onClick={copy} aria-label={'Copy ' + subject}
      className={clsx('flex items-center gap-1.5 rounded-md px-2.5 py-1.5 text-xs',
        subject === 'command' ? 'bg-slate-800 hover:bg-slate-700' : 'text-blue-700 hover:bg-blue-100')}>
      <ClipboardDocumentIcon className="size-4" />{feedback === 'Copied' ? feedback : 'Copy'}
    </button>
    <span role="status" className={feedback === 'Copied' ? 'sr-only' : 'text-xs'}>{feedback}</span>
  </div>;
}

function ManualPage({ entry, guide, choose, study }: {
  entry: Entry; guide?: Guide; study: ShellManual['referralStudy']; choose: (name: string) => void;
}) {
  const call = guide?.calls.find(c => c.name === entry.name);
  return <article className="min-w-0 rounded-xl border border-slate-200 bg-white text-sm leading-6">
    <header className="border-b border-slate-200 p-5 sm:px-6">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <span className={label}>{entry.intension ? group(entry) + ' pipeline' : 'Graph algorithm'}</span>
        <span className="text-xs text-slate-500">{guide ? 'Worked example' : 'Registry entry'}</span>
      </div>
      <h2 className="mt-2 font-mono text-base font-semibold tracking-tight sm:text-2xl">{entry.name}</h2>
      <p className="mt-1 text-base">{entry.purpose}</p>
      <div className="mt-3 flex flex-wrap items-center gap-2 text-xs">
        <span className="text-slate-600">Supported modes</span>
        {entry.modes.map(m => <code key={m} className="rounded bg-slate-100 px-2 py-1 text-slate-700">{m}</code>)}
      </div>
      <dl className="mt-4 grid gap-3 rounded-lg bg-slate-50 px-4 py-3 sm:grid-cols-[3fr_2fr]">
        <div className="min-w-0">
          <dt className={label}>Form operator</dt>
          <dd className="flex flex-wrap items-center gap-1">
            <code className="select-all text-blue-800">{entry.operator}</code>
            <Copy value={entry.operator} subject="operator" />
          </dd>
        </div>
        <div className="min-w-0">
          <dt className={label}>opInputs key</dt>
          <dd className="py-0.5"><code className="select-all">{entry.name}</code></dd>
        </div>
      </dl>
    </header>
    {entry.comparisons.map(({ question, choices }) => <section key={question} className="border-b border-slate-200 px-5 py-4 sm:px-6">
      <h3 className="font-medium">{question}</h3>
      <div className="mt-2 grid gap-2 sm:grid-cols-2">
        {choices.map(item => <button type="button" key={item.name} aria-pressed={entry.name === item.name}
          aria-label={'Inspect ' + item.name} onClick={() => choose(item.name)}
          className="rounded-lg border border-slate-200 px-3 py-2 text-left hover:border-blue-400 aria-pressed:border-blue-600 aria-pressed:bg-blue-50">
          <span className="block text-xs text-slate-600">{item.title}</span>
          <code className="font-medium text-blue-800">{item.name}</code>
        </button>)}
      </div>
    </section>)}
    {guide && call ? <div className="space-y-5 p-5 sm:p-6">
      <section>
        <h3 className={label}>Pipeline · {guide.title}</h3>
        <div className="mt-3 flex flex-wrap items-center gap-2">
          {guide.calls.map((step, i) => <div key={step.name} className="flex min-w-0 items-center gap-2">
            {i > 0 && <ArrowRightIcon className="size-4 shrink-0 text-slate-400" />}
            <button type="button" aria-pressed={step === call} onClick={() => choose(step.name)}
              className={clsx('min-w-0 rounded-lg border px-3 py-2 text-left font-mono text-xs',
                step === call ? 'border-blue-600 bg-blue-50 text-blue-900' : 'border-slate-200 hover:border-blue-400')}>
              <strong>{step.name}</strong> · {step.mode}
            </button>
          </div>)}
        </div>
        <p className="mt-3 text-slate-700">{guide.input}</p>
        {guide.command && <>
          <p className="mt-3 text-xs font-medium text-slate-600">Run the pipeline from the Organon root</p>
          <div className="mt-3 flex flex-wrap items-center justify-between gap-2 rounded-lg bg-slate-950 px-4 py-3 text-white">
            <code className="min-w-0 select-all text-sky-100">{guide.command}</code>
            <Copy value={guide.command} subject="command" />
          </div>
        </>}
        {guide.id === 'documents' && <Link href="/doctrine/documents" className="mt-3 inline-flex items-center gap-2 text-sm font-medium text-blue-700 hover:underline">
          Compare the Dog and Cat premises in Doctrine <ArrowRightIcon className="size-4" />
        </Link>}
        {guide.href && <div className="mt-3 flex flex-wrap items-center gap-3">
          <Link href={guide.href} className="inline-flex items-center gap-2 rounded-lg bg-blue-700 px-4 py-2 font-medium text-white hover:bg-blue-800">
            {guide.id === 'gql' ? 'Open Analytics GQL' : 'Open in Automation'} <ArrowRightIcon className="size-4" />
          </Link>
          <span className="text-xs text-slate-600">Preview live or inspect the recording offline.</span>
        </div>}
      </section>
      {guide.id === 'referrals' && <ReferralPlanStudy study={study} />}
      <section>
        <h3 className={label}>Synopsis · Shell call</h3>
        <div className="mt-2 rounded-lg bg-slate-100 p-3 font-mono text-xs leading-5">
          <strong>{call.name}</strong> <span className="text-blue-700">{call.mode}</span> {JSON.stringify(call.settings)}
        </div>
      </section>
      <section>
        <h3 className={label}>Options in this example</h3>
        {!Object.keys(call.settings).length && <p className="mt-2">This call uses the defaults.</p>}
        <dl className="mt-1 divide-y divide-slate-100">
          {Object.entries(call.settings).map(([key, value]) => <div key={key}
            className="grid gap-1 py-2 xl:grid-cols-[minmax(0,2fr)_minmax(0,3fr)] xl:gap-4">
            <dt className="font-mono text-xs leading-6">{key} <span className="text-blue-700">{JSON.stringify(value)}</span></dt>
            <dd className="text-slate-700">{call.options[key]}</dd>
          </div>)}
        </dl>
      </section>
      <section className="rounded-lg bg-teal-50 p-4 text-teal-950">
        <h3 className="text-xs font-semibold uppercase tracking-widest">Pipeline output</h3>
        <p className="mt-1">{guide.output}</p>
      </section>
    </div> : <section className="p-5 sm:p-6">
      <h3 className={label}>Requirements</h3>
      <p className="mt-2 text-slate-700">{entry.intension === 'analytic'
        ? 'The host must bind a workflow and a plugin that supports this operation.'
        : entry.intension === 'synthetic'
          ? 'Supply a graph and a registered pipeline for training, or a trained model for prediction.'
          : 'Supply a graph and settings accepted by this algorithm. The Shell checks the plan before running it.'}</p>
      <p className="mt-3 text-xs text-slate-500">This entry has no worked example yet.</p>
      {entry.kind === 'algorithm' && <Link className="mt-3 inline-block font-medium text-blue-700 hover:underline"
        href="/algorithms">Browse live algorithms →</Link>}
    </section>}
    <footer className="flex flex-wrap items-center gap-2 border-t border-slate-200 px-5 py-4 text-xs text-slate-600">
      <CommandLineIcon className="size-4" /> <code>bash gds/Doctrine/workbench.sh man {entry.name}</code>
    </footer>
  </article>;
}

export function ShellManualView({ manual, initial }: { manual: ShellManual; initial?: string }) {
  const { components, guides } = manual;
  const requested = initial?.replace(/^(shell\.)?oculus\./, 'analytics.');
  const [name, setName] = useState(components.find(c => c.operator === requested || c.name === requested)?.name
    ?? guides[0].calls[0].name);
  const [query, setQuery] = useState(components.find(c => c.namespace === initial)?.namespace ?? '');
  const [category, setCategory] = useState<typeof groups[number]>('All');
  const worked = guides.flatMap(g => g.calls.map(c => c.name));
  const search = query.trim().toLowerCase();
  const namespace = components.some(c => c.namespace === search);
  const visible = components.filter(c => {
    if (category !== 'All' && category !== group(c)) return false;
    if (namespace) return c.namespace === search;
    const example = guides.find(g => g.calls.some(step => step.name === c.name));
    const titles = c.comparisons.flatMap(pair => pair.choices.filter(item => item.name === c.name).map(item => item.title));
    return [c.name, c.operator, c.purpose, ...c.modes, example?.title, ...titles]
      .some(text => text?.toLowerCase().includes(search));
  }).sort((a, b) => {
    const order = (c: Entry) => worked.includes(c.name) ? worked.indexOf(c.name) : worked.length;
    return order(a) - order(b);
  });
  const entry = visible.find(c => c.name === name) ?? visible[0];
  const guide = guides.find(g => g.calls.some(c => c.name === entry?.name));
  function choose(component: string) {
    setName(component);
    if (!visible.some(c => c.name === component)) { setQuery(''); setCategory('All'); }
    window.history.replaceState(null, '', '?component=' + encodeURIComponent(component));
  }
  return <main className="mx-auto max-w-6xl space-y-5 text-slate-900 [overflow-wrap:anywhere]">
    <header>
      <div className="flex flex-wrap items-center justify-between gap-2 text-sm text-blue-700">
        <Link href="/doctrine" className="inline-flex items-center gap-1.5 hover:underline"><ArrowLeftIcon className="size-4" />Doctrine</Link>
        <a href="/doctrine/shell/context" className="inline-flex items-center gap-1.5 hover:underline">
          <CodeBracketIcon className="size-4" />Agent context
        </a>
      </div>
      <h1 className="mt-4 text-2xl font-semibold tracking-tight">Shell manual</h1>
      <p className="mt-1 text-sm text-slate-600">Choose a pipeline to see its calls in execution order. Select a step to inspect its settings.</p>
    </header>
    <div role="group" aria-label="Pipelines" className="grid grid-cols-2 gap-2 lg:grid-cols-3 xl:grid-cols-5 xl:gap-3">
      {guides.map(g => {
        const Icon = icons[g.id];
        return <button key={g.id} type="button" aria-pressed={guide === g} onClick={() => choose(g.calls[0].name)}
          className={clsx('flex items-center gap-3 rounded-xl border p-3 text-left text-sm font-medium leading-5',
            g === guide ? 'border-blue-700 bg-blue-700 text-white shadow-sm' : 'border-slate-200 hover:bg-blue-50')}>
          <Icon className={clsx('hidden size-6 shrink-0 sm:block', g !== guide && 'text-blue-700')} />{g.title}
        </button>;
      })}
    </div>
    <div className="grid items-start gap-5 lg:grid-cols-[15rem_minmax(0,1fr)] xl:grid-cols-[17rem_minmax(0,1fr)]">
      <section aria-label="Component index" className="min-w-0 space-y-3 rounded-xl bg-slate-50 p-3">
        <div className="flex items-center justify-between text-xs font-medium text-slate-600">
          <span>Recorded registry</span><span aria-live="polite">{visible.length} of {components.length}</span>
        </div>
        <label className="relative block">
          <MagnifyingGlassIcon className="absolute left-3 top-3 size-4 text-slate-500" />
          <input type="search" aria-label="Search components" placeholder="Find a task or operator" value={query}
            onChange={e => setQuery(e.target.value)} className="w-full rounded-lg border-slate-300 py-2 pl-9 text-sm" />
        </label>
        <div className="flex flex-wrap gap-1">
          {groups.map(g => <button type="button" key={g} aria-pressed={g === category} onClick={() => setCategory(g)}
            className={clsx('rounded-md px-1.5 py-1.5 text-xs font-medium', g === category ? 'bg-slate-800 text-white' : 'hover:bg-white')}>{g}</button>)}
        </div>
        {entry && <select aria-label="Component" className="w-full rounded-lg border-slate-300 text-sm lg:hidden"
          value={entry.name} onChange={e => choose(e.target.value)}>
          {visible.map(c => <option key={c.name}>{c.name}</option>)}
        </select>}
        <div className="hidden max-h-[32rem] overflow-y-auto lg:block">
          {visible.map(c => <button type="button" key={c.name} onClick={() => choose(c.name)} aria-pressed={c === entry}
            className={clsx('block w-full rounded-lg px-2 py-2 text-left font-mono text-xs leading-5',
              c === entry ? 'bg-blue-100 font-semibold text-blue-900' : 'text-slate-700 hover:bg-white')}>{c.name}
            {worked.includes(c.name) && <span aria-hidden="true" className="ml-1 text-blue-600">•</span>}
          </button>)}
        </div>
      </section>
      {entry ? <ManualPage key={entry.name} entry={entry} guide={guide} choose={choose} study={manual.referralStudy} /> :
        <div className="p-6 text-sm">No matching components.
          <button type="button" className="ml-2 text-blue-700" onClick={() => { setQuery(''); setCategory('All'); }}>Clear filters</button>
        </div>}
    </div>
  </main>;
}
