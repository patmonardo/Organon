'use client';

import Link from 'next/link';
import { useState } from 'react';
import {
  CheckCircleIcon, ChevronRightIcon, CodeBracketIcon, MagnifyingGlassIcon,
  PlayIcon, ArrowPathIcon, ClipboardDocumentIcon,
} from '@heroicons/react/24/outline';
import type { load } from '@/model/generator';

type Model = Awaited<ReturnType<typeof load>>;
type Entry = Model['items'][number];
const tabs = ['TSJSON', 'Schemas', 'TypeScript'] as const;
const button = 'inline-flex items-center justify-center gap-1.5 rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm font-medium text-slate-800 hover:bg-slate-50 disabled:opacity-50';
const code = 'max-h-[28rem] overflow-auto whitespace-pre rounded-lg bg-slate-950 p-4 font-mono text-xs leading-5 text-slate-100';
const label = 'text-xs font-semibold uppercase tracking-wider text-slate-500';
const pretty = (value: unknown) => JSON.stringify(value, null, 2);

function Payload({ entry, model }: { entry: Entry; model: Model }) {
  const example = pretty(entry.example);
  const [text, setText] = useState(example);
  const [busy, setBusy] = useState(false);
  const [result, show] = useState<{ title: string; text: string; error?: boolean }>();
  async function submit(execute: boolean) {
    setBusy(true);
    show(undefined);
    try {
      JSON.parse(text);
      const reply = await model.inspect(entry.id, text, execute);
      if (reply.error !== undefined) show({ title: 'Check the request', text: reply.error, error: true });
      else show({ title: execute ? 'Model response' : 'Valid request', text: reply.value });
    } catch (e) {
      show({ title: 'Unable to inspect', text: e instanceof Error ? e.message : 'Invalid input', error: true });
    } finally { setBusy(false); }
  }
  return <div className="space-y-4">
    <div className="flex items-center justify-between">
      <label htmlFor="payload" className={label}>Request</label>
      <button disabled={busy} className="flex items-center gap-1 text-xs font-medium text-blue-700"
        onClick={() => { setText(example); show(undefined); }}><ArrowPathIcon className="size-3.5" />Reset example</button>
    </div>
    <textarea id="payload" spellCheck={false} value={text} disabled={busy} rows={Math.max(6, Math.min(20, text.split('\n').length + 1))}
      onChange={event => { setText(event.target.value); show(undefined); }}
      className="block w-full resize-y rounded-lg border-slate-800 bg-slate-950 p-4 font-mono text-sm leading-6 text-teal-100" />
    <div className="flex flex-wrap items-center gap-2">
      <button disabled={busy || !model.local} className={button} onClick={() => submit(false)}>
        <CheckCircleIcon className="size-4" />Validate</button>
      {entry.readable && <button disabled={busy || !model.local} onClick={() => submit(true)}
        className="inline-flex items-center gap-1.5 rounded-lg bg-blue-700 px-3 py-2 text-sm font-semibold text-white hover:bg-blue-800 disabled:opacity-50">
        <PlayIcon className="size-4" />Run read</button>}
      <span className="text-xs text-slate-500">{!model.local ? 'Open Studio locally to inspect payloads.'
        : busy ? 'Checking…' : entry.readable ? 'Read only' : 'Validation only · no dispatch'}</span>
    </div>
    {result && <div role="status" className="space-y-2">
      <h3 className={result.error ? 'font-semibold text-rose-700' : 'font-semibold text-teal-800'}>{result.title}</h3>
      <pre className={result.error ? 'whitespace-pre-wrap break-words rounded-lg bg-rose-50 p-3 text-sm text-rose-900' : code}>{result.text}</pre>
    </div>}
  </div>;
}

function TypeScript({ entry, source }: { entry: Entry; source: string }) {
  const [copied, setCopied] = useState('');
  const example = 'await api.' + entry.id + '(' + pretty(entry.example) + ');';
  async function copy() {
    try { await navigator.clipboard.writeText(example); setCopied('Copied'); }
    catch { setCopied('Select text to copy'); }
  }
  return <div className="space-y-3">
    <div className="flex flex-wrap items-center justify-between gap-2">
      <h3 className={label}>Server call</h3>
      <button className={button} onClick={copy}><ClipboardDocumentIcon className="size-4" />{copied || 'Copy call'}</button>
    </div>
    <pre className={code}>{example}</pre>
    <h3 className={label + ' pt-3'}>Generated · app/api.generated.ts</h3>
    <pre className={code}>{source}</pre>
  </div>;
}

