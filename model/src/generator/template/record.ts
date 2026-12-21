import { createElement } from 'react';
import { RecordPage, type RecordActions, type RecordDesign } from '../../ui/record/page';
import type { RecordScreen } from '../component/record-controller';

export type { RecordActions };

export function recordView(design: RecordDesign) {
  return function RecordView(props: { page: RecordScreen; handlers: RecordActions }) {
    return createElement(RecordPage, { design, ...props });
  };
}
