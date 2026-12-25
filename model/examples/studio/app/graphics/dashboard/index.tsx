import { studioHref } from '../../data/pinakes/studio-links';
import Link from 'next/link';
import type { application } from '../../components';
import { DisplayListSchema } from '../../runtime/schema';
import { renderList } from '../../runtime/adapters';
import { EmptyDashboard, H1, LinkRenderer, Small } from '../../runtime/ui';

export function Dashboard({ plugins }: { plugins: typeof application.components }) {
  const count: number = plugins.length;
  return <main className="mx-auto flex w-full max-w-6xl grow flex-col gap-8">
    <header className="flex flex-wrap items-baseline justify-between gap-3">
      <H1 className="text-3xl font-semibold md:text-3xl">Dashboard</H1>
      <Link className="text-sm font-semibold text-blue-700 hover:underline" href={studioHref()}>Browse Studio Catalog →</Link>
      <Small className="text-slate-600">{count} {count === 1 ? 'plugin' : 'plugins'} installed</Small>
    </header>
    {count ? renderList(DisplayListSchema.parse({
      label: 'Installed plugins',
      layout: { type: 'linear' },
      items: plugins.map(plugin => ({
        id: plugin.id, content: { name: plugin.name, section: 'section' in plugin ? plugin.section : undefined },
        relations: [{ label: 'Open ' + plugin.name, href: plugin.href, icon: 'arrow', relation: 'action' }],
      })),
    })) : <EmptyDashboard description="Explore the runtime modules included with Studio.">
      <LinkRenderer link={{ href: '/runtime', label: 'View runtime', icon: 'arrow' }} />
    </EmptyDashboard>}
  </main>;
}