export default function Generator({ model }: { model: Model; route: string }) {
  const [selected, select] = useState(model.initial);
  const [filter, search] = useState('');
  const [tab, change] = useState<typeof tabs[number]>(model.contract ? 'Schemas' : 'TSJSON');
  const entry = model.items.find(item => item.id === selected) ?? model.items[0];
  const plugins = [...new Set(model.items.map(item => item.title))];
  const matches = model.items.filter(item =>
    [item.id, item.title, item.source].join(' ').toLowerCase().includes(filter.trim().toLowerCase()));
  function choose(id: string) {
    select(id);
    const url = new URL(window.location.href);
    url.searchParams.set('operation', id);
    window.history.replaceState(null, '', url);
  }
  return <main className="mx-auto w-full min-w-0 max-w-7xl space-y-6 text-slate-900">
    <header className="flex flex-wrap items-end justify-between gap-3">
      <div>
        <p className="mb-2 flex items-center gap-2 text-xs font-semibold uppercase tracking-widest text-blue-700">
          <CodeBracketIcon className="size-4" />Studio API</p>
        <h1 className="text-3xl font-semibold tracking-tight">Generator</h1>
      </div>
      <div className="flex flex-wrap items-center gap-4 text-sm">
        <p className="text-slate-600">{plugins.length} Plugins · {model.items.length} operations</p>
        {model.items.some(item => item.id === 'automation.run') &&
          <Link href="/automation" className="rounded-lg bg-blue-50 px-3 py-2 font-semibold text-blue-700 hover:bg-blue-100">Automation Generator →</Link>}
      </div>
    </header>
    {model.contract && <section aria-label="Related contracts" className="space-y-2 rounded-xl border border-blue-100 bg-blue-50 p-4 text-sm">
      <h2 className="font-semibold [overflow-wrap:anywhere]">Kernel model · {model.contract.model}</h2>
      <p>{model.contract.methods.length > 1 ? "Several methods use this Kernel operation. " : ""}Examples come from the registry.</p>
      <div className="flex flex-wrap items-center gap-2">
        {model.contract.methods.map(id => <button key={id} className={button + ' font-mono aria-pressed:border-blue-600 aria-pressed:text-blue-800'}
          aria-pressed={entry.id === id} onClick={() => { choose(id); change('Schemas'); }}>{id}</button>)}
        <Link className="font-medium text-blue-700 hover:underline" prefetch={false}
          href={'/runtime/map?model=' + encodeURIComponent(model.contract.model)}>Browse code →</Link>
      </div>
    </section>}
    <div className="grid min-w-0 items-start gap-5 @3xl/studio:grid-cols-[15rem_minmax(0,1fr)]">
      <section aria-label="Plugin APIs" className="min-w-0 overflow-hidden rounded-xl border border-slate-200">
        <div className="relative border-b border-slate-200 p-3">
          <MagnifyingGlassIcon className="pointer-events-none absolute left-6 top-6 size-4 text-slate-500" />
          <input type="search" aria-label="Filter operations" placeholder="Find an operation" value={filter}
            onChange={event => search(event.target.value)} className="w-full rounded-lg border-slate-300 pl-9 text-sm" />
        </div>
        <div className="max-h-48 overflow-auto overscroll-contain pb-2 @3xl/studio:max-h-[65vh]">
          {plugins.map(title => {
            const items = matches.filter(item => item.title === title);
            if (!items.length) return null;
            return <div key={title}>
              <h2 className={label + ' px-4 pb-1 pt-4'}>{title}</h2>
              {items.map(item => <button key={item.id} aria-pressed={item.id === entry.id} onClick={() => choose(item.id)}
                className="flex w-full items-center justify-between border-l-2 border-transparent px-4 py-2 text-left font-mono text-sm hover:bg-slate-50 aria-pressed:border-blue-600 aria-pressed:bg-blue-50 aria-pressed:text-blue-700">
                {item.method}{item.id === entry.id && <ChevronRightIcon className="size-4" />}</button>)}
            </div>;
          })}
          {!matches.length && <p className="p-4 text-sm text-slate-600">No matching operations.</p>}
        </div>
      </section>
      <section aria-label="Operation" className="min-w-0 overflow-hidden rounded-xl border border-slate-200">
        <header className="space-y-2 bg-slate-50 p-5">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <h2 className="break-all font-mono text-lg font-semibold">{entry.id}</h2>
            <span className="rounded-md border border-teal-200 bg-teal-50 px-2 py-1 text-xs font-semibold text-teal-900">{entry.source}</span>
          </div>
          <p className="text-sm leading-6 text-slate-600">{entry.description}</p>
        </header>
        <div className="flex gap-5 border-b border-slate-200 px-5">
          {tabs.map(name => <button key={name} aria-pressed={name === tab} onClick={() => change(name)}
            className="border-b-2 border-transparent py-3 text-sm font-medium aria-pressed:border-blue-600 aria-pressed:text-blue-700">{name}</button>)}
        </div>
        <div className="min-w-0 p-5">
          {tab === 'TSJSON' ? <Payload key={entry.id} entry={entry} model={model} />
          : tab === 'TypeScript' ? <TypeScript key={entry.id} entry={entry} source={model.source} />
          : <div className="min-w-0 space-y-3">
            <p className="text-sm text-slate-600">JSON Schema shows the accepted structure. Validate runs the full Zod checks.</p>
            <h3 className={label}>Request</h3><pre className={code}>{pretty(entry.schemas.request)}</pre>
            <h3 className={label}>Response</h3><pre className={code}>{pretty(entry.schemas.response)}</pre>
          </div>}
        </div>
      </section>
    </div>
  </main>;
}
