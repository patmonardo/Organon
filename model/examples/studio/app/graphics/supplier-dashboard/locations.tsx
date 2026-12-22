import Link from 'next/link';
import { ChartRenderer } from '@sdk/ui/chart/renderer';
import type { Overview } from '@/model/supplier-dashboard';
import { H2 } from '@/runtime/ui';

const panel = 'min-w-0 rounded-xl border border-slate-200 p-5 shadow-panel';
const heading = 'text-base font-semibold tracking-normal md:text-base';

export function Locations({ model, route }: { model: Overview; route: string }) {
  return <section className={panel}>
    <div className="mb-4 flex flex-wrap items-center justify-between gap-2">
      <H2 className={heading}>Suppliers by {model.by}</H2>
      <nav aria-label="Group suppliers by" className="flex rounded-lg bg-slate-100 p-1">
        {(['state', 'city'] as const).map(by => (
          <Link key={by} href={by === 'state' ? route : route + '?by=city'} scroll={false}
            aria-current={model.by === by ? 'page' : undefined}
            className="rounded-md px-3 py-1 text-xs font-medium text-slate-600 aria-[current]:bg-white aria-[current]:text-action aria-[current]:shadow-sm">
            {by === 'state' ? 'State' : 'City'}
          </Link>
        ))}
      </nav>
    </div>
    {model.chart ? <div className="overflow-x-auto">
      <div style={{ minWidth: model.chart.series.length * (model.by === 'city' ? 90 : 56) }}>
        <ChartRenderer shape={model.chart} />
      </div>
    </div> : <p className="py-16 text-center text-sm text-slate-500">No locations to plot yet.</p>}
  </section>;
}

export function Coverage({ model: { total, located } }: { model: Overview }) {
  const percent = total ? Math.round(100 * located / total) : 0;
  return <section className={panel}>
    <H2 className={heading}>Location coverage</H2>
    <div className="relative mx-auto my-5 grid size-36 place-items-center">
      <svg aria-hidden="true" viewBox="0 0 100 100" className="absolute size-full -rotate-90 fill-none" strokeWidth="10">
        <circle cx="50" cy="50" r="43" stroke="#e2e8f0" />
        <circle cx="50" cy="50" r="43" pathLength="100" stroke="#0d9488" strokeDasharray={percent + ' 100'} />
      </svg>
      <span className="text-3xl font-semibold tracking-tight">{total ? percent + '%' : '—'}</span>
    </div>
    <p className="text-center text-sm font-medium">{located} of {total} suppliers</p>
    <p className="mt-1 text-center text-xs text-slate-500">Addresses ending in City, ST</p>
  </section>;
}
