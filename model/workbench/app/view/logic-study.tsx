import Link from 'next/link';
import clsx from 'clsx';
import { ArrowLeftIcon, ArrowRightIcon, CodeBracketIcon } from '@heroicons/react/24/outline';
import { logicExercises } from '@model/analytics-readings';
import type { Investigation } from '@model/logic-study';

type Evidence = Investigation['evidence'];
const label = 'text-xs font-semibold uppercase tracking-widest';
const active = 'border-teal-300 bg-teal-300/10 text-teal-100';
const quiet = 'border-slate-600 bg-slate-800 text-slate-300';

function Choices({ study }: { study: Investigation }) {
  if (study.evidence.kind === 'language') return <Link href="/doctrine/logicframe/logic"
    className="mt-5 inline-flex items-center gap-2 text-sm font-medium text-teal-200 hover:underline">
    Test the two assessed texts in Logic <ArrowRightIcon className="size-4" />
  </Link>;
  const choices = study.evidence.kind === 'corpus' ? [['original', 'Original'], ['revised', 'Admit UNK']] :
      [['all', '∀ Every document'], ['exists', '∃ Some document']];
  return <nav aria-label="Compare evidence" className="mt-5 flex flex-wrap gap-2">
    {choices.map(([key, title]) => <Link key={key} scroll={false}
      href={study.exercise.href + '?select=' + encodeURIComponent(key)} aria-current={study.selected === key ? 'page' : undefined}
      className="rounded-lg border border-slate-500 px-3 py-2 text-sm font-medium hover:border-white aria-[current=page]:border-teal-200 aria-[current=page]:bg-teal-200 aria-[current=page]:text-slate-950">
      {title}
    </Link>)}
  </nav>;
}

function Diagram({ evidence }: { evidence: Evidence }) {
  if (evidence.kind === 'corpus') {
    const { annotation, annotations, verdict } = evidence;
    const bytes = new TextEncoder().encode(annotation.text);
    const decode = new TextDecoder();
    return <>
      <p className="font-mono text-xs text-slate-300">{annotation.document} · bytes [{annotation.start}, {annotation.end})</p>
      <p className="mt-3 font-serif text-3xl sm:text-4xl">
        {decode.decode(bytes.slice(0, annotation.start))}
        <mark className={verdict.refused ? 'bg-amber-300/15 text-amber-200' : 'bg-teal-300/15 text-teal-200'}>
          {decode.decode(bytes.slice(annotation.start, annotation.end))}
        </mark>
        {decode.decode(bytes.slice(annotation.end))}
      </p>
      <p className="mt-3 font-mono text-sm">loudly/{annotation.tag} → {verdict.refused ? 'refused' : 'accepted'}</p>
      <div className="mt-6 flex gap-1.5" aria-hidden="true">
        {Array.from({ length: annotations }, (_, i) => <span key={i} className={clsx('h-5 flex-1 rounded-sm',
          i < verdict.accepted ? 'bg-teal-300' : 'border border-dashed border-amber-300 bg-amber-300/20')} />)}
      </div>
      <p className="mt-2 text-sm text-slate-200">{verdict.accepted} accepted · {verdict.refused} refused across {evidence.documents} documents</p>
    </>;
  }
  if (evidence.kind === 'language') {
    const { row, comparison } = evidence;
    return <>
      <p className="mb-3 text-sm font-medium text-slate-200">Which words have an eighth letter?</p>
      <nav aria-label="Compare evidence" className="space-y-2">
        {comparison.map(item => <Link key={item.id} href={'?select=' + encodeURIComponent(item.text)}
          aria-label={item.text} aria-current={item.id === row.id ? 'page' : undefined} scroll={false}
          className={clsx('flex items-center gap-1 rounded-lg border p-1.5 hover:border-white sm:gap-3 sm:p-2',
            item.id === row.id ? active : quiet)}>
          <span className="grid flex-1 grid-cols-10 gap-px font-mono text-sm sm:gap-1 sm:text-xl">
            {Array.from(item.text).map((letter, i) => <span key={i} className={clsx('rounded py-1 text-center',
              i === 7 ? 'bg-violet-300 text-slate-950' : 'bg-white/10')}>{letter}</span>)}
          </span>
          <code className={clsx('w-10 text-right text-xs sm:w-12 sm:text-sm', item.decision === null && 'text-amber-200')}>
            {String(item.decision)}
          </code>
        </Link>)}
      </nav>
      <p className="mt-4 text-sm text-slate-200"><code>{row.id}</code> · {row.decision === null
        ? 'Ten letters, but the example skips the test for this document. Its witness remains.'
        : Array.from(row.text).length + ' letters · ' + (row.decision ? 'above' : 'below') + ' the threshold of seven'}</p>
    </>;
  }
  return <>
    <p className="mb-3 flex flex-wrap items-center justify-between gap-2 font-mono text-sm">
      <span>{evidence.claim.formula}</span><strong className="text-teal-200">{String(evidence.claim.truth)}</strong>
    </p>
    {evidence.domain.map(row => <div key={row.id} className={clsx('mt-2 flex items-center gap-2 rounded-lg border p-2',
      row.id === evidence.decisive.id ? active : quiet)}>
      <div className="grid flex-1 grid-cols-8 gap-0.5 font-mono text-base sm:gap-1 sm:text-xl">
        {Array.from(row.text).map((letter, i) => <span key={i} className={clsx('rounded py-1 text-center',
          i < 7 ? 'bg-white/10' : 'bg-violet-300 text-slate-950')}>{letter}</span>)}
      </div>
      <span className="w-12 text-center font-mono text-sm">{String(row.long)}</span>
    </div>)}
    <p className="mt-3 text-sm text-slate-200">Long requires an eighth character. Each cell holds one Unicode scalar value.</p>
  </>;
}

