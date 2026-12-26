import { headers } from 'next/headers';
import { Modules } from '../../graphics/runtime/modules';
import { runtimeOverview } from '../../server/runtime';

export const metadata = { title: 'Runtime' };

export default async function RuntimePage({ searchParams }: {
  searchParams: Promise<{ method?: string | string[] }>;
}) {
  const { method } = await searchParams;
  return <Modules data={await runtimeOverview(method, (await headers()).get('host'))}/>;
}
