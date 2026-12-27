'use client';

import { useState } from 'react';
import type { BaseFrameData } from '@/model/baseframe';
import { H1 } from '@/runtime/ui';
import { Workspace } from './workspace';
import { FormDBStudy } from './formdb';
import { Bibframe } from './bibframe';
import { FrameTools } from '../frame-tools';
import { Studies } from './studies';

export type BaseFrameInput = BaseFrameData & Pick<typeof import('@/(controller)/baseframe/actions'), 'collect'>;

const tools = { workspace: 'Workspace', bibframe: 'BIBFRAME', formdb: 'FormDB', studies: 'Studies' };

export default function BaseFrame({ model, route }: { model: BaseFrameInput; route: string }) {
  const [mode, show] = useState<keyof typeof tools>(
    model.formdb ? 'formdb' : model.bibframe ? 'bibframe' : model.showStudies ? 'studies' : 'workspace');
  const [topic, choose] = useState(model.topic);
  function navigate(next: keyof typeof tools, study = topic) {
    show(next);
    choose(study);
    const query = next === 'workspace' ? '' : '?study=' + next + (next === 'studies' ? '&topic=' + study : '');
    window.history.replaceState(null, '', route + query);
  }
  return <main className="mx-auto w-full min-w-0 max-w-7xl space-y-5 text-slate-900 [overflow-wrap:anywhere]">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <H1 className="text-3xl font-semibold md:text-3xl">BaseFrame</H1>
      <FrameTools tools={tools} mode={mode} open={navigate} />
    </header>
    <div hidden={mode !== 'workspace'}><Workspace model={model} /></div>
    {mode === 'formdb' && <FormDBStudy model={model} />}
    {mode === 'bibframe' && <Bibframe corpusWord={model.corpusWord} />}
    {mode === 'studies' && <Studies model={model} topic={topic} choose={next => navigate('studies', next)} />}
  </main>;
}
