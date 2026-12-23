import { RuntimeController } from '@/controller/runtime';

export const metadata = { title: 'Source browser' };

export default async function SourcePage({ searchParams }: {
  searchParams: Promise<{ file?: string; bookmarks?: string }>;
}) {
  return RuntimeController.source(await searchParams);
}
