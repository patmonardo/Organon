import Link from 'next/link';
import { useEffect, useRef, useState } from 'react';
import type { Evidence, Workbook, Passage } from '@/data/agent/kosa';

type Reading = Workbook['reading'];
type Open = (passage: Passage) => void;

export function EvidenceList({ current, evidence, open }: { current: string; evidence: Evidence[]; open: Open }) {
  return evidence.map(({ verse, study, path, start, end, excerpt }) =>
    <details key={path + start} className="my-2 rounded-lg border border-slate-200 bg-white px-3 py-2">
      <summary className="cursor-pointer text-sm font-medium text-blue-800">{study} · {path.split('/').at(-1)} · L{start}{end !== start && '–' + end}</summary>
      <blockquote className="my-3 whitespace-pre-wrap border-l-2 border-teal-400 pl-3 font-serif text-base leading-7">{excerpt.replace(/^> ?/gm, '')}</blockquote>
      {verse !== current ? <Link prefetch={false} className="text-sm font-semibold text-blue-700 hover:underline"
        href={`/agent?verse=${verse}&passage=${study === 'Kārikā' ? 'karika' : 'bhasya'}.${start}.${end}`}>
        Read in {verse} →</Link> : <button onClick={() => open({ study: study === 'Kārikā' ? 'kārikā' : 'bhāṣya', start, end })}
        className="text-sm font-semibold text-blue-700 hover:underline">Read in context →</button>}
    </details>);
}

// A small reader for the editorial prose. Resolve verse references by ID, never
// turn a path supplied by Markdown into an external browser or filesystem request.
function inline(text: string, verse: string, open: Open) {
  return text.split(/(\[[^\]]+\]\([^)]+\)|\*\*[^*]+\*\*|\*[^*]+\*|`[^`]+`)/g).map((part, i) => {
    const link = part.match(/^\[([^\]]+)\]\(([^)]+)\)$/);
    if (link) {
      const [, label, target] = link;
      const ref = target.match(/VAK_([123]\.\d\d)(_bhasya)?(?:-[A-Z]+)?\.md(?:#L(\d+)(?:-L(\d+))?)?/);
      if (ref && ref[1] === verse && !target.includes('-WORKBOOK') && !target.includes('-DISTILLATION')) {
        return <button key={i} className="text-blue-700 underline decoration-blue-200 underline-offset-2"
          onClick={() => open({ study: ref[2] ? 'bhāṣya' : 'kārikā', start: Number(ref[3] ?? 1), end: Number(ref[4] ?? ref[3] ?? 1) })}>{label}</button>;
      }
      if (ref && ref[1] !== verse && (Number(ref[1]) <= 3.44)) {
        return <Link key={i} prefetch={false} className="text-blue-700 underline" href={'/agent?verse=' + ref[1]}>{label}</Link>;
      }
      return <span key={i} title={target}>{label}</span>;
    }
    if (part.startsWith('**')) return <strong key={i}>{part.slice(2, -2)}</strong>;
    if (part.startsWith('*')) return <em key={i}>{part.slice(1, -1)}</em>;
    if (part.startsWith('`')) return <code key={i}>{part.slice(1, -1)}</code>;
    return part;
  });
}

