import { z } from 'zod';
import { inspectorRead, agentResult } from '../../src/sdsl/plugin-api';
import { Program, Result, Script, parseScript } from '../../src/sdsl/baseframe';
import { initialScript } from '../../src/sdsl/baseframe/script';
import { BaseFrameStudies } from './app/schema/baseframe';
import type { Idea } from '../../src/sdsl/idea';

export const baseframe = {
  kind: 'specialized',
  section: 'Design',
  id: 'baseframe',
  controller: 'BaseFrameController',
  name: 'BaseFrame',
  route: '/baseframe',
} satisfies Idea['components'][number];

const empty = z.strictObject({});
export const baseframeOperations = {
  compile: inspectorRead('Studio', 'Compile a BF script into a validated graph pattern and projection.',
    z.strictObject({ script: Script }), Program, { script: initialScript }),
  collect: inspectorRead('Kernel', 'Match a BaseFrame path and inspect the bound Nodes, Links and Polars plans.',
    Program, agentResult(Result), parseScript(initialScript)),
  walks: inspectorRead('Recording', 'Inspect recorded Token and Lemma paths with their plan.',
    empty, BaseFrameStudies.shape.walks, {}),
  surprisal: inspectorRead('Recording', 'Inspect the recorded unigram estimates and plan.',
    empty, BaseFrameStudies.shape.surprisal, {}),
};
