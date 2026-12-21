'use client';

import { useState } from 'react';
import Link from 'next/link';
import clsx from 'clsx';
import {
  ArrowLeftIcon, ArrowRightIcon, ArrowUpRightIcon, ClipboardDocumentIcon, CodeBracketIcon,
  CommandLineIcon, MagnifyingGlassIcon,
} from '@heroicons/react/24/outline';
import { ReferralPlanStudy } from './referral-study';
import { ShellPipelines } from './shell-pipelines';
import type { ShellManual } from '@model/shell-manual';

type Entry = ShellManual['components'][number];
type Guide = ShellManual['guides'][number];
const label = 'text-[0.6875rem] font-semibold uppercase leading-4 tracking-[0.13em] text-slate-600';
const applications = [
  ['Analytics', '/analytics', 'Study graph queries and documents'],
  ['Algorithms', '/algorithms', 'Run one algorithm directly'],
  ['Automation', '/automation', 'Compose Shell calls in a Form'],
  ['Forms', '/forms', 'Inspect the program, plan and return judgment'],
];
const groups = ['All', 'Algorithms', 'GML', 'Analytics'] as const;
function group(entry: Entry) {
  return entry.intension === 'analytic' ? 'Analytics' : entry.intension === 'synthetic' ? 'GML' : 'Algorithms';
}

// A link or pipeline selection can point outside the visible part of the index.
// Scroll only the index, leaving the reader's position in the manual alone.
function revealEntry(button: HTMLButtonElement | null) {
  const list = button?.parentElement;
  if (!button || !list) return;
  const bottom = button.offsetTop + button.offsetHeight;
  if (button.offsetTop < list.scrollTop) list.scrollTop = button.offsetTop;
  else if (bottom > list.scrollTop + list.clientHeight) list.scrollTop = bottom - list.clientHeight;
}

