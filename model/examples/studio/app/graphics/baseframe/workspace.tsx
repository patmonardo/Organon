'use client';

import { useState } from 'react';
import { Collect, Idea, notation, parseScript, schemaOf, type Program } from '@sdk/sdsl/baseframe';
import { initialScript } from '@sdk/sdsl/baseframe/script';
import type { BaseFrameInput } from './index';
import { FrameWorkspace, preview } from '../dataframe/workspace';
import { FrameInspector } from '../dataframe/frame';
import { BaseFrameComponents, type Draft } from './components';
import { PathTrace, Walk } from './walk';
import { Choices } from './choices';
import { LanguageReference } from './reference';

function compile(script: string) {
  const program = parseScript(script);
  const n = program.path.links.length;
  return { program, schema: schemaOf(program), notation: notation(program),
    summary: n === 0 ? 'Node match' : n === 1 ? '1 hop' : n + ' hops' };
}

function Sources({ program }: { program: Program }) {
  const [source, setSource] = useState<'nodes' | 'links'>('nodes');
  return <div className="space-y-4">
    <Walk program={program} />
    {!!program.links.length && <Choices label="Graph source" value={source} select={setSource}
      options={{ nodes: 'Nodes', links: 'Links' }} />}
    <FrameInspector key={source} frame={preview({ columns: program[source] })}
      title={source === 'nodes' ? 'Source Nodes' : 'Source Links'} />
  </div>;
}

export function Workspace({ model }: { model: BaseFrameInput }) {
  const [draft, change] = useState<Draft>();
  return <FrameWorkspace operation={Collect.call.shape.op.value} name={Idea.name} language="BF" example={initialScript} model={model}
    pending={!!draft} overview={(program, result, editor) =>
      <BaseFrameComponents program={program} result={result} editor={editor} draft={draft} change={change} />}
    compile={compile} table={result => result.table} input={program => <Sources program={program} />}
    trace={(program, result, row) => <PathTrace key={row} program={program} result={result} row={row} />}>
    <LanguageReference />
  </FrameWorkspace>;
}
