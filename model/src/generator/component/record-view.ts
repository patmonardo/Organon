import { createElement } from 'react';
import type { RecordDesign } from '../template/record';
import { RecordPage, type RecordActions } from '../../graphics/record/page';
import type { RecordScreen } from './record-controller';

export type { RecordActions };

export function recordView(design: RecordDesign, storeLabel?: string) {
  return function RecordView(props: { page: RecordScreen; handlers: RecordActions }) {
    return createElement(RecordPage, { design, storeLabel, ...props });
  };
}
