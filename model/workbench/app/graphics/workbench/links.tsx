import Link from 'next/link';
import {
  ArrowRightIcon, ArrowUpRightIcon, BookOpenIcon, CommandLineIcon, PresentationChartLineIcon,
  PuzzlePieceIcon, RectangleStackIcon,
} from '@heroicons/react/24/outline';
import clsx from 'clsx';
import type { Workbench } from '@model/workbench';

const label = 'text-[0.68rem] font-semibold uppercase tracking-[0.14em]';

export function Explore({ catalog }: Pick<Workbench, 'catalog'>) {
  const { examples, lessons, components, guides } = catalog;
  const paths = [
    { name: 'Doctrine', icon: BookOpenIcon, tone: 'bg-blue-50 text-blue-700', href: '/doctrine',
      title: 'Build a Model or browse recordings', detail: `${examples} BaseFrame examples · ${lessons} lessons` },
    { name: 'Shell', icon: CommandLineIcon, tone: 'bg-teal-50 text-teal-800', href: '/doctrine/shell',
      title: 'Explore components and their inputs', detail: `${components} components · ${guides} pipelines` },
    { name: 'Automation', icon: PuzzlePieceIcon, tone: 'bg-violet-50 text-violet-700', href: '/automation',
      title: 'Build a Form program', detail: 'Compose Shell calls and preview a job' },
    { name: 'Forms', icon: RectangleStackIcon, tone: 'bg-indigo-50 text-indigo-700', href: '/forms',
      title: 'Follow a Form through the Kernel', detail: 'Program, plan and execution receipts' },
  ];
  return <section aria-label="Explore" className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
    {paths.map(({ name, icon: Icon, tone, href, title, detail }) => <Link key={href} href={href}
      className="group rounded-xl border border-slate-200 p-5 hover:border-blue-400">
      <div className="flex items-center gap-3">
        <span className={clsx('rounded-lg p-2', tone)}><Icon className="size-5" /></span>
        <span className={label}>{name}</span>
        <ArrowUpRightIcon className="ml-auto size-4 text-slate-400 group-hover:text-blue-700" />
      </div>
      <h2 className="mt-4 font-semibold">{title}</h2>
      <p className="mt-1 text-sm text-slate-600">{detail}</p>
    </Link>)}
  </section>;
}

export function BusinessDemo() {
  return <footer className="flex flex-wrap items-center justify-between gap-3 border-t border-slate-200 pt-5 text-sm text-slate-600">
    <a href="#workbench" className="text-blue-700 hover:underline">Back to Workbench</a>
    <Link href="/dashboard" className="flex items-center gap-2 font-medium text-blue-700 hover:underline">
      <PresentationChartLineIcon className="size-5" />Open business demo <ArrowRightIcon className="size-4" />
    </Link>
  </footer>;
}
