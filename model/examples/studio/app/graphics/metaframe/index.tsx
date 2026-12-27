'use client';

import { useState } from 'react';
import type { MetaFrameData } from '@/model/metaframe';
import { H1 } from '@/runtime/ui';
import { FrameTools } from '../frame-tools';
import type { Example } from '@/data/metaframe/programs';
import { Workspace } from './workspace';
import { SmlDesigner } from './sml-designer';
import { RsxDesigner } from './rsx-designer';
import { TypedSets } from './typed-sets';

export type MetaFrameInput = MetaFrameData & typeof import('@/(controller)/metaframe/actions') & {
  collectBase: typeof import('@/(controller)/baseframe/actions').collect;
};

const tools = {
  workspace: 'Workspace', sml: 'SML Designer', rsx: 'RSX Designer',
  sets: 'Typed sets',
};

export default function MetaFrame({ model, route }: { model: MetaFrameInput; route: string }) {
  const [mode, show] = useState(model.mode);
  const [example, selectExample] = useState<Example>(model.workspaceExample);
  function workspaceUrl(key: Example) {
    return route + (key === 'terms' ? '' : '?example=' + key);
  }
  function chooseExample(key: Example) {
    selectExample(key);
    window.history.replaceState(null, '', workspaceUrl(key));
  }
  function open(next: typeof mode) {
    show(next);
    window.history.replaceState(null, '', next === 'workspace' ? workspaceUrl(example) : route + '?study=' + next);
  }

  return <main className="mx-auto w-full min-w-0 max-w-7xl space-y-4 text-slate-900 [overflow-wrap:anywhere]">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <H1 className="text-3xl font-semibold md:text-3xl">MetaFrame</H1>
      <FrameTools tools={tools} mode={mode} open={open} />
    </header>
    <div hidden={mode !== 'workspace'}><Workspace key={example} model={model} example={example} choose={chooseExample} /></div>
    <div hidden={mode !== 'sml'}><SmlDesigner maxima={model.maxima} perspective={model.perspective} /></div>
    <div hidden={mode !== 'rsx'}><RsxDesigner exampleSource={model.exampleSource} /></div>
    <div hidden={mode !== 'sets'}><TypedSets model={model} /></div>
  </main>;
}
