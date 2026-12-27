import Link from 'next/link';
import { ArrowRightIcon, ArrowUpRightIcon, ChevronRightIcon } from '@heroicons/react/24/outline';
import { application } from '../../components';
import { widgets, type WidgetId } from '../../data/pinakes/widgets';
import { EmptyDashboard } from '../../runtime/ui';
import { navigationItems, type NavigationItem, type Plugin } from '../navigation-items';
import { StudioMark } from './artwork';

const featured = [
  {
    id: 'logic', color: 'bg-blue-50 text-blue-700', hover: 'hover:border-blue-300',
    question: 'Why does Hegel move from allness to induction?',
    study: 'Study induction', query: 'study=concept/subject/syllogism/SYLLOGISM-PART-B-WORKBOOK.md',
  },
  {
    id: 'model', color: 'bg-violet-50 text-violet-700', hover: 'hover:border-violet-300',
    question: 'How can a pure category apply to an appearance?',
    study: 'Explore Kant’s schematism', query: 'entry=kant-trans-principles-schema',
  },
  {
    id: 'agent', color: 'bg-teal-50 text-teal-700', hover: 'hover:border-teal-300',
    question: 'Does the Bhāṣya name craving as a condition for formations?',
    study: 'Examine Kośa 3.27', query: 'verse=3.27&study=inquiry',
  },
] as const;

const featuredWidgets: WidgetId[] = ['filter', 'concordance', 'algebra', 'grammar', 'topology'];
const columns = 'grid gap-x-3 @xl/studio:grid-cols-3 @3xl/studio:gap-x-5';

function Welcome() {
  return <header className="relative isolate overflow-hidden rounded-2xl bg-[#0e2247] bg-[radial-gradient(ellipse_55%_125%_at_75%_50%,#204ba5,transparent)] text-white">
    <Link prefetch={false} href="/catalog?view=dataset" aria-label="Inspect the Oculus Dataset" title="Inspect the Oculus Dataset"
      className="absolute top-0 right-0 -z-10 flex h-full w-2/5 items-center justify-center focus-visible:outline-white focus-visible:-outline-offset-4 @3xl/studio:w-1/2">
      <div className="aspect-[28/15] w-[155%] max-w-[270px] shrink-0 transition-[filter] hover:brightness-125 @xl/studio:w-[135%] @xl/studio:max-w-[400px] @3xl/studio:w-[110%]">
        <StudioMark/>
      </div>
    </Link>
    <div className="pointer-events-none relative w-fit px-5 py-8 @xs/studio:px-6 @md/studio:p-10 @3xl/studio:px-11 @3xl/studio:py-12">
      <p className="flex items-center gap-3 text-xs font-semibold tracking-[.23em] text-blue-200">
        <span aria-hidden="true" className="h-px w-7 bg-sky-300"/>ORGANON
      </p>
      <h1 className="mt-2 text-5xl font-semibold tracking-[-.045em] @md/studio:text-6xl @3xl/studio:text-7xl">{application.name}</h1>
    </div>
  </header>;
}

function Directory({ title, items }: { title: string; items: NavigationItem[] }) {
  if (!items.length) return null;
  return <section className="@container">
    <h2 className="mb-2 border-b border-slate-200 pb-3 text-xs font-semibold tracking-[.15em] text-slate-500 uppercase">{title}</h2>
    {items.map(({ id, name, href, icon: Icon }) => {
      const widget = widgets.find(w => w.owner === id && featuredWidgets.includes(w.id));
      const study = widget && <span className="flex items-center gap-1 text-[0.8125rem] text-blue-700 group-hover:underline">
        {widget.name}<ChevronRightIcon className="size-3.5 shrink-0"/>
      </span>;
      return <div key={id} className="flex flex-col @xs:flex-row @xs:items-center @xs:gap-2">
        <Link prefetch={false} href={href}
          className={'group -mx-2 flex grow flex-wrap items-center gap-x-2 rounded-lg px-2 py-2.5 text-sm font-medium text-slate-700 hover:bg-blue-50 hover:text-blue-800' +
            (widget?.query ? ' @max-xs:pb-0.5' : '')}>
          <Icon className="size-5 shrink-0 text-slate-500 group-hover:text-blue-700"/>
          {name}
          {widget && !widget.query && <span className="ml-auto @max-xs:w-full @max-xs:pl-7">{study}</span>}
          {!widget && <ChevronRightIcon className="ml-auto size-4 text-slate-400 group-hover:text-blue-700"/>}
        </Link>
        {widget?.query && <Link prefetch={false} href={href + '?' + widget.query}
          className="group font-medium @max-xs:pb-1 @max-xs:pl-7 @xs:py-2.5">
          {study}
        </Link>}
      </div>;
    })}
  </section>;
}

export function Dashboard({ plugins }: { plugins: readonly Plugin[] }) {
  const items = navigationItems(plugins);
  const frames = items.filter(item => item.section === 'Design');
  const operations = items.filter(item => item.section === 'Operations');
  const examples = items.filter(item => item.section === 'Examples');

  return <main className="mx-auto flex w-full max-w-6xl grow flex-col gap-5 pb-10">
    <Welcome/>
    {plugins.length ? <>
      <nav aria-label="Logic, Model and Agent" className={columns + ' gap-y-3'}>
        {featured.map(({ id, question, study, query, color, hover }) => {
          const plugin = items.find(p => p.id === id);
          if (!plugin) return null;
          const Icon = plugin.icon;
          return <div key={id} className={'flex flex-col rounded-2xl border border-slate-200 bg-white shadow-xs transition hover:shadow-md ' + hover}>
            <Link prefetch={false} href={plugin.href} className="group flex items-center gap-3 rounded-t-2xl px-5 pt-5 @3xl/studio:px-6 @3xl/studio:pt-6">
              <span className={'grid size-10 shrink-0 place-items-center rounded-xl ' + color}><Icon className="size-6"/></span>
              <h2 className="text-xl font-semibold tracking-tight @3xl/studio:text-2xl">{plugin.name}</h2>
              <ArrowUpRightIcon className="ml-auto size-5 text-slate-400 transition group-hover:text-ink motion-safe:group-hover:-translate-y-0.5 motion-safe:group-hover:translate-x-0.5"/>
            </Link>
            <Link prefetch={false} href={plugin.href + '?' + query}
              className="group flex grow flex-col gap-3 rounded-b-2xl p-5 pt-3 @3xl/studio:px-6 @3xl/studio:pb-6">
              <p className="text-sm leading-relaxed text-pretty text-slate-600 @3xl/studio:text-base">{question}</p>
              <span className="mt-auto flex items-center gap-2 text-sm font-semibold text-blue-700 group-hover:underline">
                {study}<ArrowRightIcon className="size-4 transition-transform motion-safe:group-hover:translate-x-1"/>
              </span>
            </Link>
          </div>;
        })}
      </nav>
      <div className={columns + ' mt-4 gap-y-7'}>
        <Directory title="Design Frames" items={frames}/>
        <Directory title="Operations" items={operations}/>
        <Directory title="Examples" items={examples}/>
      </div>
    </> : <EmptyDashboard description="No Studio Plugins are installed."/>}
  </main>;
}
