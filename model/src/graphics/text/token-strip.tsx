'use client';

import { Fragment } from 'react';

export type TokenSpan = { text: string; start: number; end: number };

// The Agent verifies the half-open UTF-8 ranges against source. Keep gaps
// intact and report an occurrence, since the same spelling may appear twice.
export function TokenStrip({ source, tokens, selected, onSelect }: {
  source: string;
  tokens: readonly TokenSpan[];
  selected: number;
  onSelect: (index: number) => void;
}) {
  const token = tokens[selected];
  if (!token) return <p role="status">No token selected.</p>;
  const bytes = new TextEncoder().encode(source);
  const decoder = new TextDecoder('utf-8', { ignoreBOM: true });
  return <div className="min-w-0 space-y-2">
    <div role="group" aria-label="Select a token" dir="auto"
      className="max-h-64 overflow-auto whitespace-pre-wrap rounded-xl border border-slate-200 bg-slate-50 p-4 font-serif text-xl leading-10 [overflow-wrap:anywhere]">
      {tokens.map(({ text, start, end }, i) => <Fragment key={start}>
        {decoder.decode(bytes.subarray(tokens[i - 1]?.end ?? 0, start))}
        <button type="button" aria-label={'Token ' + (i + 1) + ' · ' + text} aria-pressed={i === selected}
          title={'UTF-8 [' + start + ', ' + end + ')'} tabIndex={i === selected ? 0 : -1}
          onClick={() => onSelect(i)}
          onKeyDown={event => {
            const next = event.key === 'ArrowLeft' ? i - 1 : event.key === 'ArrowRight' ? i + 1
              : event.key === 'Home' ? 0 : event.key === 'End' ? tokens.length - 1 : undefined;
            if (next === undefined) return;
            event.preventDefault();
            if (!tokens[next]) return;
            onSelect(next);
            event.currentTarget.parentElement?.querySelectorAll('button')[next]?.focus();
          }}
          className="max-w-full rounded-md bg-white px-1 leading-8 text-slate-900 underline decoration-teal-500 decoration-2 underline-offset-4 hover:bg-teal-100 focus-visible:outline-2 focus-visible:outline-blue-600 aria-pressed:bg-teal-800 aria-pressed:text-white aria-pressed:no-underline">
          {text}
        </button>
      </Fragment>)}
      {decoder.decode(bytes.subarray(tokens.at(-1)!.end))}
    </div>
    <div role="status" className="flex flex-wrap gap-x-4 gap-y-1 text-sm tabular-nums text-slate-600">
      <span>Token {selected + 1} of {tokens.length}</span>
      <span>UTF-8 <code className="font-semibold text-teal-900">[{token.start}, {token.end})</code></span>
      <span>{token.end - token.start} of {bytes.length} bytes</span>
    </div>
  </div>;
}
