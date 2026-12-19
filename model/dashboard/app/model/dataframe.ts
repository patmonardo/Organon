import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { ArithmeticRecording, LabelRecording, NestedRecording, SelectionRecording } from '@data/schema/dataframe';

function recording(name: string): unknown {
  const file = join(process.cwd(), '../../gds/fixtures/collections/dataframe', name);
  return JSON.parse(readFileSync(file, 'utf8'));
}

export const arithmetic = ArithmeticRecording.parse(recording('dataframe_arithmetic.json'));
export const selection = SelectionRecording.parse(recording('dataframe_selection.json'));
export const labels = LabelRecording.parse(recording('dataframe_labels.json'));
export const nested = NestedRecording.parse(recording('dataframe_nested.json'));
