import { z } from 'zod';
import { GdsCorpusOperations, GdsLanguageOperations } from '@organon/logic/dist/schema/collections.js';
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
  tokenize: inspectorRead('Kernel', 'Language · Split text into tokens with UTF-8 byte spans.',
    GdsLanguageOperations.tokenize.call.shape.program, agentResult(GdsLanguageOperations.tokenize.result),
    { text: 'Who supplies paper?' }),
  parse: inspectorRead('Kernel', 'Language · Read all complete interpretations of a short feature grammar.',
    GdsLanguageOperations.parse.call.shape.program, agentResult(GdsLanguageOperations.parse.result),
    { tokens: ['paper'], grammar: "Product[ID=11] -> 'paper'" }),
  wordIndex: inspectorRead('Kernel', 'Corpus · Index lowercase words and UTF-8 byte spans in document order.',
    GdsCorpusOperations.wordIndex.call.shape.program, agentResult(GdsCorpusOperations.wordIndex.result),
    { documents: ['Hegel and logic', 'Science of Logic'] }),
  compile: inspectorRead('Studio', 'Compile an LF corpus, character threshold and quantified claims.',
    z.strictObject({ script: Script }), Program, { script: initialScript }),
  collect: inspectorRead('Kernel', 'Interpret a Boolean Feature and check each claim against its witnesses.',
    Program, agentResult(Result), parseScript(initialScript)),
};
