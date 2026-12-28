import { componentLinks } from '@/data/frame-components';
import { monitoredActions } from '@/data/directory/widgets';
import { actionSourceHref, studioHref, studioSection, widgetHref, widgetQuery } from '@/data/directory/studio-links';
import Link from 'next/link';
import { useSearchParams } from 'next/navigation';
import type { StudioCatalogModel } from '@/data/directory/studio-catalog';
import { WidgetCatalog } from './widgets';
import { WidgetSheets } from './widget-sheets';

const catalogs = [
  { key: 'frames', title: 'Frames', label: 'Frames' },
  { key: 'widgets', title: 'Widgets', label: 'Widgets' },
  { key: 'actions', title: 'ServerActions', label: 'Server actions' },
] as const;
const link = 'text-sm font-medium text-blue-700 hover:underline';
const chip = 'rounded-md bg-blue-50 px-2.5 py-1.5 text-sm text-blue-800 hover:bg-blue-100';

export function StudioCatalog({ model }: { model: StudioCatalogModel }) {
  const params = useSearchParams();
  const query = widgetQuery(params);
  if (query.sheets) return <WidgetSheets widgets={model.widgets} back={widgetHref({ ...query, sheets: false })} />;
  const section = studioSection(params.get('view'), params.get('section'));
  const current = catalogs.find(c => c.key === section) ?? catalogs[0];
  const counts = { frames: model.frames.length, widgets: model.widgets.length, actions: model.serverActions.length };
  return <section aria-label="Studio Catalog" className="min-w-0 space-y-4 [overflow-wrap:anywhere]">
    <header className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-200 pb-4">
      <h2 className="text-xl font-semibold tracking-tight"><span className="text-slate-500">Studio.</span>{current.title}</h2>
      <nav aria-label="Studio catalogs" className="flex flex-wrap gap-1">
        {catalogs.map(c => <Link key={c.key} prefetch={false}
          href={studioHref(c.key)}
          aria-current={current === c ? 'page' : undefined}
          className="rounded-lg px-3 py-2 text-sm font-medium text-slate-600 hover:bg-slate-100 aria-[current=page]:bg-slate-900 aria-[current=page]:text-white">
          {c.label} <span className="ml-1 tabular-nums opacity-80">{counts[c.key]}</span>
        </Link>)}
      </nav>
    </header>
    {current.key === 'widgets' ? <WidgetCatalog widgets={model.widgets} query={query} /> :
      current.key === 'actions' ? <ServerActions actions={model.serverActions} /> : <Frames model={model} />}
  </section>;
}

function Frames({ model }: { model: StudioCatalogModel }) {
  return <>
    <p className="text-sm text-slate-600">Open a Design Frame to work in it, or choose a Widget to see its example and design.</p>
    {model.frames.map(frame => {
      const entries = model.widgets.filter(w => w.owner === frame.id);
      const parts = componentLinks(frame.name);
      return <article id={frame.id} key={frame.id} className="scroll-mt-20 grid gap-4 rounded-xl border border-slate-200 bg-white p-5 md:grid-cols-2">
        <div>
          <h3 className="text-lg font-semibold"><Link className="hover:text-blue-700" prefetch={false} href={frame.href}>{frame.name} ↗</Link></h3>
          <p className="mt-1 text-sm leading-6 text-slate-600">{frame.summary}</p>
          {parts.length > 0 && <nav aria-label={frame.name + ' Components'} className="mt-3 flex flex-wrap gap-3 text-sm">
            <span className="text-slate-500">Frame Components</span>
            {parts.map(({ title, href }) => <Link key={href} className={link} prefetch={false} href={href}>{title}</Link>)}
          </nav>}
        </div>
        <div>
          <Link className={link} prefetch={false} href={widgetHref({ frame: frame.id })}>
            {entries.length} {entries.length === 1 ? 'Widget' : 'Widgets'} →
          </Link>
          <div className="mt-2 flex flex-wrap gap-2">
            {entries.map(w => <Link key={w.id} className={chip} prefetch={false}
              href={widgetHref({ widget: w.id })}>{w.name}</Link>)}
          </div>
        </div>
      </article>;
    })}
  </>;
}

function ServerActions({ actions }: { actions: StudioCatalogModel['serverActions'] }) {
  return <>
    <p className="text-sm text-slate-600">These server actions appear in Widget declarations. Open an action’s source or follow an event to the Widget design.</p>
    <dl className="divide-y divide-slate-200 rounded-xl border border-slate-200 bg-white">
      {actions.map(({ target, bindings }) => <div key={target} className="grid items-center gap-3 p-4 md:grid-cols-[1fr_2fr]">
        <dt><Link prefetch={false} className={link + ' font-mono'}
          href={actionSourceHref(target)}>
          {target} ↗</Link></dt>
        <dd className="flex flex-wrap gap-2">
          {monitoredActions.some(id => id === target) &&
            <Link className={chip} prefetch={false} href={'/monitor?view=studio&watch=' + target}>Watch in Monitor →</Link>}
          {bindings.map(b => <Link key={b.id + ':' + b.event} className={chip} prefetch={false}
            href={widgetHref({ widget: b.id, design: true })}>{b.name} · {b.event}</Link>)}
        </dd>
      </div>)}
    </dl>
  </>;
}
