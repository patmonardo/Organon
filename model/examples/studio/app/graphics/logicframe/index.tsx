'use client';

import { useState } from 'react';
import { MajorMode } from './major-mode';
import { FrameTools } from '../frame-tools';
import { Workspace } from './workspace';
import { SupplierQuestions } from './supplier-questions';
import { TokenInspector } from './token-inspector';
import { LanguageStudies } from './studies';
import type { LogicFrameData } from '@/model/logicframe';
import { H1 } from '@/runtime/ui';

export type LogicFrameInput = LogicFrameData & typeof import('@/(controller)/logicframe/actions');

const tools = {
  workspace: 'Workspace', dhatu: 'Major Mode', studies: 'Language studies', tokens: 'Token inspector', suppliers: 'Supplier questions',
};

export default function LogicFrame({ model, route }: { model: LogicFrameInput; route: string }) {
  const [selection, setSelection] = useState(model.initial);
  const [mode, show] = useState(model.mode);
  const [grammar, setGrammar] = useState(model.grammarOpen);
  function open(next: typeof mode) {
    show(next);
    if (next === 'dhatu') setGrammar(false);
    const query = next === 'workspace' ? '' : next === 'studies'
      ? '?study=' + selection.study + '&row=' + selection.index : '?study=' + next;
    window.history.replaceState(null, '', route + query);
  }
  function toggleGrammar(open: boolean) {
    setGrammar(open);
    window.history.replaceState(null, '', route + '?study=dhatu' + (open ? '&mode=grammar' : ''));
  }
  return <main className="mx-auto w-full min-w-0 max-w-7xl space-y-5 text-slate-900">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <H1 className="text-3xl font-semibold md:text-3xl">LogicFrame</H1>
      <FrameTools tools={tools} mode={mode} open={open} />
    </header>
    <div hidden={mode !== 'dhatu'}>
      {model.dhatu ? <MajorMode source={model.dhatu} check={model.checkDhatu} parse={model.parseDhatu}
        grammarOpen={grammar} toggleGrammar={toggleGrammar} /> :
        <p role="alert">Open local Studio with the Dhātu 1.01 study available.</p>}
    </div>
    {mode === 'tokens' && <TokenInspector tokenize={model.tokenize} />}
    {mode === 'suppliers' && <SupplierQuestions askSupplier={model.askSupplier} />}
    {mode === 'studies' && <LanguageStudies model={model} route={route} selection={selection} setSelection={setSelection} />}
    <div hidden={mode !== 'workspace'}><Workspace model={model} /></div>
  </main>;
}
