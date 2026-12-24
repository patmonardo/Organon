'use client';

import { useRef, useState } from 'react';
import { ChevronLeftIcon, ChevronRightIcon, MagnifyingGlassIcon } from '@heroicons/react/24/outline';
import type { DisplayList } from '@graphics/schema/list';
import { fields, ListItems } from './items';

export default function ListRenderer({ list }: { list: DisplayList }) {
  const input = useRef<HTMLInputElement>(null);
  const [query, setQuery] = useState('');
  const [page, setPage] = useState(1);
  const { navigation, items, label = 'items' } = list;
  const search = navigation?.search ? query.trim().toLowerCase() : '';
  const matches = search ? items.filter(item => [
    ...fields(item).map(([, value]) => String(value)),
    ...(item.relations ?? []).map(link => link.label),
  ].some(text => text.toLowerCase().includes(search))) : items;

  // Only paginate when requested. A replacement data set may have fewer pages.
  const size = navigation?.pagination ? navigation.pageSize ?? 10 : matches.length || 1;
  const pages = Math.max(1, Math.ceil(matches.length / size));
  const current = Math.min(page, pages);
  const start = (current - 1) * size;
  const visible = matches.slice(start, start + size);
  function filter(value: string) {
    setQuery(value);
    setPage(1);
  }

  return <div className="space-y-3">
    {navigation?.search && <div className="relative">
      <MagnifyingGlassIcon aria-hidden="true" className="absolute left-3 top-3 size-4 text-slate-500" />
      <input ref={input} type="search" aria-label={'Search ' + label} placeholder={'Search ' + label}
        value={query} onChange={event => filter(event.target.value)}
        className="h-10 w-full rounded-lg border-slate-300 pl-9 pr-16 text-sm placeholder-shown:pr-2 focus:border-action focus:ring-action [&::-webkit-search-cancel-button]:hidden" />
      {query && <button type="button" onClick={() => { filter(''); input.current?.focus(); }}
        className="absolute right-2 top-1 rounded-md p-2 text-xs font-medium text-action hover:underline">Clear</button>}
    </div>}
    <ListItems list={{ ...list, items: visible }} />
    <div className="flex flex-wrap items-center justify-between gap-2 text-xs text-slate-600">
      <span role="status">{matches.length ? (start + 1) + '–' + (start + visible.length) + ' of ' + matches.length : '0 results'}</span>
      {pages > 1 && <nav aria-label={label + ' pages'} className="flex items-center gap-2">
        <button type="button" aria-label="Previous page" disabled={current === 1} onClick={() => setPage(current - 1)}
          className="rounded-lg border bg-surface p-2 text-action disabled:text-slate-400">
          <ChevronLeftIcon className="size-4" />
        </button>
        Page {current} of {pages}
        <button type="button" aria-label="Next page" disabled={current === pages} onClick={() => setPage(current + 1)}
          className="rounded-lg border bg-surface p-2 text-action disabled:text-slate-400">
          <ChevronRightIcon className="size-4" />
        </button>
      </nav>}
    </div>
  </div>;
}
