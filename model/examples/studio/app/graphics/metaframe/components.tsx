'use client';

import { FrameComponents as ComponentBar, useFrameComponent } from '../frame-components';
import type { Component, Program, Result } from '@sdk/sdsl/metaframe';
import { components, objects, componentSummary } from '@/data/metaframe/components';

export function FrameComponents({ program, result, load }: {
  program?: Program; result?: Result; load: () => Promise<Component[]>;
}) {
  const active = useFrameComponent(components);
  const summary = program && componentSummary(program, result);
  return <ComponentBar frame="MetaFrame" components={components} active={active}
    storage={{ load, description: name => objects[name].saved }}
    title={name => objects[name].title} summary={name => summary?.[name] ?? 'Inspect schema'}>
    {active && <div className="min-w-0 space-y-2 leading-6 text-slate-600">
      <h2 className="font-semibold text-slate-950">MetaFrame.{objects[active].title}</h2>
      <p>{objects[active].inline}</p>
      {program ? <pre aria-label="Current declaration" className="max-h-44 overflow-auto rounded-lg bg-slate-50 p-3 text-xs leading-5 text-slate-800">
        {JSON.stringify(program[active === 'feature' ? 'features' : active], null, 2)}
      </pre> : <p>Fix the script to see the current declaration.</p>}
    </div>}
  </ComponentBar>;
}
