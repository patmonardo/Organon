import type { ReactNode } from 'react';
import Link from 'next/link';
import type { RelationStudy } from '../../generator/component/relation';
import type { RelationComponent } from '../../sdsl/idea';

type Graphics = RelationStudy['graphics'];

export function Experiment({ model, design }: { model: RelationStudy; design: RelationComponent }) {
  const { selected, candidate, vertices, relation, paths, failures } = model;
  const missing = [...new Set(failures.map(({ x, z }) => x + ' → ' + z))];
  return <section className="rounded-xl bg-slate-50 p-5">
    <div className="flex flex-wrap items-center justify-between gap-4">
      <div role="status">
        <h2 className={missing.length ? 'font-semibold text-amber-900' : 'font-semibold text-emerald-800'}>
          {missing.length ? 'Missing ' + missing.join(', ') : 'Transitive on all ' + vertices.length + ' nodes'}
        </h2>
        <p className="mt-1 text-sm text-slate-600">{paths.length - failures.length} of {paths.length} two-step paths have a direct edge.</p>
      </div>
      <Link scroll={false} href={selected ? design.route : { pathname: design.route, query: { edge: candidate.join('') } }}
        className="rounded-lg bg-action px-4 py-2 text-sm font-semibold text-white hover:bg-action-hover">
        {selected ? 'Remove' : 'Add'} {candidate.join(' → ')}
      </Link>
    </div>
    <details className="mt-4 border-t border-slate-200 pt-3 text-sm">
      <summary className="cursor-pointer font-medium text-action">Inspect the design and input</summary>
      <p className="mt-3">The TypeScript Model checks these edges locally. The Generator displays the selected components in order.</p>
      <pre className="mt-3 overflow-auto text-xs">{JSON.stringify({ design, vertices, relation }, null, 2)}</pre>
    </details>
  </section>;
}

export function Figures({ diagram, counts, render }: Pick<Graphics, 'diagram' | 'counts'> & {
  render: (shape: Graphics['diagram'] | Graphics['counts']) => ReactNode;
}) {
  return <div className="grid gap-5 lg:grid-cols-2">
    {[diagram, counts].map(shape => <section key={shape.type} className="min-w-0 rounded-xl border border-slate-200 p-5">
      <header className="mb-3 flex items-baseline justify-between gap-2">
        <h2 className="font-semibold">{shape.title}</h2>
        <span className="text-xs text-slate-500">{shape.type === 'chart' ? 'Recharts' : 'Mermaid'}</span>
      </header>
      {render(shape)}
      <details className="mt-3 border-t border-slate-100 pt-3 text-sm">
        <summary className="cursor-pointer font-medium text-action">Inspect {shape.type === 'chart' ? 'data' : 'graph source'}</summary>
        <pre className="mt-3 overflow-auto text-xs">{shape.type === 'chart' ? JSON.stringify(shape.series, null, 2) : shape.source}</pre>
      </details>
    </section>)}
  </div>;
}

export function Rule({ formula, children }: { formula: Graphics['rule']; children: ReactNode }) {
  return <section className="rounded-xl border border-slate-200 p-5">
    <header className="flex items-baseline justify-between gap-2">
      <h2 className="font-semibold">{formula.title}</h2>
      <span className="text-xs text-slate-500">MathJax</span>
    </header>
    {children}
    <div className="mt-2 flex flex-wrap items-center gap-3 rounded-lg bg-slate-50 p-3 text-sm">
      <span className="font-semibold text-slate-600">HOL Light</span>
      <code className="break-all">{formula.hol}</code>
    </div>
  </section>;
}

export function Witnesses({ model: { paths } }: { model: RelationStudy }) {
  return <section className="rounded-xl border border-slate-200 p-5">
    <h2 className="font-semibold">Two-step paths</h2>
    <p className="mt-2 text-sm text-slate-600">This checks the finite relation. No theorem prover runs here.</p>
    <ul className="mt-3 divide-y divide-slate-100 text-sm">
      {paths.map(({ x, y, z, satisfied }) => <li key={x+y+z} className="flex flex-wrap justify-between gap-2 py-2">
        <span className="font-mono">{x} → {y} → {z}</span>
        <span className={satisfied ? 'text-emerald-800' : 'text-amber-900'}>{x} → {z} {satisfied ? 'present' : 'absent'}</span>
      </li>)}
    </ul>
  </section>;
}
