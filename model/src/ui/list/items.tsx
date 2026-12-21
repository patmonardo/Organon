import type { Link } from '@graphics/schema/link';
import type { DisplayListItem, DisplayList } from '@graphics/schema/list';
import { LinkRenderer } from './link';

// Search the same values the reader sees. Internal keys and nested records stay out.
export function fields(item: DisplayListItem) {
  return Object.entries(item.content).filter(([key, value]) =>
    key !== 'id' && (typeof value === 'string' || typeof value === 'number' || typeof value === 'boolean'));
}

function Relations({ links, nested = false }: { links?: Link[]; nested?: boolean }) {
  if (!links?.length) return null;
  return <ul className={nested
    ? 'ml-2 mt-2 space-y-2 border-l-2 border-slate-200 pl-4'
    : 'flex flex-wrap items-center gap-x-4 gap-y-2'}>
    {links.map(link => <li key={link.href + ':' + link.label} className="flex min-w-0">
      <LinkRenderer link={link} />
    </li>)}
  </ul>;
}

const spacing = { compact: 'p-2.5', normal: 'p-4', relaxed: 'p-6' };
const alignment = { start: 'items-start', center: 'items-center', end: 'items-end' };

export function ListItems({ list }: { list: DisplayList }) {
  const { layout, items, relations, label } = list;
  const grid = layout.type === 'grid';
  const tree = layout.type === 'hierarchical';
  return <div className="@container space-y-3">
    <Relations links={relations} />
    {items.length === 0 ? <p className="py-5 text-center text-sm text-slate-600">No items found</p> :
      <ul aria-label={label} className={grid
        ? 'grid gap-3 @sm:grid-cols-2'
        : 'divide-y divide-slate-200 overflow-hidden rounded-xl border border-slate-200 bg-surface'}>
        {items.map(item => <li key={item.id} className={[
          spacing[layout.spacing ?? 'normal'], alignment[layout.alignment ?? (grid || tree ? 'start' : 'center')],
          'flex min-w-0 gap-3', grid || tree ? 'flex-col' : 'flex-wrap justify-between',
          grid ? 'rounded-xl border border-slate-200 bg-surface shadow-panel' : '',
        ].join(' ')}>
          <div className="min-w-0 text-sm [overflow-wrap:anywhere]">
            {fields(item).map(([key, value]) => <div key={key}
              className={key === 'name' ? 'font-semibold text-ink' : 'text-slate-600'}>{String(value)}</div>)}
          </div>
          <Relations links={item.relations} nested={tree} />
        </li>)}
      </ul>}
  </div>;
}
