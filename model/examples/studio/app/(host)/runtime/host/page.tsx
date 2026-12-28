import { headers } from 'next/headers';
import { notFound } from 'next/navigation';
import { localHost } from '@/server/monitor';
import { applications } from '@/server/applications';
import { methods } from '@/data/directory/methods';
import { HostInspector } from '@/graphics/runtime/host';

export const metadata = { title: 'Application Host' };

export default async function HostPage({ searchParams }: {
  searchParams: Promise<{ method?: string | string[] }>;
}) {
  if (!localHost((await headers()).get('host'))) notFound();
  const { method } = await searchParams;
  if (method !== undefined && (typeof method !== 'string' || !methods.some(m => m.id === method))) notFound();
  return <HostInspector key={method} method={method} initial={applications.directory.status()} />;
}
