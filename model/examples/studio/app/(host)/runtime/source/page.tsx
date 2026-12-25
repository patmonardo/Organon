import { headers } from 'next/headers';
import { Source } from '@/graphics/runtime/source';
import { sourcePage, type SourceQuery } from '@/server/runtime';

export const metadata = { title: 'Source browser' };

export default async function SourcePage({ searchParams }: {
  searchParams: Promise<SourceQuery>;
}) {
  const host = (await headers()).get('host');
  return <Source {...await sourcePage(await searchParams, host)} />;
}
