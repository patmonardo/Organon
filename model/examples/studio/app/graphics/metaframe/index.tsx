'use client';

import { useState } from 'react';
import Link from 'next/link';
import { ArrowLeftIcon } from '@heroicons/react/24/outline';
import type { MetaFrameData } from '@/model/metaframe';
import {
  countWalks, initialWalk, measureWords, initialMeasure, type Estimates, type Walks,
} from '@/data/metaframe/design';
import { H1, Small } from '@/runtime/ui';
import { Choices } from '../baseframe/choices';
import { lessons } from '../logicframe/graph';
import { FrameTools } from '../frame-tools';
import type { Example } from '@/data/metaframe/programs';
import { Workspace } from './workspace';
import { SupplierCoverage } from './supplier-coverage';
import { SmlDesigner } from './sml-designer';
import { RsxDesigner } from './rsx-designer';
import { TypedSets } from './typed-sets';
import { Part, Triad } from './design';
import { Return } from './return';

export type MetaFrameInput = MetaFrameData & typeof import('@/(controller)/metaframe/actions') & {
  collectBase: typeof import('@/(controller)/baseframe/actions').collect;
};

type Selection = { selected: number; select: (index: number) => void };

function WalkStudy({ rows, selected, select }: Selection & { rows: Walks }) {
  const [design, change] = useState(initialWalk);
  const { unit, minimum, plan } = design;
  const token = unit === 'token';
  const { output, refusal } = countWalks(rows, design);
  const focus = output.find(row => row.sources.includes(selected));
  const source = rows[selected];
  const label = token ? 'Token' : 'Walk';
  const key = token ? 'token' : 'token, first, lemma, second';
  return <>
    <Triad reset={() => { change(initialWalk); select(0); }}
      rule={`An observation is ${token ? 'a Token' : 'an ordered walk'}. It is supported if at least ${minimum === 1 ? 'one walk bears' : 'two walks bear'} its key.`}>
      <Part name="Model" prompt="What counts as one observation?" value={unit}
        options={[['token', 'Token'], ['walk', 'Ordered walk']]}
        select={unit => change({ ...design, unit })} />
      <Part name="Feature" prompt="Mark supported if witnessed by…" value={minimum}
        options={[[1, '≥ 1 walk'], [2, '≥ 2 walks']]}
        select={minimum => change({ ...design, minimum })} />
      <Part name="Plan" prompt="How should the rows return?" value={plan}
        options={[['group', 'Group by key'], ['keep', 'Keep walks']]}
        select={plan => change({ ...design, plan })} />
    </Triad>
    <Return selected={selected} select={select} refusal={refusal}
      suggestion="Group by Token" repair={() => change({ ...design, plan: 'group' })}
      input={{
        columns: [['token', 'String'], ['first', 'String'], ['lemma', 'String'], ['second', 'String']],
        rows: rows.map((r, i) => ({ cells: [r.token, r.first, r.lemma, r.second], sources: [i] })),
      }}
      output={{
        columns: [['key', label], ['walks', 'Count'], ['supported', 'Boolean']],
        rows: output.map(r => ({ cells: [r.key, String(r.count), String(r.supported)], sources: r.sources })),
      }}
      sentence={`Walk ${selected + 1} leaves “runs” (${source.token}) via ${source.first} and returns from “${source.lemma}” via ${source.second}.`}
      ground={token
        ? `Both walks name the same Token. Its two witnesses meet the threshold of ${minimum}. ${refusal ? 'Keeping both rows would count that Token twice.' : 'The returned row preserves both walks in its count.'}`
        : `Reversing the Links changes the key. Each ordered walk has one witness, so supported is ${focus?.supported}. A false Feature still gives a valid row.`}
      path={`Node → ${plan === 'group' ? 'group by' : 'window over'} (${key}) → count walks → supported = walks ≥ ${minimum} → ${refusal ? 'duplicate key' : 'one row per ' + label}`} />
  </>;
}

