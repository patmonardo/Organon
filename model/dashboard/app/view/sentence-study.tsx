import { useState } from 'react';
import { ArrowRightIcon, CodeBracketIcon } from '@heroicons/react/24/outline';
import clsx from 'clsx';
import { type SentenceStudy, testVerb } from '@data/schema/doctrine';

function SentenceGraph({ study, reading, choose }: {
  study: SentenceStudy;
  reading: NonNullable<ReturnType<typeof testVerb>>;
  choose: (sentence: string, verb: string) => void;
}) {
  const { sentence, subject, candidate } = reading;
  const node = 'absolute flex h-[19%] min-h-9 -translate-y-1/2 items-center justify-center rounded-xl border text-[clamp(13px,3.8cqw,20px)] font-semibold transition-colors focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-white';
  return <div className="relative mx-auto aspect-[5/3] w-full max-w-xl [container-type:inline-size]" role="group" aria-label="Choose a sentence and a verb">
    <svg className="absolute inset-0 size-full" viewBox="0 0 500 300" aria-hidden="true">
      {study.sentences.map((s, index) => {
        // Line up the attested verbs, even if the query returned candidates in a different order.
        const action = study.subject.actions.find(v => v.id === s.verbId)!;
        const direct = s.id === sentence.id;
        const viaSubject = action.id === candidate.id;
        const mint = direct ? '#5eead4' : '#64748b';
        const gold = viaSubject ? '#fcd34d' : '#64748b';
        return <g key={s.id}>
          <g transform={index ? 'translate(0 300) scale(1 -1)' : undefined} fill="none" strokeWidth="2">
            <path d="M78 57 Q78 20 124 20 H401 Q445 20 445 54" stroke={mint} />
            <path d="m439 47 6 7 6-7" stroke={mint} />
            <path d="M154 85 Q194 85 227 120" stroke={mint} strokeDasharray="5 4" />
            <path d="m217 118 10 2-2-10" stroke={mint} />
            <path d="M309 120 Q345 85 394 85" stroke={gold} strokeDasharray="5 4" />
            <path d="m386 79 8 6-8 6" stroke={gold} />
          </g>
          <g textAnchor="middle" fontSize="16" fontWeight="600">
            <rect x="214" y={index ? 265 : 5} width="106" height="30" rx="15" fill="#13243f" stroke={mint} />
            <text x="267" y={index ? 285 : 25} fill={direct ? mint : '#b1c3d8'}>VERB · {s.verbLink}</text>
            <text x="199" y={index ? 233 : 76} fill={direct ? mint : '#b1c3d8'}>{s.subjectLink}</text>
            <text x="352" y={index ? 233 : 76} fill={viaSubject ? gold : '#b1c3d8'}>{action.link}</text>
          </g>
        </g>;
      })}
      <circle cx="267" cy="150" r="56" fill="#a78bfa" fillOpacity=".08" />
      <circle cx="267" cy="150" r="49" fill="#302d58" stroke="#c4b5fd" strokeWidth="1.5" />
      <text x="267" y="143" fontSize="15" textAnchor="middle" fill="#d8ccff">Subject</text>
      <text x="267" y="169" fontSize="22" textAnchor="middle" fontWeight="600" fill="white">{subject.text}</text>
    </svg>
    {study.sentences.map((s, index) => {
      const top = index ? '71.67%' : '28.33%';
      const idle = 'border-slate-500 bg-[#1b3050] text-slate-100 hover:border-white';
      return <div key={s.id}>
        <button type="button" style={{ top }} aria-pressed={s.id === sentence.id} onClick={() => choose(s.id, candidate.id)}
          className={clsx(node, 'left-0 w-[31%]', s.id === sentence.id ? 'border-teal-200 bg-teal-200 text-teal-950' : idle)}>
          {s.text}
        </button>
        <button type="button" style={{ top }} aria-pressed={s.verbId === candidate.id} onClick={() => choose(sentence.id, s.verbId)}
          className={clsx(node, 'right-0 w-[21%]', s.verbId === candidate.id ? 'border-amber-200 bg-amber-200 text-amber-950' : idle)}>
          {s.verb}
        </button>
      </div>;
    })}
  </div>;
}

