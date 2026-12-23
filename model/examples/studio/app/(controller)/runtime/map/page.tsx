import { RuntimeController } from '@/controller/runtime';

export const metadata = { title: 'Code map' };

export default async function CodeMap({ searchParams }: {
  searchParams: Promise<{ topic?: string; scope?: string; model?: string }>;
}) {
  return RuntimeController.codeMap(await searchParams);
}
