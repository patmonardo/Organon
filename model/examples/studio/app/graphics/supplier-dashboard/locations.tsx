import Link from 'next/link';
import type { Overview } from '@/model/supplier-dashboard';
import { H2 } from '@/runtime/ui';

type Props = { model: Overview; route: string };
const heading = 'text-base font-semibold tracking-normal md:text-base';
const percent = new Intl.NumberFormat('en-US', { style: 'percent', maximumFractionDigits: 1 });

export function dashboardLink(route: string, by: Overview['by'], group?: string) {
  const params = new URLSearchParams();
  if (by === 'city') params.set('by', by);
  if (group) params.set('group', group);
  return params.size ? route + '?' + params : route;
}

export function Locations({ model, route }: Props) {
  const { by, chart, located, total, group } = model;
  return <section className="flex min-w-0 flex-col rounded-xl border border-slate-200 p-5 shadow-panel">
    <div className="mb-4 flex flex-wrap items-center justify-between gap-2">
      <H2 className={heading}>Suppliers by {by}</H2>
      <nav aria-label="Group suppliers by" className="flex rounded-lg bg-slate-100 p-1">
        {(['state', 'city'] as const).map(key => (
          <Link key={key} href={dashboardLink(route, key)} scroll={false}
            aria-current={by === key ? 'page' : undefined}
            className="rounded-md px-3 py-1 text-xs font-medium text-slate-600 aria-[current]:bg-white aria-[current]:text-action aria-[current]:shadow-sm">
            {key === 'state' ? 'State' : 'City'}
          </Link>
        ))}
      </nav>
    </div>
    {chart ? <nav aria-label={chart.title} className="mb-4 max-h-60 space-y-1 overflow-y-auto">
      {chart.series.map(({ label, value }) => (
        <Link key={label} href={dashboardLink(route, by, label)} scroll={false} prefetch={false}
          aria-current={group === label ? 'page' : undefined}
          className="grid grid-cols-[minmax(0,1fr)_1.5fr_auto_3.5rem] items-center gap-2 rounded-lg px-2 py-2 text-sm tabular-nums hover:bg-slate-50 aria-[current]:bg-blue-50">
          <span className="font-medium text-action [overflow-wrap:anywhere]">{label}</span>
          <span className="h-3 rounded bg-slate-100">
            <span className="block h-full rounded bg-action" style={{ width: percent.format(value / located) }} />
          </span>
          <span className="font-semibold">{value}</span>
          <span className="text-right text-xs text-slate-600">{percent.format(value / located)}</span>
        </Link>
      ))}
    </nav> : <p className="mb-4 text-sm text-slate-500">No locations to plot yet.</p>}
    <div className="mt-auto flex flex-wrap items-center justify-between gap-2 border-t border-slate-200 pt-4 text-xs text-slate-600">
      <div>
        <p className="font-semibold text-teal-800">Location coverage · {located} of {total}{total > 0 && ' (' + percent.format(located / total) + ')'}</p>
        <p className="mt-1">Addresses ending in City, ST with an optional ZIP code</p>
      </div>
      {total > located && <Link href={dashboardLink(route, by, 'unmatched')} scroll={false}
        className="font-semibold text-action hover:underline">Review unmatched ({total - located})</Link>}
    </div>
  </section>;
}

function PairRate({ pairs: { total, same, probability } }: { pairs: Overview['pairs'] }) {
  if (probability === null) return <p className="text-sm text-slate-600">At least two located suppliers are needed.</p>;
  return <div className="flex flex-wrap items-baseline gap-x-3 gap-y-1 tabular-nums">
    <strong className="text-3xl tracking-tight text-teal-800">{percent.format(probability)}</strong>
    <span className="text-sm text-slate-600">{same} of {total} possible {total === 1 ? 'pair' : 'pairs'}</span>
  </div>;
}

export function Concentration({ model }: { model: Overview }) {
  const { by, pairs, group, withoutGroup } = model;
  return <section className="min-w-0 space-y-4 rounded-xl border border-teal-200 bg-teal-50/40 p-5 shadow-panel">
    <H2 className={heading}>Two suppliers, same {by}?</H2>
    <PairRate pairs={pairs} />
    <p className="text-sm text-slate-600">Pick two different suppliers at random from those with a recognized location.
      Each pair counts once.</p>
    {model.chart && pairs.total > 0 && <details className="text-sm text-slate-700">
      <summary className="cursor-pointer font-medium text-action">How are pairs counted?</summary>
      <p className="my-2">For {model.located} suppliers, {model.located} × {model.located - 1} ÷ 2 gives {pairs.total} distinct pairs.
        Apply the same rule within each {by} and add the counts.</p>
      <ul className="max-h-40 space-y-1 overflow-y-auto">
        {model.chart.series.map(point => (
          <li key={point.label} className="flex justify-between gap-2 tabular-nums">
            <span className="[overflow-wrap:anywhere]">{point.label}</span>
            <span className="shrink-0">{point.value} × {point.value - 1} ÷ 2 = {point.pairs}</span>
          </li>
        ))}
      </ul>
    </details>}
    <div className="space-y-2 border-t border-teal-200 pt-4" aria-live="polite">
      {withoutGroup ? <>
        <h3 className="text-sm font-semibold [overflow-wrap:anywhere]">Without {group} · {model.located - model.matches} remaining</h3>
        <PairRate pairs={withoutGroup} />
      </> : <p className="text-sm font-medium text-teal-800">{model.located
        ? 'Select a bar to see its suppliers and try the calculation without that group.'
        : 'Add a city and state to a supplier to include it here.'}</p>}
    </div>
  </section>;
}
