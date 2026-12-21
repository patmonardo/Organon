'use client';

import { useState } from 'react';
import Link from 'next/link';
import clsx from 'clsx';
import { ArrowLeftIcon, ArrowRightIcon, CodeBracketIcon, CommandLineIcon,
  BeakerIcon, CircleStackIcon, ScaleIcon } from '@heroicons/react/24/outline';
import { documentReading, premises, type DocumentStudy, type Premise } from '@data/schema/document-study';
import { AnimalMark } from './animal-mark';
import type { chapters as readingPath, lesson as exemplar } from '@model/document-study';

const icons = [CircleStackIcon, BeakerIcon, ScaleIcon];

export function DocumentInvestigation({ study, chapters, lesson }: {
  study: DocumentStudy; chapters: typeof readingPath; lesson: typeof exemplar;
}) {
  const [sort, choose] = useState<Premise>('dog');
  const [id, inspect] = useState(() => study.documents.find(d => d.text === 'cat')!.id);
  const [frame, focus] = useState(2);
  const selected = documentReading(study, sort, id)!;
  const { document, feature, value, rule, result, predicate, refusal } = selected;
  const siblings = study.documents.filter(d => d.source === document.source && d.id !== id);
  const query = new URLSearchParams({ premise: sort, document: id });
  const columns = 'grid grid-cols-[1fr_0.7fr_1.2fr] gap-1 items-center px-1 sm:px-4';
  const labels = [document.id, feature + ' = ' + value, 'is_mammal · ' + (result ?? 'undetermined')];
  return <main className="mx-auto max-w-6xl space-y-6 text-slate-900 [overflow-wrap:anywhere]">
    <header className="flex flex-wrap items-center justify-between gap-3 text-sm font-medium text-blue-700">
      <Link href="/doctrine" className="inline-flex items-center gap-2 hover:underline">
        <ArrowLeftIcon className="size-4" />Doctrine
      </Link>
      <div className="flex flex-wrap items-center gap-4">
        <Link href="/doctrine/shell?component=analytics.execute" className="inline-flex items-center gap-2 hover:underline">
          <CommandLineIcon className="size-5" />Shell
        </Link>
        <a href={'/doctrine/documents/context?' + query} className="inline-flex items-center gap-2 hover:underline">
          <CodeBracketIcon className="size-5" />Agent evidence
        </a>
      </div>
    </header>
    <div className="grid items-center gap-6 rounded-2xl bg-[#101d36] p-4 text-white sm:p-7 xl:grid-cols-[.85fr_1.15fr]">
      <div>
        <p className="text-xs font-semibold uppercase tracking-widest text-teal-300">Three Frames · Exemplar 037</p>
        <h1 className="mt-3 text-3xl font-semibold tracking-tight sm:text-4xl">Why is the cat undetermined?</h1>
        <p className="mt-3 text-sm leading-6 text-slate-200">The Model puts both dogs and cats under mammal. The rule starts with just one of them. Switch the premise and follow the middle row.</p>
        <div role="group" aria-label="Choose a premise" className="mt-5 flex w-fit gap-1 rounded-lg bg-slate-700/70 p-1">
          {premises.map(key => <button key={key} type="button" aria-pressed={sort === key} onClick={() => choose(key)}
            className="rounded-md px-3 py-2 text-sm font-medium text-slate-100 aria-pressed:bg-white aria-pressed:text-blue-950">
            {study.runs[key].predicate} → Mammal
          </button>)}
        </div>
      </div>
      <div className="min-w-0 space-y-2 text-xs sm:text-sm" role="group" aria-label="Recorded documents">
        <div className={clsx(columns, 'pb-1 font-mono text-xs text-slate-300')}><span>fileid</span><span>{feature}</span><span>is_mammal</span></div>
        {study.documents.map(doc => {
          const row = documentReading(study, sort, doc.id)!;
          return <button type="button" key={doc.id} aria-pressed={doc.id === id} aria-label={'Inspect ' + doc.id}
            onClick={() => inspect(doc.id)}
            className={clsx(columns, 'w-full rounded-xl border border-slate-600 bg-[#172946] py-4 text-left transition-colors hover:border-blue-300 aria-pressed:border-teal-300 aria-pressed:bg-[#184054]')}>
            <span className="flex flex-col items-start gap-1 font-medium sm:flex-row sm:items-center sm:gap-2"><AnimalMark animal={doc.text} className="size-7 shrink-0 sm:size-10" />{doc.id}</span>
            <span className="font-mono">{String(row.value)}</span>
            <span className={clsx('font-semibold', row.result ? 'text-teal-200' : 'text-amber-200')}>{row.result ? 'True' : 'Undetermined'}</span>
          </button>;
        })}
        <p className="flex flex-wrap justify-between gap-1 pt-1 text-xs text-slate-300"><span>Recorded in Rust · Select a row</span>
          <span>3 documents · 2 sources</span></p>
      </div>
    </div>
    <section aria-labelledby="trace-heading">
      <div className="mb-4 flex flex-wrap items-baseline justify-between gap-2">
        <h2 id="trace-heading" className="text-xl font-semibold">Follow the judgment</h2>
        <span className="text-sm text-slate-600">Select a Frame to inspect its evidence</span>
      </div>
      <div role="group" aria-label="Inspect a Frame" className="grid gap-3 lg:grid-cols-3">
        {chapters.map(({ frame: title, entries }, i) => {
          const Icon = icons[i];
          return <button key={title} type="button" aria-pressed={i === frame} onClick={() => focus(i)}
          className="group flex items-center gap-3 rounded-xl border border-slate-200 p-3 text-left hover:border-blue-400 aria-pressed:border-blue-600 aria-pressed:bg-blue-50 sm:p-4">
          <Icon className="size-6 shrink-0 text-blue-700" />
          <span>
            <span className="block font-semibold">{title}</span>
            <span className="block text-xs text-slate-600">{entries.map(row => row.component).join(' · ')}</span>
            <span className="mt-2 block text-sm font-medium text-blue-800">{labels[i]}</span>
          </span>
          </button>;
        })}
      </div>
      <div aria-live="polite" aria-atomic="true" className="mt-4 rounded-xl border border-slate-200 p-5 sm:p-6">
        {frame === 0 && <>
          <h3 className="font-semibold">Which document supplied the word?</h3>
          <p className="mt-2 max-w-3xl text-sm leading-6">{id} contains “{document.text}”.
            {' '}{siblings.length ? <>It shares its source with {siblings[0].id}. The two file IDs keep the observations separate.</>
              : 'Only this document uses that source. The other two documents share a source.'}</p>
          <p className="mt-3 font-mono text-xs text-slate-600">Source · {document.source}</p>
          <p className="mt-3 max-w-3xl text-sm leading-6">The Plan keeps every row where {feature} has a value. A false result is still a value, so all three rows reach Logic.</p>
        </>}
        {frame === 1 && <>
          <h3 className="font-semibold">Which question can we ask?</h3>
          <p className="mt-2 text-sm leading-6">The schema admits {feature}. For {id}, the test is <code>“{document.text}” = “{sort}”</code>. It returns <strong>{String(value)}</strong>.</p>
          <p className="mt-2 text-sm leading-6">The same schema refuses <strong>{refusal.feature}</strong> before it can produce a column. Adding another document would leave the schema unchanged.</p>
          <p className="mt-3 rounded-lg bg-amber-50 p-3 text-sm text-amber-950">{refusal.ground}</p>
          <p className="mt-3 font-mono text-xs text-slate-600">{selected.model} · {selected.plan}</p>
        </>}
        {frame === 2 && <>
          <h3 className="font-semibold">{result ? 'The rule applies to this document.' : 'The rule leaves this document open.'}</h3>
          <p className="mt-2 max-w-3xl text-sm leading-6">{id} says “{document.text}”.
            {' '}{result ? <>The Feature is true, the text witnesses the sort “{sort}”, and the schema places {sort} under {rule.general}. The subsort rule licenses the conclusion.</>
              : <>The premise {predicate}(x) is false here. A rule that takes us from {sort} to mammal tells us nothing further about this {document.text}. Try the other premise.</>}</p>
          <div className="mt-4 flex flex-wrap gap-3 font-mono text-sm">
            <span className="rounded-md bg-teal-50 px-3 py-2 text-teal-900">∃x {predicate}(x) · {String(selected.some)}</span>
            <span className="rounded-md bg-violet-50 px-3 py-2 text-violet-900">∀x {predicate}(x) · {String(selected.all)}</span>
          </div>
          <p className="mt-3 text-sm leading-6">{value ? 'This row witnesses the existential claim.' : 'This row is a counterexample to the universal claim.'} Both formulas range over the three documents.</p>
        </>}
      </div>
    </section>
    <section className="border-t pt-5">
      <h2 className="font-semibold">Principle</h2>
      <p className="mt-2 max-w-3xl text-sm leading-6 text-slate-700">{lesson.principle}</p>
      <details className="mt-3 text-sm">
        <summary className="cursor-pointer font-medium text-blue-700">Exemplar 037 · Doctrine Markdown</summary>
        <pre tabIndex={0} className="mt-3 max-h-96 overflow-auto whitespace-pre-wrap rounded-lg bg-slate-50 p-4 text-xs leading-5">{lesson.text}</pre>
      </details>
    </section>
    <section className="border-t pt-5" aria-label="Further reading">
      <h2 className="text-xl font-semibold">Explore {chapters[frame].frame}</h2>
      <p className="mb-3 mt-1 text-sm text-slate-600">Each question opens a separate Rust exercise. Select another Frame above to change the reading list.</p>
      {chapters[frame].entries.map(entry => <details key={entry.example} className="border-b py-3 text-sm">
        <summary className="cursor-pointer font-medium hover:text-blue-700">
          <span className="mr-2 text-blue-700">{entry.component}</span>{entry.question}
        </summary>
        <p className="mt-3 max-w-3xl leading-6 text-slate-700">{entry.reading}</p>
        {entry.href && <Link href={entry.href} className="mt-3 inline-flex items-center gap-2 font-medium text-blue-700 hover:underline">
          Explore the {entry.component} study <ArrowRightIcon className="size-4" />
        </Link>}
        <code className="mt-3 block rounded-lg bg-slate-100 p-3">cargo run --locked -p gds --example {entry.example}</code>
      </details>)}
      <div className="mt-4 flex flex-wrap justify-between gap-3 text-sm font-medium text-blue-700">
        <Link href="/doctrine?example=dataset_bf_path_gql_scope#studies" className="inline-flex items-center gap-2 hover:underline">
          <ArrowLeftIcon className="size-4" />Compare the birds in 036
        </Link>
        <Link href="/analytics#studies" className="inline-flex items-center gap-2 hover:underline">
          Count observations in Analytics <ArrowRightIcon className="size-4" />
        </Link>
      </div>
    </section>
  </main>;
}
