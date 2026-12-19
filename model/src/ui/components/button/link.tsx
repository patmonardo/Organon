import type { LinkShape } from '../../../schema/link';
import type { Link } from '../../../schema/graphics/link';
import { LinkRenderer as PageLink } from '../list/link';

// The SDK stores presentation under layout. The Dashboard accepts a flat Link.
export function pageLink(link: Link | LinkShape): Link {
  if (!('layout' in link)) return link;
  const { href, label, icon, relation } = link.layout;
  const icons: Record<string, Link['icon']> = {
    edit: 'pencil', delete: 'trash', create: 'plus', view: 'arrow',
    pencil: 'pencil', trash: 'trash', plus: 'plus', eye: 'arrow',
    code: 'code', table: 'table', trace: 'trace', arrow: 'arrow',
  };
  return {
    label, href: href ?? '#',
    icon: icons[icon ?? relation ?? ''],
    relation: link.type === 'external' || link.type === 'reference' ? 'reference'
      : link.type === 'action' || relation === 'create' ? 'action' : 'navigate',
  };
}

export function LinkRenderer({ link }: { link: LinkShape | Link }) {
  if ('layout' in link && link.layout.disabled) {
    return <span aria-disabled="true">{link.layout.label}</span>;
  }
  return <PageLink link={pageLink(link)} />;
}
