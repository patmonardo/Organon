'use client';

import { useState } from 'react';
import Link from 'next/link';
import { ArrowUpIcon, ArrowDownIcon, PlusIcon, XMarkIcon } from '@heroicons/react/24/outline';
import { formOperator } from '@organon/model/sdsl/shell-component';
import { maxSteps, type Step } from '@data/schema/algorithms';
import { AlgorithmFields, makeStep } from './algorithm-fields';
import { AlgorithmRun, exampleAlgorithms, type CatalogProps, type EditorProps } from './algorithm-run';

function ProgramEditor({ steps, options, purposes, change, disabled }: EditorProps) {
  const [index, select] = useState(0);
  const current = steps[index];
  const number = index + 1;
  const remaining = options.filter(a => !steps.some(s => s.name === a.name));
  const spare = remaining.find(a => a.name === 'degree_centrality') ?? remaining[0];

  function move(delta: number) {
    const next = [...steps];
    [next[index], next[index + delta]] = [next[index + delta], next[index]];
    change(next);
    select(index + delta);
  }

  return <>
    <div className="space-y-2">
      <div className="flex items-center justify-between text-sm font-medium">
        <span>Shell calls</span>
        {spare && steps.length < maxSteps && !disabled && <button type="button"
          onClick={() => { change([...steps, makeStep(spare)]); select(steps.length); }}
          className="flex items-center gap-1 text-blue-700 hover:underline"><PlusIcon className="size-4" />Add step</button>}
      </div>
      <ol aria-label="Program order" className="space-y-1">
        {steps.map((step, i) => <li key={step.name}>
          <button type="button" aria-pressed={index === i} onClick={() => select(i)}
            className="flex w-full items-center gap-2 rounded-lg border border-transparent bg-slate-50 px-3 py-2 text-left text-sm text-slate-700 hover:bg-blue-50 aria-pressed:border-blue-300 aria-pressed:bg-blue-50 aria-pressed:text-blue-900">
            <span className="text-xs tabular-nums">{i + 1}</span>
            <code className="min-w-0 flex-1 text-xs font-semibold">{formOperator('algorithm', step.name)}</code>
            <span className="text-xs">{step.mode}</span>
          </button>
        </li>)}
      </ol>
    </div>
    <fieldset disabled={disabled} className="min-w-0 border-t pt-3">
      <div className="mb-2 flex items-center gap-2 text-slate-600">
        <span className="mr-auto text-xs font-semibold uppercase tracking-wider">Step {number}</span>
        {([-1, 1] as const).map(delta => {
          const Icon = delta < 0 ? ArrowUpIcon : ArrowDownIcon;
          return <button type="button" key={delta} aria-label={`Move step ${number} ${delta < 0 ? 'up' : 'down'}`}
            className="rounded p-1 hover:bg-blue-50 disabled:opacity-30" disabled={!steps[index + delta]}
            onClick={() => move(delta)}><Icon className="size-4" /></button>;
        })}
        <button type="button" aria-label={'Remove step ' + number} disabled={steps.length === 1}
          className="rounded p-1 hover:bg-red-50 disabled:opacity-30"
          onClick={() => { change(steps.filter(s => s !== current)); select(Math.min(index, steps.length - 2)); }}>
          <XMarkIcon className="size-4" />
        </button>
      </div>
      <AlgorithmFields step={current} options={options} used={steps} number={number} purpose={purposes?.[current.name]}
        update={next => change(steps.map((step, i) => i === index ? next : step))} />
    </fieldset>
  </>;
}

export function AutomationView({ initialPipeline, initialAlgorithm, ...props }: CatalogProps & {
  initialPipeline: Step[]; initialAlgorithm?: string;
}) {
  const options = props.catalog?.algorithms ?? exampleAlgorithms;
  if (initialAlgorithm) {
    const operation = props.catalog?.algorithms.find(entry => entry.name === initialAlgorithm);
    if (!operation) return <main className="space-y-4">
      <h1 className="text-3xl font-semibold">Automation</h1>
      <p role="alert">The selected algorithm is unavailable in the live Kernel.</p>
      <Link href="/catalog" className="block text-blue-700 hover:underline">Return to Form Catalog</Link>
    </main>;
    // Keep sample inputs for traversals but let the Kernel default PageRank iterations.
    const step = makeStep(operation);
    if (step.name === 'pagerank' && step.mode !== 'mutate') step.settings = '{}';
    return <AlgorithmRun key={operation.name} {...props} application="form_eval" options={options} editor={ProgramEditor}
      initialSteps={[step]} />;
  }
  const supported = initialPipeline.every(step => options.some(a => a.name === step.name && a.modes.includes(step.mode)));
  return <AlgorithmRun {...props} application="form_eval" options={options} editor={ProgramEditor}
    initialSteps={supported ? initialPipeline : [makeStep(options[0])]}
    warning={supported ? undefined : 'The current catalog cannot run the referral pipeline. Start a new program below.'} />;
}
