'use client';

import { useRouter } from 'next/navigation';
import { appHostHref, runtimeHref } from '../data/directory/entries';
import { FrameTools } from './frame-tools';
import { RuntimeIcon } from './navigation-items';

const browser = { map: 'Code map', source: 'Source', bookmarks: 'Bookmarks' };
const tools = { workspace: 'Workspace', host: 'AppHost', ...browser };

export function RuntimeNav({ active, local, method }: { active: keyof typeof tools; local: boolean; method?: string }) {
  const router = useRouter();
  function open(mode: keyof typeof tools) {
    const pages = {
      workspace: method ? runtimeHref(method) : '/runtime',
      host: appHostHref(method),
      map: '/runtime/map',
      source: '/runtime/source',
      bookmarks: '/runtime/source?bookmarks=1',
    };
    router.push(pages[mode]);
  }
  return <header className="flex flex-wrap items-center justify-between gap-4">
    <div className="flex items-center gap-3">
      <span className="rounded-xl bg-cyan-800 p-2.5 text-white"><RuntimeIcon className="size-7"/></span>
      <div>
        <p className="text-xs font-semibold tracking-wider text-cyan-800 uppercase">Organon Studio</p>
        <h1 className="text-3xl font-semibold tracking-tight">Runtime</h1>
      </div>
    </div>
    <nav aria-label="Runtime Browser">
      {local ? <FrameTools tools={tools} mode={active} open={open}/>
        : <FrameTools tools={{ workspace: 'Workspace', ...browser }} mode={active === 'host' ? 'workspace' : active} open={open}/>}
    </nav>
  </header>;
}
