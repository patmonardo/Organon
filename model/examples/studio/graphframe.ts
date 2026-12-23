import { z } from 'zod';
import { inspectorRead, agentResult } from '../../src/sdsl/plugin-api';
import { Program, Result, Script, initialScript, parseScript } from '../../src/sdsl/graphframe';
import type { Idea } from '../../src/sdsl/idea';

export const graphframe = {
  kind: 'specialized',
  section: 'Design',
  id: 'graphframe',
  controller: 'GraphFrameController',
  name: 'GraphFrame',
  route: '/graphframe',
} satisfies Idea['components'][number];

export const graphframeOperations = {
  compile: inspectorRead('Studio', 'Compile a GF snapshot and relationship type selection.',
    z.strictObject({ script: Script }), Program, { script: initialScript }),
  collect: inspectorRead('Kernel', 'Stream directed relationships by original node ID from an inline GraphFrame.',
    Program, agentResult(Result), parseScript(initialScript)),
};
