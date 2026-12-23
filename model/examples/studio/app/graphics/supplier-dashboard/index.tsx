import Link from 'next/link';
import Image from 'next/image';
import type { Overview } from '@/model/supplier-dashboard';
import { H1, LinkRenderer, StatCardRenderer, TableRenderer } from '@/runtime/ui';
import { StatCardSchema, TableShapeSchema } from '@/runtime/schema';
import { Locations, Concentration, dashboardLink } from './locations';
import { Experiment } from './experiment';

function Metric({ name, title, value }: { name: string; title: string; value: number }) {
  const shape = StatCardSchema.parse({
    id: name, name, fields: [],
    layout: { title, className: 'supplier-metric border border-slate-200' },
    stats: { value: value.toLocaleString('en-US') },
  });
  return <div className="relative">
    <StatCardRenderer shape={shape} />
    <Image alt="" src={'/supplier-dashboard/' + name + '.svg'} width={100} height={100}
      className="absolute inset-y-0 right-3 my-auto w-[40%] max-w-24 @max-2xl:inset-x-0 @max-2xl:top-1 @max-2xl:mx-auto @max-2xl:my-0 @max-2xl:w-14" />
  </div>;
}

function Directory({ model, route }: { model: Overview; route: string }) {
  const { group, matches, totalPages } = model;
  const shape = TableShapeSchema.parse({
    layout: { title: 'Supplier directory', searchable: false, paginated: true, hoverable: true },
    columns: [
      { key: 'name', label: 'Supplier' }, { key: 'email', label: 'Order email' }, { key: 'address', label: 'Address' },
    ],
    state: { status: 'success', totalPages },
  });
  return <section className="space-y-4">
    {group && <div className="flex flex-wrap items-center gap-3 text-sm" role="status">
      <strong className="rounded-lg bg-blue-50 px-3 py-2 text-action [overflow-wrap:anywhere]">
        {group === 'unmatched' ? 'Unmatched addresses' : group} · {matches} {matches === 1 ? 'supplier' : 'suppliers'}
      </strong>
      <Link className="font-medium text-action hover:underline" href={dashboardLink(route, model.by)} scroll={false}>Show all suppliers</Link>
    </div>}
    {model.total === 0 ? (
      <p className="rounded-xl border border-dashed border-slate-300 p-8 text-center text-sm text-slate-600">
        Add your first supplier to start the directory.
      </p>
    ) : <TableRenderer shape={shape} data={model.rows}
      renderCell={({ key }, row) => key === 'name'
        ? <LinkRenderer link={{ href: model.directory + '/' + row.id, label: String(row.name) }} />
        : <span className="block max-w-xs whitespace-pre-line [overflow-wrap:anywhere]">{String(row[key] || '—')}</span>} />}
    <div className="flex flex-wrap items-center justify-between gap-2 text-sm text-slate-500">
      <span>Showing {model.rows.length} of {matches}</span>
      <LinkRenderer link={{ href: model.directory, label: 'Manage suppliers', icon: 'arrow' }} />
    </div>
  </section>;
}

export default function SupplierDashboard({ model, route }: { model: Overview; route: string }) {
  return <main className="mx-auto w-full max-w-6xl space-y-7">
    <header className="flex flex-wrap items-center justify-between gap-3">
      <H1 className="text-3xl font-semibold md:text-3xl">Supplier dashboard</H1>
      <LinkRenderer link={{ label: 'New supplier', href: model.directory + '/create', relation: 'action', icon: 'plus' }} />
    </header>
    <div className="grid grid-cols-3 gap-2 @2xl:gap-4">
      <Metric name="suppliers" title="Suppliers" value={model.total} />
      <Metric name="states" title="States" value={model.states} />
      <Metric name="cities" title="Cities" value={model.cities} />
    </div>
    <div className="grid gap-4 @3xl:grid-cols-[minmax(0,1.5fr)_minmax(19rem,1fr)]">
      <Locations model={model} route={route} />
      <Concentration model={model} />
    </div>
    <Experiment model={model} route={route} />
    <Directory model={model} route={route} />
  </main>;
}
