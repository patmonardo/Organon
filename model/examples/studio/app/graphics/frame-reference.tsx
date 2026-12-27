import { useState, type ReactNode } from 'react';
import { BookOpenIcon, ChevronDownIcon, ClipboardDocumentIcon } from '@heroicons/react/24/outline';

type ReferenceProps = {
  language: string;
  title: string;
  example: string;
  expected: ReactNode;
  limits: ReactNode;
  exercise?: ReactNode;
  children: ReactNode;
};

function Example({ title, example, expected }: Pick<ReferenceProps, 'title' | 'example' | 'expected'>) {
  const [feedback, report] = useState('');
  async function copy() {
    try { await navigator.clipboard.writeText(example); report('Copied'); }
    catch { report('Select the code to copy it manually.'); }
  }
  return <figure className="min-w-0 overflow-hidden rounded-xl bg-slate-950 text-slate-100">
    <figcaption className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-700 px-4 py-3">
      <span className="font-semibold">{title}</span>
      <button type="button" aria-label="Copy example" onClick={copy} className="flex items-center gap-1.5 text-xs font-medium text-teal-200 hover:text-white">
        <ClipboardDocumentIcon className="size-4" /><span role="status">{feedback || 'Copy example'}</span>
      </button>
    </figcaption>
    <pre className="overflow-x-auto p-4 text-xs leading-5 whitespace-pre-wrap [overflow-wrap:anywhere]"><code>
      {example.split(/("[^"]*"|\bconst\b|\b\w+(?=\())/).map((part, i) => i % 2 === 0 ? part :
        <span key={i} className={part === 'const' ? 'text-violet-300' : part.startsWith('"') ? 'text-teal-300' : 'text-sky-300'}>{part}</span>)}
    </code></pre>
    <p className="border-t border-slate-700 px-4 py-3 text-sm text-slate-300">
      <strong className="mr-3 text-slate-100">Expected result</strong>{expected}
    </p>
  </figure>;
}

export function FrameReference({ language, title, example, expected, limits, exercise, children }: ReferenceProps) {
  // A fragment targeting the reference body lets the browser set `open`
  // before React hydrates. Keep that native disclosure state.
  return <details suppressHydrationWarning className="group rounded-xl border border-slate-200 bg-white text-sm text-slate-600">
    <summary className="flex cursor-pointer list-none items-center gap-2 px-4 py-3 font-semibold text-slate-900 hover:text-blue-700">
      <BookOpenIcon className="size-5 text-blue-700" />{language} language reference
      <ChevronDownIcon className="ml-auto size-4 text-slate-500 group-open:rotate-180" />
    </summary>
    <div id={language.toLowerCase() + '-reference'} className="grid scroll-mt-16 items-start gap-6 border-t border-slate-200 p-4 @4xl/studio:grid-cols-[1fr_1.15fr] @4xl/studio:p-6">
      <dl className="space-y-5 leading-6 [&_dt]:mb-1 [&_dt]:text-base [&_dt]:font-semibold [&_dt]:text-slate-900 [&_code]:text-[0.8125rem] [&_code]:text-blue-800">
        {children}
      </dl>
      <div className="min-w-0 space-y-4">
        <Example key={example} title={title} example={example} expected={expected} />
        {exercise && <p className="leading-6">{exercise}</p>}
      </div>
    </div>
    <p className="border-t border-slate-200 px-5 py-3 text-xs leading-5">
      <strong className="mr-2 text-slate-800">Inline limits</strong>{limits}
    </p>
  </details>;
}
