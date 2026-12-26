import Link from 'next/link';
import { RuntimeIcon } from './navigation-items';

const pages = [
  ['Overview', '/runtime'],
  ['Code map', '/runtime/map'],
  ['Source', '/runtime/source'],
  ['Bookmarks', '/runtime/source?bookmarks=1'],
] as const;

export function RuntimeNav({ active }: { active: typeof pages[number][0] }) {
  return <header className="flex flex-wrap items-center justify-between gap-4">
    <div className="flex items-center gap-3">
      <span className="rounded-xl bg-cyan-800 p-2.5 text-white"><RuntimeIcon className="size-7"/></span>
      <div>
        <p className="text-xs font-semibold tracking-wider text-cyan-800 uppercase">Organon Studio</p>
        <h1 className="text-3xl font-semibold tracking-tight">Runtime</h1>
      </div>
    </div>
    <nav aria-label="Runtime Browser" className="grid w-full grid-cols-2 rounded-lg bg-slate-100 p-1 text-sm font-medium text-slate-600 @xs/studio:flex @xs/studio:justify-between @md/studio:w-auto">
      {pages.map(([title, href]) => <Link key={title} href={href} prefetch={false}
        aria-current={active === title ? 'page' : undefined}
        className="rounded-md px-1.5 py-2 text-center @md/studio:px-3 hover:text-cyan-800 aria-[current=page]:bg-white aria-[current=page]:text-cyan-800 aria-[current=page]:shadow-sm">
        {title}
      </Link>)}
    </nav>
  </header>;
}
