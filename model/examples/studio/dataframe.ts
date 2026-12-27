import { z } from 'zod';
import { agentResult, inspectorRead } from '../../src/sdsl/plugin-api';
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

export const dataframeOperations = {
  compile: inspectorRead('Studio', 'Compile a DF script into a validated TSJSON program.',
    z.strictObject({ script: Script }), Program, { script: initialScript }),
  collect: inspectorRead('Kernel', 'Collect an inline DataFrame and inspect its Polars plans.',
    Program, agentResult(Result), parseScript(initialScript)),
};