function Ground({ evidence }: { evidence: Evidence }) {
  if (evidence.kind === 'corpus') {
    const { verdict } = evidence;
    return <>
      <h2 className="text-xl font-semibold">{'ground' in verdict ? 'Why the tag was refused' : 'Why the old version still matters'}</h2>
      {'ground' in verdict ? <>
        <p>The dictionary supplied its fallback tag. The guideline then gave this reason for refusing it.</p>
        <code className="block text-amber-900">{verdict.ground}</code>
      </> : <p>Adding UNK under word licenses the fallback. The Kernel classified this change as {verdict.compatibility}.
        The layer still carries the earlier version, and every annotation now conforms. We still have to decide whether “loudly” is an adverb.</p>}
      <p className="font-mono text-xs">Tagged under {evidence.pinned}<br />Checked under {verdict.guideline}</p>
    </>;
  }
  if (evidence.kind === 'language') return <>
    <h2 className="text-xl font-semibold">Follow the witness</h2>
    <p>The query follows the judgment to a value, then to its source. Switch documents to see which hash changes. The fingerprint covers the whole query result.</p>
    <p className="text-xs font-medium">Source for {evidence.row.id}<code className="mt-1 block break-all text-blue-800">{evidence.row.source}</code></p>
    <p className="text-xs font-medium">Live and reopened result<code className="mt-1 block break-all">{evidence.fingerprint}</code></p>
  </>;
  const { decisive } = evidence;
  return <>
    <h2 className="text-xl font-semibold">{decisive.long ? 'A witness' : 'A counterexample'} · {decisive.text}</h2>
    <p>“{decisive.text}” has {decisive.length} characters. {decisive.long
      ? 'One document satisfies Long. That establishes the existential claim.'
      : 'One document falls outside Long. That defeats the universal claim.'}</p>
    <p>This example starts with two assessed texts. The unassessed document from the Language study lies outside this domain.</p>
  </>;
}

export function LogicInvestigation({ study }: { study: Investigation }) {
  const { lesson, exercise, evidence, fixture, selected } = study;
  const number = exercise.exemplar.slice(0, 3);
  return <main className="mx-auto max-w-6xl space-y-5 text-slate-900 [overflow-wrap:anywhere]">
    <header className="flex flex-wrap items-center justify-between gap-3 text-sm font-medium text-blue-700">
      <Link className="inline-flex items-center gap-2 hover:underline" href="/doctrine"><ArrowLeftIcon className="size-4" />Doctrine</Link>
      <a className="inline-flex items-center gap-2 hover:underline" href={exercise.href + '/context?select=' + encodeURIComponent(selected)}>
        <CodeBracketIcon className="size-5" />Agent evidence
      </a>
    </header>
    <div className="overflow-hidden rounded-2xl bg-[#101d36] text-white">
      <nav aria-label="LogicFrame studies" className="flex flex-wrap gap-x-3 border-b border-slate-700 px-4 pt-2 sm:px-7">
        {logicExercises.map(item => <Link key={item.href} href={item.href} aria-current={item.slug === evidence.kind ? 'page' : undefined}
          className="border-b-2 border-transparent py-3 text-sm font-medium text-slate-300 hover:text-white aria-[current=page]:border-teal-300 aria-[current=page]:text-teal-200">
          <span className="mr-1 hidden font-mono text-xs sm:inline">{item.exemplar.slice(0, 3)}</span> {item.component}
        </Link>)}
      </nav>
      <div className="grid items-center gap-6 p-4 sm:p-7 xl:grid-cols-2">
        <div>
          <p className={label + ' text-teal-300'}>LogicFrame · Exemplar {number}</p>
          <h1 className="mt-3 text-3xl font-semibold tracking-tight sm:text-4xl">{exercise.question}</h1>
          <p className="mt-3 text-sm leading-6 text-slate-200">{exercise.reading}</p>
          <Choices study={study} />
        </div>
        <section aria-label="Recorded result" aria-live="polite" className="rounded-xl border border-slate-600 bg-slate-950/30 p-4 sm:p-6">
          <Diagram evidence={evidence} />
        </section>
      </div>
    </div>
    <div className="grid gap-6 text-sm leading-6 lg:grid-cols-2">
      <section className="space-y-3 rounded-xl border border-slate-200 p-5"><Ground evidence={evidence} /></section>
      <section className="min-w-0 space-y-3 p-2 sm:p-5">
        <h2 className="text-xl font-semibold">Principle</h2>
        <p>{lesson.principle}</p>
        {lesson.queries.map(query => <pre key={query} tabIndex={0} className="overflow-auto whitespace-pre-wrap rounded-lg bg-slate-900 p-3 text-xs leading-5 text-teal-100">
          {query}
        </pre>)}
        <details>
          <summary className="cursor-pointer font-medium text-blue-700">Read Exemplar {number}</summary>
          <pre tabIndex={0} className="mt-3 max-h-96 overflow-auto whitespace-pre-wrap rounded-lg bg-slate-50 p-4 text-xs leading-5">{lesson.text}</pre>
        </details>
        <p className="text-xs text-slate-600">Rust recording · gds/fixtures.old/{fixture}</p>
        <code className="block select-all rounded-lg bg-slate-100 p-3 text-xs">cargo run --locked -p gds --example {exercise.example}</code>
      </section>
    </div>
  </main>;
}
