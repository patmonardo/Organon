import { displayList, type DisplayList, type ListShape } from '../../schema/list';
import { ListItems } from './items';
import InteractiveList from './interactive';

export { default } from './interactive';

export function ListRenderer({ list }: { list: ListShape | DisplayList }) {
  const shape = displayList(list);
  return shape.navigation?.search || shape.navigation?.pagination
    ? <InteractiveList list={shape} />
    : <ListItems list={shape} />;
}
