import type { ReactNode } from 'react';
import Link from 'next/link';
import type { relationStudy } from '@model/relation-study';

type Study = ReturnType<typeof relationStudy>;

export function RelationDisplay({ study, graphics }: { study: Study; graphics: ReactNode[] }) {
  const { closed, paths, failures } = study;
  const valid = failures.length === 0;
  const formula = study.graphics[2];
  return <main className="mx-auto max-w-5xl space-y-6 text-ink">
    <header>
      <p className="text-xs font-semibold uppercase tracking-widest text-action">Design · Graphics</p>
      <h1 className="mt-2 text-3xl font-semibold tracking-tight">Is this relation transitive?</h1>
      <p className="mt-2 max-w-2xl text-sm leading-6 text-slate-600">
        Every two-step path must have a direct edge between its endpoints. Change the relation and check the paths below.
      </p>
    </header>
    <section className="flex flex-wrap items-center justify-between gap-4 rounded-xl bg-slate-50 p-5">
      <div role="status">
        <h2 className={valid ? 'font-semibold text-emerald-800' : 'font-semibold text-amber-900'}>
          {valid ? 'Transitive on these four nodes' : 'Missing edge A → C'}
        </h2>
        <p className="mt-1 text-sm text-slate-600">{paths.length - failures.length} of {paths.length} two-step paths have a direct edge.</p>
      </div>
      <Link scroll={false} href={closed ? '/samples/graphics' : '/samples/graphics?edge=AC'}
        className="rounded-lg bg-action px-4 py-2 text-sm font-semibold text-white hover:bg-action-hover">
        {closed ? 'Remove A → C' : 'Add A → C'}
      </Link>
    </section>
    <div className="grid gap-5 lg:grid-cols-2">
      {[study.graphics[0], study.graphics[1]].map((shape, i) => <section key={shape.type} className="min-w-0 rounded-xl border border-slate-200 p-5">
        <header className="mb-3 flex items-baseline justify-between gap-2">
          <h2 className="font-semibold">{shape.title}</h2>
          <span className="text-xs text-slate-500">{shape.type === 'chart' ? 'Recharts' : 'Mermaid'}</span>
        </header>
        {graphics[i]}
        <details className="mt-3 border-t border-slate-100 pt-3 text-sm">
          <summary className="cursor-pointer font-medium text-action">Inspect {shape.type === 'chart' ? 'data' : 'graph source'}</summary>
          <pre className="mt-3 overflow-auto text-xs">{shape.type === 'chart' ? JSON.stringify(shape.series, null, 2) : shape.source}</pre>
        </details>
      </section>)}
    </div>
    <section className="rounded-xl border border-slate-200 p-5">
      <header className="flex items-baseline justify-between gap-2">
        <h2 className="font-semibold">{formula.title}</h2>
        <span className="text-xs text-slate-500">MathJax</span>
      </header>
      {graphics[2]}
      <div className="mt-2 flex flex-wrap items-center gap-3 rounded-lg bg-slate-50 p-3 text-sm">
        <span className="font-semibold text-slate-600">HOL Light</span>
        <code className="break-all">{formula.hol}</code>
      </div>
      <p className="mt-4 text-sm text-slate-600">The example checks the finite relation. No theorem prover runs here.</p>
      <ul className="mt-3 divide-y divide-slate-100 text-sm">
        {paths.map(({ x, y, z, satisfied }) => <li key={x+y+z} className="flex flex-wrap justify-between gap-2 py-2">
          <span className="font-mono">{x} → {y} → {z}</span>
          <span className={satisfied ? 'text-emerald-800' : 'text-amber-900'}>{x} → {z} {satisfied ? 'present' : 'absent'}</span>
        </li>)}
      </ul>
    </section>
  </main>;
}