function MeasureStudy({ rows, selected, select }: Selection & { rows: Estimates }) {
  const [design, change] = useState(initialMeasure);
  const { measure, field, plan } = design;
  const { output, refusal } = measureWords(rows, design);
  const source = rows[selected];
  const bits = measure === 'bits';
  const formula = plan === 'read' ? field : `−log₂(${field})`;
  const total = rows.reduce((sum, row) => sum + row.count, 0);
  return <>
    <Triad reset={() => { change(initialMeasure); select(0); }}
      rule={bits ? 'The surprisal of a word is the negative base-two logarithm of its probability, measured in bits.'
        : 'The probability of a word is its share of all Token occurrences.'}>
      <Part name="Model" prompt="What does the value mean?" value={measure}
        options={[['bits', 'Surprisal'], ['p', 'Probability']]}
        select={measure => change({ ...design, measure })} />
      <Part name="Feature" prompt="Which Float64 supplies it?" value={field}
        options={[['p', 'p'], ['bits', 'bits']]}
        select={field => change({ ...design, field })} />
      <Part name="Plan" prompt="How should the value return?" value={plan}
        options={[['read', 'As given'], ['log', '−log₂(x)']]}
        select={plan => change({ ...design, plan })} />
    </Triad>
    <Return selected={selected} select={select} refusal={refusal}
      suggestion={bits ? 'Read bits directly' : 'Read p directly'}
      repair={() => change({ measure, field: measure, plan: 'read' })}
      input={{
        columns: [['word', 'String'], ['n', 'UInt32'], ['p', 'Float64'], ['bits', 'Float64']],
        rows: rows.map((r, i) => ({ cells: [r.word, String(r.count), String(r.probability), String(r.bits)], sources: [i] })),
      }}
      output={{
        columns: [['word', 'Word'], ['value', bits ? 'Bits' : 'Probability']],
        rows: output.map(r => ({ cells: [r.key, String(r.value)], sources: r.sources })),
      }}
      sentence={`“${source.word}” occurs ${source.count} ${source.count === 1 ? 'time' : 'times'} among ${total} Tokens.`}
      ground={`Token evidence · ${source.ids.join(', ')}. The observed probability is ${source.count}/${total} = ${source.probability}. Its surprisal is −log₂(${source.probability}) = ${source.bits} ${source.bits === 1 ? 'bit' : 'bits'}.`}
      path={`Node → read ${field} (Float64) → value = ${formula} → ${refusal ? 'incompatible measure' : bits ? 'Surprisal in bits' : 'Probability'}`} />
  </>;
}

const tools = {
  workspace: 'Workspace', sml: 'SML Designer', rsx: 'RSX Designer',
  sets: 'Typed sets', relations: 'Relations', studies: 'Studies',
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
  const [{ study, index }, setSelection] = useState(model.initial);
  function choose(next: typeof study, row: number) {
    setSelection({ study: next, index: row });
    window.history.replaceState(null, '', route + '?study=' + next + '&row=' + row);
  }
  const select = (row: number) => choose(study, row);

  function open(next: typeof mode) {
    show(next);
    const query = next === 'workspace' ? '' : next === 'studies'
      ? '?study=' + study + '&row=' + index : '?study=' + next;
    window.history.replaceState(null, '', next === 'workspace' ? workspaceUrl(example) : route + query);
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
    {mode === 'relations' && <SupplierCoverage model={model} />}
    {mode === 'studies' && <>
      <header className="flex flex-wrap items-center justify-between gap-3">
        <p className="text-sm leading-6 text-slate-600">What must a Form mean before it can return as a typed set?</p>
        <Link href={'/logicframe?study=' + study + '&row=' + index}
          className="inline-flex items-center gap-1.5 text-sm font-medium text-blue-700 hover:underline">
          <ArrowLeftIcon className="size-4" />LogicFrame
        </Link>
      </header>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <Choices label="Study" options={lessons} value={study} select={s => choose(s, 0)} />
        <Small className="text-slate-600">Doctrine 034 · Recorded input · Browser simulation</Small>
      </div>
      {study === 'walks'
        ? <WalkStudy rows={model.walks} selected={index} select={select} />
        : <MeasureStudy rows={model.estimates} selected={index} select={select} />}
      <details className="rounded-xl border border-slate-200 px-5 py-4 text-sm leading-6 text-slate-600">
        <summary className="cursor-pointer font-medium text-slate-900">Rūpa and Nāma · What has changed?</summary>
        <p className="mt-3">Read the given BaseFrame as Rūpa. In this study the Model gives a vocabulary for naming what appears.
          A Feature says something in that vocabulary. The Plan gives the statement a consequence in the rows that return.</p>
        <p className="mt-2">{study === 'walks'
          ? 'Try keeping both walks under the Token Model. Then change only the Model to Ordered walk. The same rows now satisfy a different demand for identity.'
          : 'Try returning p as given under the Surprisal Model. Both columns are Float64. Only one already expresses the requested meaning.'}</p>
        <p className="mt-2">Only the source rows come from the Kernel recording. The rules here are proposals. A refusal leaves the source intact and withholds the simulated return.</p>
      </details>
    </>}
  </main>;
}
