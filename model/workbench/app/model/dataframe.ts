import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { DoctrineRecordings, ArithmeticRecording, LabelRecording, NestedRecording, SelectionRecording } from '@data/schema/dataframe';

function recording(name: string): unknown {
  const file = join(process.cwd(), '../../gds/fixtures.old/collections/dataframe', name);
  return JSON.parse(readFileSync(file, 'utf8'));
}

export const arithmetic = ArithmeticRecording.parse(recording('dataframe_arithmetic.json'));
export const selection = SelectionRecording.parse(recording('dataframe_selection.json'));
export const labels = LabelRecording.parse(recording('dataframe_labels.json'));
export const nested = NestedRecording.parse(recording('dataframe_nested.json'));

export const studies = DoctrineRecordings.parse({
  types: recording('dataframe_type_judgment.json'),
  clock: recording('dataframe_clock.json'),
  predicates: recording('dataframe_predicates.json'),
  scope: recording('dataframe_scope.json'),
  windows: recording('dataframe_windows.json'),
});
