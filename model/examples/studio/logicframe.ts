import { z } from 'zod';
import { inspectorRead, agentResult } from '../../src/sdsl/plugin-api';
import { Program, Result, Script, initialScript, parseScript } from '../../src/sdsl/logicframe';
import type { Idea } from '../../src/sdsl/idea';

export const logicframe = {
  kind: 'specialized',
  section: 'Design',
  id: 'logicframe',
  controller: 'LogicFrameController',
  name: 'LogicFrame',
  route: '/logicframe',
} satisfies Idea['components'][number];

export const logicframeOperations = {
  compile: inspectorRead('Studio', 'Compile an LF corpus, character threshold and quantified claims.',
    z.strictObject({ script: Script }), Program, { script: initialScript }),
  collect: inspectorRead('Kernel', 'Interpret a Boolean Feature and check each claim against its witnesses.',
    Program, agentResult(Result), parseScript(initialScript)),
};
