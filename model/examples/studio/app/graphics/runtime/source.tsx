import { SourceBrowser } from '../source-browser';
import { RuntimeNav } from '../runtime-nav';
import type { SourceModel } from '../../server/runtime';

export function Source({ paths, file, source, saved, local }: SourceModel) {
  return <main className="mx-auto flex w-full max-w-[100rem] flex-col gap-5">
    <RuntimeNav local={local} active={saved ? 'bookmarks' : 'source'} />
    {paths ? <SourceBrowser paths={paths} file={file} source={source} saved={saved} />
      : <p>{local ? 'Source browsing requires Git and an Organon checkout.' : 'Open Studio on localhost to browse the checkout.'}</p>}
  </main>;
}
