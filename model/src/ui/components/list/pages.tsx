'use client';

import { ArrowLeftIcon, ArrowRightIcon } from '@heroicons/react/24/outline';
import Link from 'next/link';
import { usePathname, useSearchParams } from 'next/navigation';

export function generatePagination(current: number, total: number) {
  if (total <= 7) return Array.from({ length: total }, (_, i) => i + 1);
  if (current <= 3) return [1, 2, 3, 4, '...', total];
  if (current >= total - 2) return [1, '...', total - 3, total - 2, total - 1, total];
  return [1, '...', current - 1, current, current + 1, '...', total];
}

export default function Pagination({ totalPages }: { totalPages: number }) {
  const pathname = usePathname();
  const params = useSearchParams();
  if (totalPages < 2) return null;
  const requested = Number(params.get('page'));
  const page = Number.isSafeInteger(requested) && requested > 0 ? Math.min(requested, totalPages) : 1;
  function href(value: number) {
    const next = new URLSearchParams(params);
    next.set('page', String(value));
    return pathname + '?' + next.toString();
  }
  const base = 'inline-grid size-10 place-items-center rounded-lg text-sm font-medium';
  const link = base + ' text-slate-700 hover:bg-slate-100 hover:text-action';
  function arrow(direction: -1 | 1) {
    const to = page + direction;
    const Icon = direction === -1 ? ArrowLeftIcon : ArrowRightIcon;
    const icon = <Icon className="size-4" aria-hidden="true" />;
    return to < 1 || to > totalPages
      ? <span className={base + ' text-slate-300'}>{icon}</span>
      : <Link className={link} href={href(to)} aria-label={direction === -1 ? 'Previous page' : 'Next page'}>{icon}</Link>;
  }
  return <nav aria-label="Pagination" className="flex items-center gap-1">
    {arrow(-1)}
    <span className="px-2 text-sm text-slate-600 sm:hidden" aria-current="page">Page {page} of {totalPages}</span>
    <div className="hidden gap-1 sm:flex">
      {generatePagination(page, totalPages).map((value, i) => {
        if (typeof value !== 'number') return <span key={'gap-' + i} aria-hidden="true" className="self-center px-2">…</span>;
        return value === page
          ? <span key={value} aria-current="page" className={base + ' bg-action text-white'}>{page}</span>
          : <Link key={value} href={href(value)} className={link} aria-label={'Page ' + value}>{value}</Link>;
      })}
    </div>
    {arrow(1)}
  </nav>;
}
