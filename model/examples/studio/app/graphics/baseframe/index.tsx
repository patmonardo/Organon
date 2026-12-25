'use client';

import { useState } from 'react';
import type { BaseFrameData } from '@/model/baseframe';
import { H1 } from '@/runtime/ui';
import { Workspace } from './workspace';
import { Directory } from './directory';
import { Bibframe } from './bibframe';
import { Choices } from './choices';
import { Studies } from './studies';

export type BaseFrameInput = BaseFrameData & Pick<typeof import('@/(controller)/baseframe/actions'), 'collect'>;

const modes = { workspace: 'Workspace', directory: 'Directory', bibframe: 'BIBFRAME', studies: 'Studies' };

export default function BaseFrame({ model, route }: { model: BaseFrameInput; route: string }) {
  const [mode, show] = useState<keyof typeof modes>(
    model.bibframe ? 'bibframe' : model.directory.active ? 'directory' : model.showStudies ? 'studies' : 'workspace');
  const [topic, choose] = useState(model.topic);
  function navigate(next: keyof typeof modes, study = topic) {
    show(next);
    choose(study);
    const query = next === 'workspace' ? '' : '?study=' + next + (next === 'studies' ? '&topic=' + study : '');
    window.history.replaceState(null, '', route + query);
  }
  return <main className="mx-auto w-full min-w-0 max-w-7xl space-y-5 text-slate-900 [overflow-wrap:anywhere]">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <H1 className="text-3xl font-semibold md:text-3xl">BaseFrame</H1>
      <Choices label="BaseFrame mode" options={modes} value={mode} select={next => navigate(next)} />
    </header>
    <div hidden={mode !== 'workspace'}><Workspace model={model} /></div>
    {mode === 'directory' && <Directory model={model} />}
    {mode === 'bibframe' && <Bibframe corpusWord={model.corpusWord} />}
    {mode === 'studies' && <Studies model={model} topic={topic} choose={next => navigate('studies', next)} />}
  </main>;
}
