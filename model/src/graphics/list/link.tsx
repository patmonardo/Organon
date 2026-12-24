import NextLink from 'next/link';
import {
  ArrowRightIcon, CodeBracketIcon, PencilIcon, PlusIcon, ShareIcon, TableCellsIcon, TrashIcon,
} from '@heroicons/react/24/outline';
import { LinkSchema, type Link } from '@graphics/schema/link';

const icons = {
  pencil: PencilIcon, trash: TrashIcon, plus: PlusIcon, arrow: ArrowRightIcon,
  code: CodeBracketIcon, table: TableCellsIcon, trace: ShareIcon,
} satisfies Record<NonNullable<Link['icon']>, typeof PlusIcon>;

const styles = {
  navigate: 'text-action hover:text-action-hover hover:underline',
  reference: 'text-slate-600 hover:text-action hover:underline',
  action: 'rounded-lg bg-action px-3 py-2 text-white shadow-panel hover:bg-action-hover',
};

export function LinkRenderer({ link }: { link: Link }) {
  const { href, label, relation = 'navigate', active, icon } = LinkSchema.parse(link);
  const Icon = icon && icons[icon];
  const props = {
    href,
    'aria-current': active ? 'page' as const : undefined,
    className: 'inline-flex min-w-0 items-center gap-1.5 rounded-lg text-sm font-medium underline-offset-4 ' +
      'aria-[current=page]:underline aria-[current=page]:decoration-2 ' + styles[relation],
  };
  const content = <>
    {Icon && <Icon aria-hidden="true" className="size-4 shrink-0" />}
    <span className="[overflow-wrap:anywhere]">{label}</span>
  </>;
  // A document such as a JSON reference has no Next page to request first.
  return relation === 'reference'
    ? <a {...props}>{content}</a>
    : <NextLink {...props} prefetch={false}>{content}</NextLink>;
}

export function renderLink(link: Link) {
  return <LinkRenderer link={link} />;
}
