'use client';

import Link from 'next/link';
import { useState } from 'react';
import { ChevronDownIcon } from '@heroicons/react/24/outline';
import type { KantStudy } from '../../data/model/kant';

export function Shelf({ index, file, selected, route }: {
  index: KantStudy['index']; file: string; selected: string; route: string;
}) {
  const [open, toggle] = useState(false);
  const [book, choose] = useState(file);
  const [search, setSearch] = useState('');
  const term = search.trim().toLowerCase();
  const families = [...new Set(index.map(b => b.family))];
  const visible = index.flatMap(b => b.entries.filter(e => term
    ? [b.title, b.family, e.title, e.id].join(' ').toLowerCase().includes(term)
    : b.file === book).map(e => ({ ...e, book: b.title })));
  return <aside className="min-w-0 self-start rounded-xl border border-slate-200 p-3 @4xl/studio:sticky @4xl/studio:top-4">
    <button type="button" aria-controls="kant-shelf" aria-expanded={open} onClick={() => toggle(!open)}
      className="flex w-full items-center justify-between gap-2 px-1 py-1 font-semibold @4xl/studio:hidden">
      Browse {index.length} Workbooks <ChevronDownIcon className={'size-5 ' + (open ? 'rotate-180' : '')}/>
    </button>
    <h2 className="mb-3 hidden items-baseline justify-between px-1 font-semibold @4xl/studio:flex">
      Workbooks <span className="text-sm font-normal text-slate-500">{index.length} books</span>
    </h2>
    <div id="kant-shelf" className={open ? '@max-4xl/studio:mt-3' : 'hidden @4xl/studio:block'}>
      <input type="search" aria-label="Search Kant entries" placeholder="Find an entry or book" value={search}
        onChange={e => setSearch(e.target.value)} className="w-full rounded-lg border-slate-300 text-sm"/>
      {!term && <select aria-label="Kant Workbook" value={book} onChange={e => choose(e.target.value)}
        className="mt-2 w-full rounded-lg border-slate-300 text-sm font-medium">
        {families.map(family => <optgroup key={family} label={family}>
          {index.filter(b => b.family === family).map(b => <option key={b.file} value={b.file}>{b.title}</option>)}
        </optgroup>)}
      </select>}
      <nav aria-label="Kant entries" className="mt-3 max-h-44 space-y-1 overflow-y-auto @4xl/studio:max-h-[58vh]">
        {visible.map(e => <Link key={e.id} href={route + '?entry=' + e.id + '#reading'} prefetch={false} onClick={() => toggle(false)}
          aria-current={e.id === selected ? 'page' : undefined}
          className="block rounded-lg px-3 py-2 text-sm leading-5 text-slate-700 hover:bg-slate-50 aria-[current]:bg-violet-50 aria-[current]:font-semibold aria-[current]:text-violet-900">
          {term && <span className="block text-xs text-slate-500">{e.book}</span>}
          {e.title}
        </Link>)}
        {!visible.length && <p className="p-2 text-sm text-slate-500" role="status">No matching entries.</p>}
      </nav>
    </div>
  </aside>;
}
