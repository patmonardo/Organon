'use client';

import { useState } from 'react';
import { H1 } from '@/runtime/ui';
import { Workspace } from './workspace';
import type { DataFrameModel } from '@/controller/dataframe';
import { ArithmeticLesson } from './arithmetic';
import { SelectionLesson } from './selection';
import { LabelLesson } from './labels';
import { NestedLesson } from './nested';
import { DoctrineLesson } from './doctrine';

const bakery = [
  ['arithmetic', 'Arithmetic'],
  ['selection', 'Compare, filter & summarize'],
  ['labels', 'Clean & count labels'],
  ['nested', 'Price an order'],
] as const;
const doctrine = [
  ['types', '042 · Types'],
  ['clock', '043 · Clock'],
  ['predicates', '044 · Predicates'],
  ['scope', '045 · Scope'],
  ['windows', '046 · Windows'],
] as const;
const lessons = [...bakery, ...doctrine];
type Lesson = typeof lessons[number][0];

function Experiment({ lesson, model }: { lesson: Lesson; model: DataFrameModel }) {
  switch (lesson) {
    case 'arithmetic': return <ArithmeticLesson data={model.arithmetic} />;
    case 'selection': return <SelectionLesson data={model.selection} />;
    case 'labels': return <LabelLesson data={model.labels} />;
    case 'nested': return <NestedLesson data={model.nested} />;
    default: return <DoctrineLesson key={lesson} data={model.studies} lesson={lesson} />;
  }
}

export default function DataFrame({ model, route }: { model: DataFrameModel; route: string }) {
  const [lesson, setLesson] = useState<Lesson>(() =>
    lessons.find(([id]) => id === model.initial)?.[0] ?? 'arithmetic');

  const [studies, setStudies] = useState(Boolean(model.initial));
  function choose(id: Lesson) {
    setStudies(true);
    setLesson(id);
    window.history.replaceState(null, '', route + '?lesson=' + id);
  }

  return <main className="mx-auto w-full min-w-0 max-w-7xl space-y-5 text-slate-900">
    <header className="flex flex-wrap items-baseline justify-between gap-2">
      <H1 className="text-3xl font-semibold md:text-3xl">DataFrame</H1>
      <div className="flex gap-1 rounded-lg bg-slate-100 p-1">
        {['Workspace', 'Studies'].map((title, i) => <button key={title} aria-pressed={studies === Boolean(i)}
          className="rounded-md px-3 py-1.5 text-sm font-medium aria-pressed:bg-white aria-pressed:text-blue-700 aria-pressed:shadow-sm"
          onClick={() => {
            if (i) choose(lesson);
            else { setStudies(false); window.history.replaceState(null, '', route); }
          }}>{title}</button>)}
      </div>
    </header>
    <div hidden={studies}><Workspace model={model} /></div>
    {studies && <>
      <p className="text-sm text-slate-600">Recorded GDS results · {lessons.length} studies</p>
      <div className="space-y-2" role="group" aria-label="DataFrame lessons">
        {Object.entries({ Bakery: bakery, Doctrine: doctrine }).map(([name, group]) =>
          <div key={name} role="group" aria-label={name} className="flex flex-wrap gap-2">
            {group.map(([id, label]) => <button type="button" key={id} onClick={() => choose(id)}
              aria-pressed={lesson === id}
              className="rounded-lg bg-slate-100 px-3 py-2 text-sm font-medium hover:bg-blue-100 aria-pressed:bg-blue-700 aria-pressed:text-white">
              {label}
            </button>)}
          </div>)}
      </div>
      <Experiment lesson={lesson} model={model} />
    </>}
  </main>;
}
