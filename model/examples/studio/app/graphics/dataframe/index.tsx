'use client';

import { useState } from 'react';
import { H1 } from '@/runtime/ui';
import { FrameTools } from '../frame-tools';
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
const tools = {
  workspace: 'Workspace', after: 'Filter after window', before: 'Filter before window', studies: 'Studies',
};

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

  const [mode, show] = useState<keyof typeof tools>(
    model.initial ? 'studies' : model.example === 'basic' ? 'workspace' : model.example);

  function open(next: keyof typeof tools, selected = lesson) {
    show(next);
    setLesson(selected);
    const query = next === 'workspace' ? '' : next === 'studies' ? '?lesson=' + selected : '?example=' + next;
    window.history.replaceState(null, '', route + query);
  }

  return <main className="mx-auto w-full min-w-0 max-w-7xl space-y-5 text-slate-900">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <H1 className="text-3xl font-semibold md:text-3xl">DataFrame</H1>
      <FrameTools tools={tools} mode={mode} open={open} />
    </header>
    <div hidden={mode !== 'workspace'}><Workspace model={model} example="basic" /></div>
    {(mode === 'after' || mode === 'before') && <Workspace key={mode} model={model} example={mode} />}
    {mode === 'studies' && <>
      <p className="text-sm text-slate-600">Recorded GDS results · {lessons.length} studies</p>
      <div className="space-y-2" role="group" aria-label="DataFrame lessons">
        {Object.entries({ Bakery: bakery, Doctrine: doctrine }).map(([name, group]) =>
          <div key={name} role="group" aria-label={name} className="flex flex-wrap gap-2">
            {group.map(([id, label]) => <button type="button" key={id} onClick={() => open('studies', id)}
              aria-pressed={lesson === id}
              className="rounded-lg bg-slate-100 px-3 py-2 text-sm font-medium hover:bg-blue-100 aria-pressed:bg-blue-700 aria-pressed:text-white">
              {label}
            </button>)}
          </div>)}
      </div>
      {lesson === 'windows' && <button className="text-sm font-semibold text-blue-700 hover:underline"
        onClick={() => open('after')}>Try these events in the workspace →</button>}
      <Experiment lesson={lesson} model={model} />
    </>}
  </main>;
}