function qualifiedName(value: string) {
  const split = value.lastIndexOf('.') + 1;
  return split ? <>{value.slice(0, split)}<wbr />{value.slice(split)}</> : value;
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
    <header className="border-b border-slate-200 px-4 py-5 sm:px-6">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <span className={label}>{entry.intension ? group(entry) + ' pipeline' : 'Graph algorithm'}</span>
        <span className="text-xs text-slate-500">Namespace <code className="text-slate-700">{entry.namespace}</code></span>
      </div>
      <h2 aria-label={entry.name} className="mt-2 font-mono text-xl font-semibold leading-tight tracking-tight sm:text-2xl xl:text-3xl">
        {qualifiedName(entry.name)}
      </h2>
      <p className="mt-1 text-base text-slate-700">{entry.purpose}</p>
      <dl className="mt-4 flex flex-wrap gap-3 border-t border-slate-100 pt-3">
        <div className="min-w-0 flex-[3_1_auto]">
          <dt className={label}>Form operator</dt>
          <dd className="flex flex-wrap items-center gap-1">
            <code className="select-all text-blue-800">{qualifiedName(entry.operator)}</code>
            <Copy value={entry.operator} subject="operator" />
          </dd>
        </div>
        <div className="min-w-0 flex-[2_1_auto]">
          <dt className={label}>opInputs key</dt>
          <dd className="py-0.5"><code className="select-all">{qualifiedName(entry.name)}</code></dd>
        </div>
        <div className="flex w-full flex-wrap items-center gap-2">
          <dt className={label}>Supported modes</dt>
          {entry.modes.map(mode => <dd key={mode} className={clsx('rounded px-2 py-1 font-mono text-xs',
            mode === call?.mode ? 'bg-teal-50 font-medium text-teal-800 ring-1 ring-inset ring-teal-200' : 'bg-slate-100 text-slate-700')}>
            {mode}
          </dd>)}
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
    {guide && call ? <div className="space-y-5 px-4 py-5 sm:px-6">
      <section>
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h3 className={label}>Pipeline · {guide.title}</h3>
          <span className="font-mono text-xs text-slate-500">Step {guide.calls.indexOf(call) + 1} of {guide.calls.length}</span>
        </div>
        <div role="group" aria-label="Execution order" className="mt-3 flex flex-wrap items-center gap-2">
          {guide.calls.map((step, i) => <div key={step.name} className="flex min-w-0 items-center gap-2">
            {i > 0 && <ArrowRightIcon className="size-5 shrink-0 text-slate-400" />}
            <button type="button" aria-label={step.name + ' · ' + step.mode} aria-pressed={step === call} onClick={() => choose(step.name)}
              className={clsx('min-w-0 rounded-md border px-3 py-2 text-left font-mono text-xs leading-5',
                step === call ? 'border-blue-600 bg-blue-50 text-blue-900' : 'border-slate-300 hover:border-blue-400')}>
              <strong>{qualifiedName(step.name)}</strong> · {step.mode}
            </button>
          </div>)}
        </div>
        <p className="mt-3 text-slate-700">{guide.input}</p>
        {guide.command && <>
          <p className="mt-4 text-xs font-medium text-slate-600">Run the pipeline from the Organon root</p>
          <div className="mt-2 flex flex-wrap items-center justify-between gap-2 rounded-lg bg-slate-900 px-4 py-3 text-white">
            <div className="flex min-w-0 gap-2 text-xs leading-5 sm:text-sm">
              <span aria-hidden="true" className="select-none font-mono text-teal-300">$</span>
              <code className="select-all text-sky-100">{guide.command}</code>
            </div>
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
          {guide.id === 'gql' && <Link href="/doctrine?view=designer" className="font-medium text-blue-700 hover:underline">Query a fitted Model →</Link>}
          <span className="text-xs text-slate-600">Preview live or inspect the recording offline.</span>
        </div>}
      </section>
      <section>
        <h3 className={label}>Synopsis · Shell call</h3>
        <div className="mt-2 rounded-lg bg-slate-100 p-3 font-mono text-xs leading-5">
          <strong>{call.name}</strong> <span className="text-blue-700">{call.mode}</span> {JSON.stringify(call.settings, null, 2)}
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
      {guide.id === 'referrals' && <ReferralPlanStudy study={study} />}
    </div> : entry.name === 'analytics.sml' ? <section className="space-y-4 p-5 sm:p-6">
      <h3 className={label}>Analytics.SML</h3>
      <p>Run SML on supplied values or on the result of an earlier GQL call. Preview the Plan, then run it to see which columns it produces.</p>
      <div className="space-y-2 rounded-lg bg-blue-50 p-4">
        <Link href="/analytics/gql?model=measure" className="font-semibold text-blue-800 hover:underline">Measure a GQL result →</Link>
        <p>Pass every match to the Model. Change the units its schema licenses and compare the refusal grounds.</p>
        <code className="block text-xs">{JSON.stringify({ model: { kind: 'measure', unit: 'both' } })}</code>
      </div>
      <div className="space-y-2 rounded-lg bg-teal-50 p-4">
        <Link href="/doctrine?view=model" className="font-semibold text-teal-900 hover:underline">Build a Model →</Link>
        <p>Supply values, a schema and additive Features. Inspect the typed dependencies before running the Plan.</p>
        <Link href="/doctrine?view=designer" className="inline-block font-medium text-teal-900 hover:underline">SML → GQL · Query a fitted Model →</Link>
      </div>
      <p>A Rust host can also select a named analysis with <code>analysis</code>.</p>
    </section> : <section className="p-5 sm:p-6">
      <h3 className={label}>Registry entry · Requirements</h3>
      <p className="mt-2 text-slate-700">{entry.name === 'analytics.hol'
        ? 'A Rust host supplies a named MetaFrame result, a Corpus and a Language. The resulting LogicFrame reports which modules Logic admitted or refused.'
        : entry.name === 'analytics.inspect'
        ? 'A Rust host must bind a typed analysis and its input Frame.'
        : entry.intension === 'analytic'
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
      <div className="mt-4 flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
        <h1 className="text-3xl font-semibold tracking-tight">Shell</h1>
        <span className="font-mono text-xs text-slate-500">{components.length} components · {guides.length} pipelines</span>
      </div>
      <p className="mt-1 text-sm text-slate-600">Inspect a component’s inputs and modes. Compose calls in{' '}
        <Link href="/automation" prefetch={false} className="text-blue-700 hover:underline">Automation</Link>{' '}
        or trace a program in <Link href="/forms" prefetch={false} className="text-blue-700 hover:underline">Forms</Link>.
      </p>
    </header>
    <ShellPipelines guides={guides} active={guide} choose={choose} />
    <div className="grid items-start gap-5 lg:grid-cols-[16rem_minmax(0,1fr)] lg:grid-rows-[auto_1fr] xl:grid-cols-[17rem_minmax(0,1fr)]">
      <section aria-label="Component index" className="min-w-0 space-y-3 rounded-xl border border-slate-200 bg-slate-50 p-3">
        <div className="flex items-center justify-between gap-1">
          <h2 className={label}>Recorded registry</h2>
          <span className="font-mono text-xs text-slate-600" aria-live="polite">{visible.length} of {components.length}</span>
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
        <div className="relative hidden max-h-72 overflow-y-auto lg:block">
          {visible.map(c => <button type="button" key={c.name} onClick={() => choose(c.name)} aria-pressed={c === entry}
            ref={c === entry ? revealEntry : null}
            className={clsx('flex w-full items-center justify-between gap-1 rounded-md px-2 py-1.5 text-left font-mono text-xs leading-5',
              c === entry ? 'bg-blue-100 font-semibold text-blue-900' : 'text-slate-700 hover:bg-white')}>{c.name}
            {worked.includes(c.name) && <span aria-hidden="true" className="size-1.5 shrink-0 rounded-full bg-blue-600" />}
          </button>)}
        </div>
        <p className="hidden items-center gap-2 border-t border-slate-200 px-2 pt-2 text-xs text-slate-600 lg:flex">
          <span className="size-1.5 rounded-full bg-blue-600" />Worked example
        </p>
      </section>
      <div className="min-w-0 lg:col-start-2 lg:row-span-2 lg:row-start-1">
        {entry ? <ManualPage key={entry.name} entry={entry} guide={guide} choose={choose} study={manual.referralStudy} /> :
          <div className="p-6 text-sm">No matching components.
            <button type="button" className="ml-2 text-blue-700" onClick={() => { setQuery(''); setCategory('All'); }}>Clear filters</button>
          </div>}
      </div>
      <nav aria-label="Related applications" className="px-2">
        <h2 className={label}>Applications</h2>
        <ul className="mt-2 divide-y divide-slate-200 border-y border-slate-200">
          {applications.map(([title, href, purpose]) => <li key={href}>
            <Link href={href} prefetch={false} className="group block py-2.5">
              <span className="flex items-center justify-between text-sm font-semibold text-slate-900 group-hover:text-blue-700">
                {title}<ArrowUpRightIcon className="size-4 text-blue-700" />
              </span>
              <span className="mt-0.5 block text-xs leading-5 text-slate-600">{purpose}</span>
            </Link>
          </li>)}
        </ul>
      </nav>
    </div>
  </main>;
}
