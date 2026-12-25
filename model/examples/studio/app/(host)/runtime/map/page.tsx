import { headers } from 'next/headers';
import { CodeMap } from '@/graphics/runtime/map';
import { codeMap, type MapQuery } from '@/server/runtime';

export const metadata = { title: 'Code map' };

export default async function CodeMapPage({ searchParams }: {
  searchParams: Promise<MapQuery>;
}) {
  const host = (await headers()).get('host');
  return <CodeMap data={await codeMap(await searchParams, host)} />;
}
