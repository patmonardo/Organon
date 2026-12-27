import { cn } from '@sdk/graphics/lib/utils';
import { MagnifyingGlassIcon, XMarkIcon } from '@heroicons/react/24/outline';
import type { CatalogEntry } from '@/schema/catalog';
import { group, groups } from './entries';

type Group = typeof groups[number];

export function CatalogFilters({ componentsOnly, matches, recorded, filter, query, onQuery, onFilter }: {
  componentsOnly: boolean;
  matches: CatalogEntry[];
  recorded: boolean;
  filter: Group;
  query: string;
  onQuery: (value: string) => void;
  onFilter: (value: Group) => void;
}) {
  return <div className="space-y-4">
    <div className="relative">
      <MagnifyingGlassIcon className="absolute left-4 top-3 size-5 text-slate-500" />
      <input type="search" aria-label="Search Catalog" placeholder="Search names, operators, settings and columns"
        className="w-full rounded-xl border-slate-300 py-2.5 pl-12 pr-10 text-sm focus:ring-blue-600 sm:text-base"
        value={query} onChange={event => onQuery(event.target.value)} />
      {query && <button type="button" aria-label="Clear search" onClick={() => onQuery('')} className="absolute right-3 top-3 text-slate-600"><XMarkIcon className="size-5" /></button>}
    </div>
    {!componentsOnly && <div role="group" aria-label="Filter catalog" className="flex flex-wrap gap-2">
      {groups.map(label => {
        if (recorded && (label === 'Frame Components' || label === 'Resources')) return null;
        const count = label === 'All' ? matches.length : matches.filter(row => group(row) === label).length;
        return <button type="button" key={label} aria-pressed={label === filter}
          onClick={() => onFilter(label)}
          className={cn('rounded-lg px-3 py-2 text-sm font-medium', label === filter ? 'bg-blue-700 text-white' : 'bg-slate-100 text-slate-700 hover:bg-slate-200')}>
          {label} <span className="ml-1 tabular-nums opacity-80">{count}</span>
        </button>;
      })}
    </div>}
  </div>;
}
