import { ListShapeSchema, type ListShape } from '@graphics/schema/list';
import { ListItems } from './items';
import ListRenderer from './list';

// Static lists can stay on the server. Only interactive lists need client state.
export function renderList(input: ListShape) {
  const list = ListShapeSchema.parse(input);
  return list.navigation?.search || list.navigation?.pagination
    ? <ListRenderer list={list} />
    : <ListItems list={list} />;
}
