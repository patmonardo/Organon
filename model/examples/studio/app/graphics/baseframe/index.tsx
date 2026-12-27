'use client';

import { useState } from 'react';
import type { BaseFrameData } from '@/model/baseframe';
import { H1 } from '@/runtime/ui';
import { Workspace } from './workspace';
import { FrameTools } from '../frame-tools';
import { Squares } from './studies';

export type BaseFrameInput = BaseFrameData & typeof import('@/(controller)/baseframe/actions');

const tools = { workspace: 'Workspace', squares: 'Integer squares' };

export default function BaseFrame({ model, route }: { model: BaseFrameInput; route: string }) {
  const [mode, show] = useState<keyof typeof tools>(model.squares ? 'squares' : 'workspace');
  function navigate(next: keyof typeof tools) {
    show(next);
    window.history.replaceState(null, '', route + (next === 'workspace' ? '' : '?study=' + next));
  }
  return <main className="mx-auto w-full min-w-0 max-w-7xl space-y-5 text-slate-900 [overflow-wrap:anywhere]">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <H1 className="text-3xl font-semibold md:text-3xl">BaseFrame</H1>
      <FrameTools tools={tools} mode={mode} open={navigate} />
    </header>
    <div hidden={mode !== 'workspace'}><Workspace model={model} /></div>
    {mode === 'squares' && <Squares hol={model.hol} />}
  </main>;
}
