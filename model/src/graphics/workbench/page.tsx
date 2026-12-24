import type { ReactNode } from 'react';
import type { WorkbenchDesign } from '../../schema/workbench';

export function WorkbenchPage({ design, children }: { design: WorkbenchDesign; children: ReactNode }) {
  return <main id={design.id} className="mx-auto max-w-6xl scroll-mt-6 space-y-7 text-slate-900">
    <header>
      <h1 className="text-3xl font-semibold tracking-tight">{design.title}</h1>
      {design.description && <p className="mt-1 text-sm text-slate-600">{design.description}</p>}
    </header>
    {children}
  </main>;
}
