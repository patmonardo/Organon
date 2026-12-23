import { LinkRenderer } from '../runtime/ui';

const pages = [
  ['Modules', '/runtime'],
  ['Code map', '/runtime/map'],
  ['Source', '/runtime/source'],
  ['Bookmarks', '/runtime/source?bookmarks=1'],
] as const;

export function RuntimeNav({ active }: { active: typeof pages[number][0] }) {
  return <nav aria-label="Runtime Browser" className="flex flex-wrap gap-x-5 gap-y-1 border-b border-slate-200 text-sm font-semibold">
    {pages.map(([title, href]) => <div key={title} className={'border-b-2 py-2 ' +
      (active === title ? 'border-blue-700' : 'border-transparent')}>
      <LinkRenderer link={{ href, label: title, active: active === title }} />
    </div>)}
  </nav>;
}