export function VerbStudy({ study, example, open }: {
  study: SentenceStudy; example: string; open: (example: string) => void;
}) {
  const [first, second] = study.sentences;
  const [reading, select] = useState(() => testVerb(study, first.id, second.verbId)!);
  const { sentence, candidate, attested } = reading;
  const query = new URLSearchParams({ example, sentence: sentence.id, verb: candidate.id });
  return <div className="grid items-center gap-x-6 gap-y-4 p-5 sm:p-7 lg:grid-cols-[0.9fr_1.1fr]">
    <div>
      <div className="text-xs font-semibold uppercase tracking-widest text-teal-300">Language · Exemplar 036</div>
      <h2 className="mt-3 text-2xl font-semibold tracking-tight sm:text-3xl">What did the birds do?</h2>
      <p className="mt-3 text-sm leading-6 text-slate-200">Pick a sentence on the left and a verb on the right. Follow the solid line to see which verb the sentence uses.</p>
    </div>
    <div className="-mx-2 bg-[radial-gradient(ellipse_at_center,#213a5c,transparent_72%)] sm:mx-0 lg:col-start-2 lg:row-span-2 lg:row-start-1">
      <SentenceGraph study={study} reading={reading} choose={(s, v) => select(testVerb(study, s, v)!)} />
    </div>
    <div>
      <div aria-live="polite" aria-atomic="true" className="border-t border-slate-600 pt-3">
        <p className={clsx('font-semibold', attested ? 'text-teal-200' : 'text-amber-200')}>
          “{candidate.text}” {attested ? 'appears in this sentence' : 'is only a candidate here'}
        </p>
        <p className="mt-1 text-sm leading-6 text-slate-200">The path through “{reading.subject.text}” ({sentence.subjectLink} → {candidate.link}) reaches “{candidate.text}”.
          {' '}The sentence links directly to “{sentence.verb}” through <strong className="text-teal-200">{sentence.verbLink}</strong>.</p>
      </div>
      <div className="mt-4 flex flex-wrap items-center gap-x-5 gap-y-2 text-sm font-medium">
        <button type="button" onClick={() => open(example)} className="inline-flex items-center gap-1.5 text-teal-200 hover:underline">
          Read Exemplar 036 <ArrowRightIcon className="size-4" />
        </button>
        <a href={'/doctrine/context?' + query} className="inline-flex items-center gap-1.5 text-blue-200 hover:underline">
          <CodeBracketIcon className="size-4" />Agent evidence
        </a>
      </div>
    </div>
  </div>;
}

// These are readings of the two COLLECT results, not queries against a live graph.
export function SentenceResults({ study, queries }: { study: SentenceStudy; queries: string[] }) {
  const [direct, requireVerb] = useState(false);
  return <div className="mt-4 border-t border-blue-200 pt-4 text-sm">
    <label className="flex cursor-pointer items-center gap-2 font-medium">
      <input type="checkbox" className="rounded border-blue-400 text-blue-700"
        checked={direct} onChange={event => requireVerb(event.target.checked)} />
      Require a direct VERB link
    </label>
    <pre className="my-3 whitespace-pre-wrap rounded-lg bg-[#101d36] p-3 text-xs leading-6 text-slate-100">
      {queries[direct ? 1 : 0].split('\n').map(line =>
        <span key={line} className={clsx('block', line.startsWith('WHERE') && 'font-bold text-teal-200')}>{line}</span>)}
    </pre>
    <div aria-live="polite" aria-atomic="true">
      <p className="mb-2 text-xs font-medium text-slate-600">Recorded matches · {direct ? 'Observed' : 'Possible'}</p>
      {study.sentences.map(s => <div key={s.id} className="flex flex-wrap items-center gap-2 border-t border-blue-200 py-2">
        <span className="mr-auto">{s.text}</span>
        {study.subject.actions.filter(a => !direct || a.id === s.verbId).map(a =>
          <span key={a.id} className="rounded bg-white px-2 py-1 font-medium text-blue-900">
            {a.text} · {direct ? s.verbLink : a.link}
          </span>)}
      </div>)}
    </div>
  </div>;
}
