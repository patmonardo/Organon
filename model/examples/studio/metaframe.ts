import { z } from 'zod';
import { inspectorRead, agentResult } from '../../src/sdsl/plugin-api';
import { Program, Result, Script, parseScript } from '../../src/sdsl/metaframe';
import { initialScript } from '../../src/sdsl/metaframe/script';
import type { Idea } from '../../src/sdsl/idea';

export const metaframe = {
  kind: 'specialized',
  section: 'Design',
  id: 'metaframe',
  controller: 'MetaFrameController',
  name: 'MetaFrame',
  route: '/metaframe',
} satisfies Idea['components'][number];

export const metaframeOperations = {
  compile: inspectorRead('Studio', 'Compile an MF script into a tagger Model, Features and a Plan.',
    z.strictObject({ script: Script }), Program, { script: initialScript }),
  collect: inspectorRead('Kernel', 'Materialize a MetaFrame and inspect admission, refusals and the Polars plans.',
    Program, agentResult(Result), parseScript(initialScript)),
};
