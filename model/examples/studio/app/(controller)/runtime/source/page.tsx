import { headers } from 'next/headers';
import { localHost } from '@/model/monitor';
import { workspace } from '@/model/source';
import { SourceBrowser } from '@/graphics/source-browser';
import { RuntimeNav } from '@/graphics/runtime-nav';
import { H1 } from '@/runtime/ui';

export const metadata = { title: 'Source browser' };

export default async function SourcePage({ searchParams }: { searchParams: Promise<{ file?: string; bookmarks?: string }> }) {
  const { file, bookmarks } = await searchParams;
  const saved = bookmarks === '1';
  const local = localHost((await headers()).get('host'));
  const repo = local ? await workspace().catch(() => null) : null;
  const path = !saved && typeof file === 'string' ? file : '';
  return <main className="mx-auto flex w-full max-w-[100rem] flex-col gap-5">
    <H1 className="text-3xl font-semibold">Organon Runtime</H1>
    <RuntimeNav active={saved ? 'Bookmarks' : 'Source'} />
    {repo ? <SourceBrowser paths={repo.paths} file={path} source={path ? await repo.read(path) : null} saved={saved} />
      : <p>{local ? 'Source browsing requires Git and an Organon checkout.' : 'Open Studio on localhost to browse the checkout.'}</p>}
  </main>;
}
