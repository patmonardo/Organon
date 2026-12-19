import type { LinkShape } from '../../../schema/link';
import type { ListShape } from '../../../schema/list';
import { ListShapeSchema, type ListShape as DisplayList } from '../../../schema/graphics/list';
import { pageLink } from '../button/link';
import { ListItems } from './items';
import InteractiveList from './interactive';

export { default } from './interactive';

function enabledLinks(links?: LinkShape[]) {
  return links?.filter(link => !link.layout.disabled).map(pageLink);
}

// Preserve the SDK's nested Form layout and Link Shapes at its public boundary.
export function ListRenderer({ list }: { list: ListShape | DisplayList }) {
  const shape = ListShapeSchema.parse('id' in list ? {
    label: list.title || list.name,
    layout: { type: list.layout.type, spacing: list.layout.compact ? 'compact' : undefined },
    navigation: list.navigation,
    relations: enabledLinks(list.relations),
    items: list.items.map(item => ({ ...item, relations: enabledLinks(item.relations) })),
  } : list);
  return shape.navigation?.search || shape.navigation?.pagination
    ? <InteractiveList list={shape} />
    : <ListItems list={shape} />;
}