export function Prose({ body, verse, open }: { body: string; verse: string; open: Open }) {
  return <div className="space-y-3 leading-7">
    {body.trim().split(/\n\n+/).map((block, index) => {
      if (/^# |^\[(Study map|Chapter|Verse)\]|^---$/.test(block)) return null;
      if (block.startsWith('## ')) return <h3 key={index} className="pt-3 font-sans text-lg font-semibold">{inline(block.slice(3), verse, open)}</h3>;
      if (block.startsWith('|')) return <table key={index} className="w-full text-left font-sans text-sm">
        <tbody>{block.split('\n').filter((_, i) => i !== 1).map((row, i) =>
          <tr key={i} className="border-b border-slate-200 first:bg-slate-50 first:font-semibold">
            {row.split('|').slice(1, -1).map((v, j) => <td key={j} className="p-2 align-top">{inline(v.trim(), verse, open)}</td>)}
          </tr>)}</tbody></table>;
      const quote = block.startsWith('>');
      return <p key={index} className={quote ? 'border-l-2 border-teal-500 pl-4 italic' : ''}>
        {inline(block.replace(/^> ?/gm, '').replaceAll('\n', ' '), verse, open)}</p>;
    })}
  </div>;
}

export function Base({ reading, passage, open }: { reading: Reading; passage: Passage; open: Open }) {
  const lines = reading.base[passage.study];
  const pane = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const el = pane.current;
    const anchor = el?.querySelector<HTMLElement>('[data-anchor]');
    if (el && anchor) el.scrollTop = anchor.offsetTop - 30;
  }, [passage]);
  return <div className="space-y-3">
    <div className="flex flex-wrap gap-2">
      {(['kārikā', 'bhāṣya'] as const).map(study => <button key={study} aria-pressed={passage.study === study}
        onClick={() => open({ study, start: 1, end: 1 })}
        className="rounded-md bg-slate-100 px-3 py-1.5 text-sm font-semibold capitalize aria-pressed:bg-teal-800 aria-pressed:text-white">{study}</button>)}
      <select aria-label="Study section" className="min-w-0 max-w-full rounded-md border-slate-300 text-sm"
        value="" onChange={e => open({ study: passage.study, start: Number(e.target.value), end: Number(e.target.value) })}>
        <option value="" disabled>Jump to section</option>
        {lines.map((line, i) => line.startsWith('## ') && <option value={i + 1} key={i}>{line.slice(3)}</option>)}
      </select>
    </div>
    <p className="font-mono text-xs text-slate-500">{reading.study}{passage.study === 'bhāṣya' ? '_bhasya' : ''}.md</p>
    <div ref={pane} tabIndex={0} aria-label="Numbered study" className="relative max-h-[60vh] overflow-auto rounded-lg border border-slate-200 py-3">
      {lines.map((line, i) => <div key={i} data-anchor={i + 1 === passage.start || undefined}
        className={'flex px-3 leading-7 ' + (i + 1 >= passage.start && i + 1 <= passage.end ? 'bg-amber-100' : '')}>
        <span className="mr-3 w-7 shrink-0 select-none text-right font-mono text-xs leading-7 text-slate-500">{i + 1}</span>
        <span className={'whitespace-pre-wrap [overflow-wrap:anywhere] ' + (line.startsWith('#') ? 'font-bold' : 'font-serif')}>{line}</span>
      </div>)}
    </div>
  </div>;
}

export function Review({ claim }: { claim: Workbook['reading']['topics'][number]['claims'][number] }) {
  const key = 'organon.kosa.review.' + claim.id;
  const [message, setMessage] = useState('');
  const [note, setNote] = useState('');
  useEffect(() => {
    try { setNote(localStorage.getItem(key) ?? ''); }
    catch { setMessage('Local storage unavailable. Download to keep a copy.'); }
  }, [key]);
  function edit(value: string) {
    setNote(value);
    try {
      if (value) localStorage.setItem(key, value); else localStorage.removeItem(key);
      setMessage(value ? 'Draft saved in this browser.' : 'Draft cleared.');
    } catch { setMessage('Could not save in this browser. Download to keep a copy.'); }
  }
  function download() {
    const body = ['# Review of ' + claim.id, claim.label, claim.metadata.workbook + '#L' + claim.metadata.line,
      ...claim.metadata.evidence.map(e => e.path + '#L' + e.start + '-L' + e.end), '## Proposed judgment', note].join('\n\n');
    const a = document.createElement('a');
    a.href = URL.createObjectURL(new Blob([body], { type: 'text/markdown' }));
    a.download = claim.id + '-review.md';
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  }
  return <details className="rounded-lg border border-slate-200 p-4">
    <summary className="cursor-pointer font-semibold">Review this claim{note && ' · Draft'}</summary>
    <label className="mt-3 block text-sm">What warrants this reading? What would change your judgment or your next Task?
      <textarea value={note} onChange={e => edit(e.target.value)} rows={4}
        className="mt-2 w-full rounded-lg border-slate-300 text-sm" placeholder="Your own reading, objections and next steps"/>
    </label>
    <div className="flex flex-wrap items-center justify-between gap-2">
      <span role="status" className="text-xs text-slate-500">{message || 'Private to this browser. The Workbook stays unchanged.'}</span>
      <button disabled={!note.trim()} className="text-sm font-semibold text-blue-700 disabled:opacity-50" onClick={download}>Download review</button>
    </div>
  </details>;
}
