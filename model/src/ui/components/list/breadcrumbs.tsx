import { clsx } from 'clsx';
import Link from 'next/link';
import { LinkSchema, type BreadcrumbItem } from '../../../schema/graphics/link';

export interface BreadcrumbsProps {
  breadcrumbs: BreadcrumbItem[];
  className?: string;
}

export function BreadcrumbsRenderer({ breadcrumbs, className }: BreadcrumbsProps) {
  return (
    <nav aria-label="Breadcrumb" className="mb-6 block">
      <ol className={clsx('flex flex-wrap text-xl md:text-2xl', className)}>
        {breadcrumbs.map((item, index) => {
          const { href, label, active } = LinkSchema.parse(item);
          return (
            <li key={href} className={active ? 'text-ink' : 'text-slate-600'}>
              <Link href={href} aria-current={active ? 'page' : undefined}>
                {label}
              </Link>
              {index < breadcrumbs.length - 1 && (
                <span aria-hidden="true" className="mx-3 inline-block">/</span>
              )}
            </li>
          );
        })}
      </ol>
    </nav>
  );
}
