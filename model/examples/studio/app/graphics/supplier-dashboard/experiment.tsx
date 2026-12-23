import Link from 'next/link';
import type { Overview } from '@/model/supplier-dashboard';
import { H2 } from '@/runtime/ui';
import { dashboardLink } from './locations';

const percent = new Intl.NumberFormat('en-US', { style: 'percent', maximumFractionDigits: 1 });

export function Experiment({ model, route }: { model: Overview; route: string }) {
  const { comparison, located, by, group } = model;
  const check = comparison?.check;
  const base = dashboardLink(route, by, group ?? undefined);
  const run = base + (base.includes('?') ? '&' : '?') + 'experiment=locations';
  return <section className="space-y-4 rounded-xl border border-slate-200 p-5 shadow-panel">
    <div className="flex flex-wrap items-center justify-between gap-4">
      <div className="space-y-1">
        <H2 className="text-base font-semibold tracking-normal md:text-base">Experimental Design</H2>
        <p className="text-sm text-slate-600">Keep all {located} located suppliers fixed. Change what counts as the same place.</p>
      </div>
      <Link href={comparison ? base : run} scroll={false} prefetch={false}
        className="rounded-lg bg-action px-4 py-2 text-sm font-medium text-white hover:bg-action-hover">
        {comparison ? 'Close comparison' : 'Compare state and city'}
      </Link>
    </div>
    {comparison && <div className="space-y-4" aria-live="polite">
      <p className="text-sm text-slate-600">Studio groups the addresses and calculates both percentages in TypeScript.</p>
      <div className="grid gap-3 @lg:grid-cols-2">
        {(['state', 'city'] as const).map(key => {
          const { total, same, probability } = comparison[key];
          return <div key={key} className="rounded-lg bg-slate-50 p-4">
            <div className="flex flex-wrap items-baseline justify-between gap-2 text-sm">
              <span>Same {key} · {same} of {total} pairs</span>
              <strong className="text-xl tabular-nums">{probability === null ? '—' : percent.format(probability)}</strong>
            </div>
            <div className="mt-2 h-2 rounded-full bg-slate-200">
              <div className="h-full rounded-full bg-action" style={{ width: percent.format(probability ?? 0) }} />
            </div>
          </div>;
        })}
      </div>
      {check?.ok ? <details className="text-sm text-slate-700">
        <summary className="cursor-pointer font-medium text-teal-800">SML Feature · Other suppliers in each group</summary>
        <div className="mt-3 space-y-3">
          <p>The Kernel receives group sizes and computes <code className="font-semibold">partners = n − 1</code>.
            Studio uses those values to check its pair counts. Both checks passed.</p>
          <div className="grid gap-3 @lg:grid-cols-2">
            {(['State', 'City'] as const).map((label, index) => {
              const arm = (values: number[]) => index ? values.slice(check.stateGroups) : values.slice(0, check.stateGroups);
              return <div key={label} className="rounded-lg border border-slate-200 p-3 [overflow-wrap:anywhere]">
                <p className="font-medium">{label} group sizes → partners</p>
                <p className="mt-1 font-mono text-xs">[{arm(check.proposal.values).join(', ')}] → [{arm(check.partners).join(', ')}]</p>
              </div>;
            })}
          </div>
          <details>
            <summary className="cursor-pointer font-medium text-action">View the Model sent to analytics.sml</summary>
            <pre className="mt-2 max-h-72 overflow-auto rounded-lg bg-slate-900 p-3 text-xs text-slate-50">{JSON.stringify(check.proposal, null, 2)}</pre>
          </details>
          <p className="text-xs text-slate-500 [overflow-wrap:anywhere]">Model {check.model} · Feature order {check.order.join(' → ')} · Job {check.jobId}</p>
        </div>
      </details> : <p className="text-sm text-amber-800">{check?.reason}</p>}
    </div>}
  </section>;
}
