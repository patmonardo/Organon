'use client';

import { useState } from 'react';
import {
  Bars3Icon, BookOpenIcon, RectangleGroupIcon, CubeTransparentIcon, ChartBarIcon, ChevronDownIcon, CommandLineIcon, DocumentDuplicateIcon,
  HomeIcon, IdentificationIcon, PuzzlePieceIcon, PresentationChartLineIcon, QueueListIcon,
  RectangleStackIcon, ShareIcon, TableCellsIcon, UserGroupIcon, XMarkIcon,
} from '@heroicons/react/24/outline';
import Link from 'next/link';
import { usePathname } from 'next/navigation';
import clsx from 'clsx';
import { application } from '../../components';

const groups = [
  { title: 'Workspace', items: [
    { name: 'Workbench', href: '/workbench', icon: HomeIcon },
    { name: 'Form Catalog', href: '/catalog', icon: RectangleGroupIcon },
    { name: 'Doctrine', href: '/doctrine', icon: BookOpenIcon },
    { name: 'Shell', href: '/doctrine/shell', icon: CommandLineIcon },
  ] },
  { title: 'Design', items: [
    { name: 'DataFrame', href: '/dataframe', icon: TableCellsIcon },
    { name: 'BaseFrame', href: '/baseframe', icon: CubeTransparentIcon },
    { name: 'MetaFrame', href: '/metaframe', icon: RectangleStackIcon },
    ...application.components.map(({ kind, name, href }) => ({
      name, href, icon: kind === 'record' ? RectangleGroupIcon : ShareIcon,
    })),
  ] },
  { title: 'Operations', items: [
    { name: 'Analytics', href: '/analytics', icon: ChartBarIcon },
    { name: 'Algorithms', href: '/algorithms', icon: ShareIcon },
    { name: 'Automation', href: '/automation', icon: PuzzlePieceIcon },
    { name: 'Forms', href: '/forms', icon: RectangleStackIcon },
    { name: 'Jobs', href: '/jobs', icon: QueueListIcon },
  ] },
  { title: 'Business demo', collapsible: true, items: [
    { name: 'Overview', href: '/dashboard', icon: PresentationChartLineIcon },
    { name: 'Contacts', href: '/contacts', icon: IdentificationIcon },
    { name: 'Customers', href: '/customers', icon: UserGroupIcon },
    { name: 'Invoices', href: '/invoices', icon: DocumentDuplicateIcon },
  ] },
];

const routes = groups.flatMap(group => group.items).sort((a, b) => b.href.length - a.href.length);

export default function NavLinks() {
  const pathname = usePathname();
  const [open, setOpen] = useState(false);
  const active = routes.find(route => pathname === route.href || pathname.startsWith(route.href + '/'));
  const [showDemo, setShowDemo] = useState(false);
  const MenuIcon = open ? XMarkIcon : Bars3Icon;
  return <>
    <button type="button" aria-controls="main-navigation" aria-expanded={open} onClick={() => setOpen(!open)}
      className="float-right flex items-center gap-2 rounded-lg border border-slate-200 bg-white px-3 py-2 text-sm font-medium md:hidden">
      <MenuIcon className="size-5" />Menu
    </button>
    <nav id="main-navigation" aria-label="Main" className={clsx('space-y-6 pt-5 md:block md:pt-0', !open && 'hidden')}>
      {groups.map(({ title, items, collapsible }) => {
        const compact = collapsible && !items.some(item => item.href === active?.href);
        return <section key={title} aria-label={title}>
          {compact ? <button type="button" aria-expanded={showDemo} aria-controls="business-links"
            onClick={() => setShowDemo(!showDemo)}
            className="flex w-full items-center justify-between rounded-lg px-3 py-2 text-sm text-slate-600 hover:bg-slate-200">
            {title}<ChevronDownIcon className={clsx('size-4', showDemo && 'rotate-180')} />
          </button> : <p className="mb-1.5 px-3 text-[0.68rem] font-semibold uppercase tracking-[0.14em] text-slate-500">{title}</p>}
          <div id={collapsible ? 'business-links' : undefined} hidden={compact && !showDemo} className="space-y-1">
            {items.map(({ name, icon: Icon, href }) =>
              <Link key={href} href={href} onClick={() => setOpen(false)}
                aria-current={active?.href === href ? 'page' : undefined}
                className={clsx('flex items-center gap-3 rounded-lg px-3 py-2.5 text-sm font-medium',
                  active?.href === href ? 'bg-blue-100/80 text-blue-800' : 'text-slate-600 hover:bg-slate-200/70 hover:text-slate-950')}>
                <Icon className="size-5 shrink-0" />{name}
              </Link>)}
          </div>
        </section>;
      })}
    </nav>
  </>;
}
