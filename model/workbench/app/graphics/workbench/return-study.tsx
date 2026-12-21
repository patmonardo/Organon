'use client';

import { useState } from 'react';
import Link from 'next/link';
import { ArrowRightIcon, CheckIcon, CodeBracketIcon, ExclamationTriangleIcon } from '@heroicons/react/24/outline';
import clsx from 'clsx';
import type { Workbench } from '@model/workbench';

export function ReturnStudy({ study }: { study: Workbench['study'] }) {
  const [choice, choose] = useState<'published' | 'ephemeral'>('published');
  const run = study[choice];
  const { job, judgment } = run;
  const stages = [
    { name: 'Program', icon: CodeBracketIcon, title: run.patterns.join(' → '),
      detail: run.mode + ' · ' + (run.requested ? 'Output graph ' + run.requested : 'No named graph requested') },
    { name: 'TaskDaemon', icon: CheckIcon, title: 'Job ' + job.state,
      detail: job.persistedGraph ? 'Published graph · ' + job.persistedGraph : 'The working graph stayed in memory.' },
    { name: 'Form', icon: judgment.satisfied ? CheckIcon : ExclamationTriangleIcon,
      title: judgment.satisfied ? 'Return accepted' : 'Return contract failed',
      detail: judgment.satisfied ? 'The receipt supplied the required evidence.' :
        'Missing evidence · ' + judgment.missingEvidenceKinds.join(', ') },
  ];
  return <section aria-label="Form evaluation study" className="grid overflow-hidden rounded-2xl border border-slate-200 lg:grid-cols-[5fr_6fr]">
    <div className="flex flex-col justify-center gap-5 bg-slate-950 bg-[radial-gradient(ellipse_at_top_right,#21416b,#0e1c36_80%)] p-6 text-white sm:p-8">
      <p className="text-xs font-semibold uppercase tracking-widest text-teal-300">Recorded study · PageRank</p>
      <h2 className="max-w-sm text-3xl font-semibold leading-tight tracking-tight sm:text-4xl">{study.question}</h2>
      <p className="text-sm leading-6 text-slate-200">{study.introduction}</p>
      <div role="group" aria-label="Recorded return" className="flex w-fit flex-wrap gap-1 rounded-lg bg-white/10 p-1">
        {(['published', 'ephemeral'] as const).map(value => <button key={value} type="button"
          aria-pressed={choice === value} onClick={() => choose(value)}
          className="rounded-md px-3 py-2 text-sm font-medium text-slate-200 hover:text-white aria-pressed:bg-white aria-pressed:text-blue-950">
          {value === 'published' ? 'Named graph' : 'In memory'}
        </button>)}
      </div>
    </div>
    <div className="min-w-0 space-y-4 p-5 sm:p-7">
      <ol aria-live="polite" className="text-sm">
        {stages.map(({ name, icon: Icon, title, detail }, i) => {
          const missing = i === 2 && !judgment.satisfied;
          return <li key={name} className="relative flex gap-3 pb-4 last:pb-0">
            {i < 2 && <span className="absolute bottom-0 left-4 top-8 border-l border-slate-200" />}
            <span className={clsx('grid size-8 shrink-0 place-items-center rounded-full',
              i === 0 ? 'bg-blue-50 text-blue-700' : missing ? 'bg-amber-100 text-amber-900' : 'bg-teal-50 text-teal-700')}>
              <Icon className="size-4" strokeWidth={2} />
            </span>
            <div className="min-w-0 flex-1">
              <div className="flex flex-wrap items-baseline justify-between gap-x-2">
                <strong className={clsx('break-words', !i && 'font-mono text-xs', missing && 'text-amber-900')}>{title}</strong>
                <span className="text-xs text-slate-500">{name}</span>
              </div>
              <p className="mt-1 text-slate-600">{detail}</p>
            </div>
          </li>;
        })}
      </ol>
      <div className="border-t border-slate-200 pt-4 text-sm">
        <h3 className="font-semibold">What can the Agent conclude?</h3>
        <p aria-live="polite" className="mt-1 leading-5 text-slate-700">{judgment.satisfied
          ? 'The computation met its contract. The receipt gives the Agent no grounds to claim that a graph was published.'
          : 'The graph holds the scores. The Form also required evidence of a Dataset artifact. The receipt supplied none.'}</p>
      </div>
      <div className="flex flex-wrap gap-x-5 gap-y-2 text-sm font-medium text-blue-700">
        <Link href={'/forms?run=' + choice} className="inline-flex items-center gap-1 hover:underline">
          Inspect this Form <ArrowRightIcon className="size-4" />
        </Link>
        <a href={'/forms/context?run=' + choice} className="inline-flex items-center gap-1 hover:underline">
          <CodeBracketIcon className="size-4" />Agent evidence
        </a>
      </div>
    </div>
  </section>;
}
