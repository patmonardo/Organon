'use client';

import type { ComponentType } from 'react';
import {
  BookOpenIcon, ChartBarIcon, CommandLineIcon, CpuChipIcon, CubeTransparentIcon,
  QueueListIcon, RectangleGroupIcon, RectangleStackIcon, ScaleIcon, ShareIcon, SignalIcon, TableCellsIcon,
} from '@heroicons/react/24/outline';
import { SideNavRenderer } from '../runtime/ui';
import { application } from '../components';

function DashboardIcon({ className }: { className?: string }) {
  return <svg aria-hidden="true" className={className} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7">
    <rect x="3" y="3" width="7" height="10" rx="1.5" />
    <rect x="14" y="3" width="7" height="6" rx="1.5" />
    <rect x="3" y="17" width="7" height="4" rx="1.5" />
    <rect x="14" y="13" width="7" height="8" rx="1.5" />
  </svg>;
}

function RuntimeIcon({ className }: { className?: string }) {
  return <svg aria-hidden="true" className={className} viewBox="0 0 24 24" fill="none" stroke="currentColor"
    strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round">
    <path d="m2 7 10-5 10 5-10 5zM2 12l10 5 10-5M2 17l10 5 10-5" />
  </svg>;
}

function PluginIcon({ className }: { className?: string }) {
  return <svg aria-hidden="true" className={className} viewBox="0 0 24 24" fill="none" stroke="currentColor"
    strokeWidth="1.7" strokeLinejoin="round">
    <path d="M3 7l9-5 9 5v10l-9 5-9-5zM3 7l9 5 9-5M12 12v10M7.5 4.5l9 5" />
  </svg>;
}

const icons: Record<string, ComponentType<{ className?: string }>> = {
  monitor: SignalIcon,
  agent: BookOpenIcon,
  catalog: RectangleGroupIcon,
  shell: CommandLineIcon,
  dataframe: TableCellsIcon,
  baseframe: CubeTransparentIcon,
  metaframe: RectangleStackIcon,
  logicframe: ScaleIcon,
  graphframe: ShareIcon,
  algorithms: CpuChipIcon,
  analytics: ChartBarIcon,
  automation: QueueListIcon,
};

export function Navigation() {
  const logo = <span className="flex items-center gap-3 text-xl font-semibold tracking-tight">
    <svg aria-hidden="true" viewBox="0 0 32 32" className="size-8">
      <path fill="#1e55c9" d="M1 21 16 13 31 21 16 29Z" />
      <path fill="#729ff8" d="M1 16 16 8 31 16 16 24Z" />
      <path fill="#356ce6" d="M1 11 16 3 31 11 16 19Z" />
    </svg>
    {application.name}
  </span>;

  const plugins = application.components.map(plugin => ({
    id: plugin.id, name: plugin.name, href: plugin.href, icon: icons[plugin.id] ?? PluginIcon,
    section: 'section' in plugin ? plugin.section === 'System' ? undefined : plugin.section : 'Examples',
  }));

  // Next owns the fixed Dev Tools button and expands it to show issues.
  const footer = process.env.NODE_ENV === 'development' && (
    <footer aria-label="Next.js development tools" className="-mx-4 -mb-4 hidden h-20 shrink-0 items-center justify-end border-t border-slate-200 px-5 md:flex">
      <span className="rounded border border-slate-300 px-1.5 py-0.5 font-mono text-xs text-slate-500">DEV</span>
    </footer>
  );

  return <SideNavRenderer responsive logo={logo} footer={footer}
    className="bg-slate-50 [&_nav>a]:text-sm md:[&_nav]:space-y-0.5 md:[&_nav>a]:py-1.5
      max-md:[&_nav>h2]:hidden max-md:[&_nav>a]:px-2 max-sm:[&_nav_svg]:hidden
      max-sm:[&_nav]:grid max-sm:[&_nav]:grid-cols-2 max-sm:[&_nav>a]:justify-center"
    navItems={[
      { name: 'Dashboard', href: '/', icon: DashboardIcon },
      ...plugins.filter(p => p.id === 'catalog'),
      { name: 'Runtime', href: '/runtime', icon: RuntimeIcon },
      ...plugins.filter(p => p.id !== 'catalog'),
    ]} />;
}
