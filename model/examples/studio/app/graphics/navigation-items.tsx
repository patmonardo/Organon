import type { application } from '../components';
import type { ComponentType } from 'react';
import {
  BookOpenIcon, ChartBarIcon, CommandLineIcon, CpuChipIcon, CubeTransparentIcon,
  QueueListIcon, RectangleGroupIcon, RectangleStackIcon, ScaleIcon, ShareIcon, SignalIcon, TableCellsIcon,
} from '@heroicons/react/24/outline';

export function RuntimeIcon({ className }: { className?: string }) {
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
  logic: ShareIcon,
  model: RectangleStackIcon,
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

export type Plugin = typeof application.components[number];

// Catalog and the host Runtime page lead the System group in the sidebar.
export function navigationItems(plugins: readonly Plugin[]) {
  const items = plugins.map(plugin => ({
    id: plugin.id, name: plugin.name, href: plugin.href, icon: icons[plugin.id] ?? PluginIcon,
    section: 'section' in plugin ? plugin.section : 'Examples',
  }));
  return [
    ...items.filter(item => item.id === 'catalog'),
    { id: 'runtime', name: 'Runtime', href: '/runtime', icon: RuntimeIcon, section: 'System' },
    ...items.filter(item => item.id !== 'catalog'),
  ];
}

export type NavigationItem = ReturnType<typeof navigationItems>[number];
