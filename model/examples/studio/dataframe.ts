import { z } from 'zod';
import { agentResult, inspectorRead } from '../../src/sdsl/plugin-api';
import {
  ArithmeticRecording, SelectionRecording, LabelRecording, NestedRecording, DoctrineRecordings,
} from './app/schema/dataframe';
import { Program, Result, Script } from '../../src/sdsl/dataframe';
import { initialScript, parseScript } from '../../src/sdsl/dataframe/script';
import type { Idea } from '../../src/sdsl/idea';

export const dataframe = {
  kind: 'specialized',
  section: 'Design',
  id: 'dataframe',
  controller: 'DataFrameController',
  name: 'DataFrame',
  route: '/dataframe',
} satisfies Idea['components'][number];

const empty = z.strictObject({});
export const dataframeOperations = {
  compile: inspectorRead('Studio', 'Compile a DF script into a validated TSJSON program.',
    z.strictObject({ script: Script }), Program, { script: initialScript }),
  collect: inspectorRead('Kernel', 'Collect an inline DataFrame and inspect its Polars plans.',
    Program, agentResult(Result), parseScript(initialScript)),
  arithmetic: inspectorRead('Recording', 'Read the recorded series and scalar calculations.', empty, ArithmeticRecording, {}),
  selection: inspectorRead('Recording', 'Inspect recorded masks and row selection results.', empty, SelectionRecording, {}),
  labels: inspectorRead('Recording', 'Read the recorded label transformations.', empty, LabelRecording, {}),
  nested: inspectorRead('Recording', 'Read the recorded nested column study.', empty, NestedRecording, {}),
  studies: inspectorRead('Recording', 'Read the five recorded DataFrame Doctrine studies.', empty, DoctrineRecordings, {}),
};
