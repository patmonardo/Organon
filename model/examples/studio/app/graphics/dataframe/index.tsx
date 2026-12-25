'use client';

import { useState } from 'react';
import { H1 } from '@/runtime/ui';
import { Workspace } from './workspace';
import type { DataFrameData } from '@/model/dataframe';
import { ArithmeticLesson } from './arithmetic';
import { SelectionLesson } from './selection';
import { LabelLesson } from './labels';
import { NestedLesson } from './nested';
import { DoctrineLesson } from './doctrine';

export type DataFrameInput = DataFrameData & typeof import('@/(controller)/dataframe/actions');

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
const examples = [['basic', 'Filter & select'], ['after', 'Filter after window'], ['before', 'Filter before window']] as const;

function Experiment({ lesson, model }: { lesson: Lesson; model: DataFrameInput }) {
  switch (lesson) {
    case 'arithmetic': return <ArithmeticLesson data={model.arithmetic} />;
    case 'selection': return <SelectionLesson data={model.selection} />;
    case 'labels': return <LabelLesson data={model.labels} />;
    case 'nested': return <NestedLesson data={model.nested} />;
    default: return <DoctrineLesson key={lesson} data={model.studies} lesson={lesson} />;
  }
}

export default function DataFrame({ model, route }: { model: DataFrameInput; route: string }) {
  const [lesson, setLesson] = useState<Lesson>(() =>
    lessons.find(([id]) => id === model.initial)?.[0] ?? 'arithmetic');

  const [studies, setStudies] = useState(Boolean(model.initial));
  const [example, setExample] = useState(model.example);
  function openWorkspace(id: DataFrameInput['example']) {
    setExample(id);
    setStudies(false);
    window.history.replaceState(null, '', id === 'basic' ? route : route + '?example=' + id);
  }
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
            else openWorkspace(example);
          }}>{title}</button>)}
      </div>
    </header>
    <div hidden={studies} className="space-y-3">
      <div className="flex flex-wrap items-center gap-2" role="group" aria-label="DataFrame examples">
        {examples.map(([id, title]) => <button key={id} aria-pressed={example === id} onClick={() => openWorkspace(id)}
          className="rounded-lg bg-slate-100 px-3 py-2 text-sm font-medium hover:bg-blue-100 aria-pressed:bg-blue-700 aria-pressed:text-white">
          {title}
        </button>)}
      </div>
      {example !== 'basic' && <p className="text-sm text-slate-700">
        <strong>046 · Windows</strong> — Does event 101 count toward the red mean? Collect both examples and compare the mean and previous event for 102.
      </p>}
      <Workspace key={example} model={model} example={example} />
    </div>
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
      {lesson === 'windows' && <button className="text-sm font-semibold text-blue-700 hover:underline"
        onClick={() => openWorkspace('after')}>Try these events in the workspace →</button>}
      <Experiment lesson={lesson} model={model} />
    </>}
  </main>;
}
