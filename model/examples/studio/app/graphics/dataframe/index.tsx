'use client';

import { useState } from 'react';
import { H1 } from '@/runtime/ui';
import { FrameTools } from '../frame-tools';
import { Workspace } from './workspace';
import type { DataFrameData } from '@/model/dataframe';

export type DataFrameInput = DataFrameData & typeof import('@/(controller)/dataframe/actions');

const tools = {
  workspace: 'Workspace', after: 'Filter after window', before: 'Filter before window',
};

export default function DataFrame({ model, route }: { model: DataFrameInput; route: string }) {
  const [mode, show] = useState<keyof typeof tools>(model.example === 'basic' ? 'workspace' : model.example);

  function open(next: keyof typeof tools) {
    show(next);
    window.history.replaceState(null, '', route + (next === 'workspace' ? '' : '?example=' + next));
  }

  return <main className="mx-auto w-full min-w-0 max-w-7xl space-y-5 text-slate-900">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <H1 className="text-3xl font-semibold md:text-3xl">DataFrame</H1>
      <FrameTools tools={tools} mode={mode} open={open} />
    </header>
    <div hidden={mode !== 'workspace'}><Workspace model={model} example="basic" /></div>
    {(mode === 'after' || mode === 'before') && <Workspace key={mode} model={model} example={mode} />}
  </main>;
}
