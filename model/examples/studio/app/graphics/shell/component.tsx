import Link from 'next/link';
import { application } from '../../components';
import { useState } from 'react';
import { cn } from '@sdk/graphics/lib/utils';
import { ArrowRightIcon, ClipboardDocumentIcon } from '@heroicons/react/24/outline';
import type { ShellManual } from '@/model/shell';

type Entry = ShellManual['components'][number];
type Guide = ShellManual['guides'][number];
const label = 'text-[0.6875rem] font-semibold uppercase leading-4 tracking-[0.13em] text-slate-600';

function qualifiedName(value: string) {
  const split = value.lastIndexOf('.') + 1;
  return split ? <>{value.slice(0, split)}<wbr />{value.slice(split)}</> : value;
}

function CopyOperator({ value }: { value: string }) {
  const [feedback, setFeedback] = useState('');
  async function copy() {
    try {
      await navigator.clipboard.writeText(value);
      setFeedback('Copied');
    } catch { setFeedback('Select the text to copy it manually.'); }
  }
  return <div className="flex items-center gap-2">
    <button type="button" onClick={copy} aria-label="Copy operator"
      className="flex items-center gap-1.5 rounded-md px-2.5 py-1.5 text-xs text-blue-700 hover:bg-blue-100">
      <ClipboardDocumentIcon className="size-4" />{feedback === 'Copied' ? feedback : 'Copy'}
    </button>
    <span role="status" className={feedback === 'Copied' ? 'sr-only' : 'text-xs'}>{feedback}</span>
  </div>;
}

export function ManualPage({ entry, guide, choose }: {
  entry: Entry; guide?: Guide; choose: (name: string) => void;
}) {
  const call = guide?.calls.find(c => c.name === entry.name);
  const page = application.components.find(plugin =>
    (plugin.id === 'algorithms' && ['pagerank', 'degree_centrality', 'wcc'].includes(entry.name)) ||
    (plugin.id === 'analytics' && ['analytics.gql', 'analytics.sml'].includes(entry.name)));
  return <article className="min-w-0 rounded-xl border border-slate-200 bg-white text-sm leading-6">
    <header className="border-b border-slate-200 px-4 py-5 sm:px-6">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <span className={label}>{entry.intension === 'analytic' ? 'Analytics pipeline' : entry.intension === 'synthetic' ? 'GML pipeline' : 'Graph algorithm'}</span>
        <span className="text-xs text-slate-500">Namespace <code className="text-slate-700">{entry.namespace}</code></span>
      </div>
      <h2 aria-label={entry.name} className="mt-2 font-mono text-xl font-semibold leading-tight tracking-tight sm:text-2xl xl:text-3xl">
        {qualifiedName(entry.name)}
      </h2>
      <p className="mt-1 text-base text-slate-700">{entry.purpose}</p>
      {page && <Link className="mt-2 inline-block font-medium text-blue-700 hover:underline"
        href={page.id === 'algorithms' ? page.href + '?algorithm=' + entry.name : page.href}>
        Open {page.name} →
      </Link>}
      <dl className="mt-4 flex flex-wrap gap-3 border-t border-slate-100 pt-3">
        <div className="min-w-0 flex-[3_1_auto]">
          <dt className={label}>Form operator</dt>
          <dd className="flex flex-wrap items-center gap-1">
            <code className="select-all text-blue-800">{qualifiedName(entry.operator)}</code>
            <CopyOperator value={entry.operator} />
          </dd>
        </div>
        <div className="min-w-0 flex-[2_1_auto]">
          <dt className={label}>opInputs key</dt>
          <dd className="py-0.5"><code className="select-all">{qualifiedName(entry.name)}</code></dd>
        </div>
        <div className="flex w-full flex-wrap items-center gap-2">
          <dt className={label}>Supported modes</dt>
          {entry.modes.map(mode => <dd key={mode} className={cn('rounded px-2 py-1 font-mono text-xs',
            mode === call?.mode ? 'bg-teal-50 font-medium text-teal-800 ring-1 ring-inset ring-teal-200' : 'bg-slate-100 text-slate-700')}>
            {mode}
          </dd>)}
        </div>
      </dl>
      {entry.defaults && <details className="mt-3">
        <summary className="cursor-pointer font-medium text-action">Kernel defaults</summary>
        <pre className="mt-2 max-h-64 overflow-auto rounded-lg bg-slate-100 p-3 text-xs">{JSON.stringify(entry.defaults, null, 2)}</pre>
      </details>}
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
          <h3 className={label}>Example · {guide.title}</h3>
          <span className="font-mono text-xs text-slate-500">Step {guide.calls.indexOf(call) + 1} of {guide.calls.length}</span>
        </div>
        <div role="group" aria-label="Execution order" className="mt-3 flex flex-wrap items-center gap-2">
          {guide.calls.map((step, i) => <div key={step.name} className="flex min-w-0 items-center gap-2">
            {i > 0 && <ArrowRightIcon className="size-5 shrink-0 text-slate-400" />}
            <button type="button" aria-label={step.name + ' · ' + step.mode} aria-pressed={step === call} onClick={() => choose(step.name)}
              className={cn('min-w-0 rounded-md border px-3 py-2 text-left font-mono text-xs leading-5',
                step === call ? 'border-blue-600 bg-blue-50 text-blue-900' : 'border-slate-300 hover:border-blue-400')}>
              <strong>{qualifiedName(step.name)}</strong> · {step.mode}
            </button>
          </div>)}
        </div>
        <p className="mt-3 text-slate-700">{guide.input}</p>
      </section>
      <section>
        <h3 className={label}>Example Shell call</h3>
        <div className="mt-2 whitespace-pre-wrap rounded-lg bg-slate-100 p-3 font-mono text-xs leading-5">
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
        <h3 className="text-xs font-semibold uppercase tracking-widest">Expected output</h3>
        <p className="mt-1">{guide.output}</p>
      </section>
    </div> : <section className="p-5 sm:p-6">
      <h3 className={label}>Registry entry</h3>
      <p className="mt-2 text-slate-600">This component has no worked example in Studio.</p>
    </section>}
    <footer className="flex flex-wrap gap-2 border-t border-slate-200 px-5 py-4 text-xs text-slate-600">
      <span className="font-semibold">Automation</span>Not yet implemented
    </footer>
  </article>;
}
