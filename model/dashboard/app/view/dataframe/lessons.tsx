'use client';

import { useState } from 'react';
import Link from 'next/link';
import { ArrowRightIcon } from '@heroicons/react/24/outline';
import { DoctrineLesson, titles } from './doctrine';
import type { DoctrineStudies, ArithmeticStudy, LabelStudy, NestedStudy, SelectionStudy } from '@data/schema/dataframe';
import { ArithmeticLesson } from './arithmetic';
import { LabelLesson } from './labels';
import { NestedLesson } from './nested';
import { SelectionLesson } from './selection';

const lessons = ['Arithmetic', 'Compare, filter & summarize', 'Clean & count labels', 'Price an order'] as const;

export function DataFrameLessons({ arithmetic, selection, labels, nested, studies }: {
  arithmetic: ArithmeticStudy; selection: SelectionStudy; labels: LabelStudy; nested: NestedStudy; studies: DoctrineStudies;
}) {
  const [lesson, setLesson] = useState(0);
  return <main className="mx-auto max-w-6xl space-y-5 text-slate-900">
    <header className="flex flex-wrap items-start justify-between gap-3">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">DataFrame</h1>
        <p className="mt-1 text-sm text-slate-600">A Frame is a table. Each column is a Series.</p>
      </div>
      <Link className="inline-flex items-center gap-2 text-sm font-medium text-blue-700 hover:underline" href="/baseframe">
        See tables in BaseFrame <ArrowRightIcon className="size-4" />
      </Link>
    </header>
    <div className="flex flex-wrap gap-2" role="group" aria-label="DataFrame lessons">
      {[...lessons, ...titles].map((label, i) => <button type="button" key={label} onClick={() => setLesson(i)}
        aria-pressed={lesson === i}
        className="rounded-lg bg-slate-100 px-3 py-2 text-sm font-medium hover:bg-blue-100 aria-pressed:bg-blue-700 aria-pressed:text-white">
        {label}
      </button>)}
    </div>
    {lesson === 0 && <ArithmeticLesson data={arithmetic} />}
    {lesson === 1 && <SelectionLesson data={selection} />}
    {lesson === 2 && <LabelLesson data={labels} />}
    {lesson === 3 && <NestedLesson data={nested} />}
    {lesson >= lessons.length && <DoctrineLesson key={lesson} data={studies} lesson={lesson - lessons.length} />}
  </main>;
}
