import { collectFrame, frameTransport } from './frame-action';
import type { PluginRequest } from '@sdk/sdsl/idea';
import arithmetic from '@gds/fixtures/collections/dataframe/dataframe_arithmetic.json';
import selection from '@gds/fixtures/collections/dataframe/dataframe_selection.json';
import labels from '@gds/fixtures/collections/dataframe/dataframe_labels.json';
import nested from '@gds/fixtures/collections/dataframe/dataframe_nested.json';
import types from '@gds/fixtures/collections/dataframe/dataframe_type_judgment.json';
import clock from '@gds/fixtures/collections/dataframe/dataframe_clock.json';
import predicates from '@gds/fixtures/collections/dataframe/dataframe_predicates.json';
import scope from '@gds/fixtures/collections/dataframe/dataframe_scope.json';
import windows from '@gds/fixtures/collections/dataframe/dataframe_windows.json';
import {
  ArithmeticRecording, SelectionRecording, LabelRecording, NestedRecording, DoctrineRecordings,
} from '@/schema/dataframe';

// Validate the recorded GDS experiments once, before any lesson can display them.
const recordings = {
  arithmetic: ArithmeticRecording.parse(arithmetic),
  selection: SelectionRecording.parse(selection),
  labels: LabelRecording.parse(labels),
  nested: NestedRecording.parse(nested),
  studies: DoctrineRecordings.parse({ types, clock, predicates, scope, windows }),
};

export function load({ query }: PluginRequest) {
  return { ...recordings, collect, transport: frameTransport(), initial: typeof query.lesson === 'string' ? query.lesson : '' };
}

export type DataFrameModel = ReturnType<typeof load>;

export async function collect(program: import('@sdk/sdsl/dataframe').Program) {
  'use server';
  return collectFrame(api => api.dataframe.collect(program));
}
