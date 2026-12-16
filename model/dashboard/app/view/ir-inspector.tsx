'use client';

import { useState } from 'react';
import { ArrowDownTrayIcon, ChevronDownIcon, CodeBracketSquareIcon } from '@heroicons/react/24/outline';

export type IrSection = { label: string; description: string; value: unknown };

export function IrInspector({ title, source, sections }: {
  title: string;
  source: string;
  sections: IrSection[];
}) {
  const [open, setOpen] = useState(false);
  const [selected, setSelected] = useState('');
  const current = sections.find(section => section.label === selected) ?? sections[0];

  function download() {
    const data = JSON.stringify({ source, sections }, null, 2);
    const url = URL.createObjectURL(new Blob([data], { type: 'application/json' }));
    const link = document.createElement('a');
    link.href = url;
    link.download = 'organon-ir.json';
    link.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }

  return (
    <section aria-label={title} className="min-w-0 rounded-xl border border-slate-200 bg-white text-sm">
      <button type="button" aria-expanded={open} onClick={() => setOpen(!open)}
        className="flex w-full items-center gap-2 rounded-xl px-4 py-3 text-left font-semibold text-blue-700 hover:bg-blue-50">
        <CodeBracketSquareIcon className="size-5 shrink-0" />
        {title}
        <ChevronDownIcon className={'ml-auto size-4 shrink-0 ' + (open ? 'rotate-180' : '')} />
      </button>
      {open && <div className="space-y-3 border-t border-slate-200 p-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <span className="text-xs text-slate-600">{source}</span>
          <button type="button" onClick={download} className="flex items-center gap-1 text-blue-700 hover:underline">
            <ArrowDownTrayIcon className="size-4" />Download IR
          </button>
        </div>
        <div role="group" aria-label="IR sections" className="flex flex-wrap gap-1.5">
          {sections.map(section => (
            <button key={section.label} type="button" aria-pressed={section === current}
              className={'rounded-md px-3 py-1.5 font-medium ' + (section === current
                ? 'bg-blue-700 text-white' : 'bg-slate-100 text-slate-700 hover:bg-slate-200')}
              onClick={() => setSelected(section.label)}>{section.label}</button>
          ))}
        </div>
        <p className="text-slate-600">{current.description}</p>
        <pre key={current.label} aria-label={current.label} tabIndex={0}
          className="max-h-[55vh] overflow-auto rounded-lg bg-slate-950 p-4 text-xs leading-5 text-slate-100">
          {JSON.stringify(current.value, null, 2)}
        </pre>
      </div>}
    </section>
  );
}
