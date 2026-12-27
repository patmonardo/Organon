import { cn } from '@sdk/graphics/lib/utils';
import type { CatalogEntry } from '@/schema/catalog';
import { group, groups } from './entries';

type Group = typeof groups[number];

export function CatalogFilters({ matches, filter, onFilter }: {
  matches: CatalogEntry[];
  filter: Group;
  onFilter: (value: Group) => void;
}) {
  return <div role="group" aria-label="Filter operations" className="flex flex-wrap gap-2">
    {groups.map(label => {
      const count = label === 'All' ? matches.length : matches.filter(row => group(row) === label).length;
      return <button type="button" key={label} aria-pressed={label === filter}
        onClick={() => onFilter(label)}
        className={cn('rounded-lg px-3 py-2 font-medium', label === filter ? 'bg-blue-700 text-white' : 'bg-slate-100 text-slate-700 hover:bg-slate-200')}>
        {label} <span className="ml-1 tabular-nums opacity-80">{count}</span>
      </button>;
    })}
  </div>;
}
