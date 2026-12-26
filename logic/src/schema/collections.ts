import { z } from 'zod';
import { GdsGraphFrameCallSchema } from './graphframe';
import { gdsApplicationBase } from './common';
import { Program as DataFrameProgram, Result as DataFrameResult } from './dataframe';
import { Program as BaseFrameProgram, Result as BaseFrameResult } from './baseframe';
import { Program as MetaFrameProgram, Result as MetaFrameResult } from './metaframe';
import { Program as LogicFrameProgram, Result as LogicFrameResult, Tokenize, Tokens, Parse, Readings, IndexDocuments, WordIndex } from './logicframe';
import { Program as GraphFrameProgram, Result as GraphFrameResult } from './graphframe-collect';

export const GdsDataFrameCollectSchema = gdsApplicationBase(z.literal('collections')).extend({
  op: z.literal('dataframe.collect'),
  program: DataFrameProgram,
});
export type GdsDataFrameCollect = z.infer<typeof GdsDataFrameCollectSchema>;

export const GdsBaseFrameCollectSchema = gdsApplicationBase(z.literal('collections')).extend({
  op: z.literal('baseframe.collect'),
  program: BaseFrameProgram,
});
export type GdsBaseFrameCollect = z.infer<typeof GdsBaseFrameCollectSchema>;

export const GdsMetaFrameCollectSchema = gdsApplicationBase(z.literal('collections')).extend({
  op: z.literal('metaframe.collect'),
  program: MetaFrameProgram,
});
export type GdsMetaFrameCollect = z.infer<typeof GdsMetaFrameCollectSchema>;

export const GdsLogicFrameCollectSchema = gdsApplicationBase(z.literal('collections')).extend({
  op: z.literal('logicframe.collect'),
  program: LogicFrameProgram,
});
export type GdsLogicFrameCollect = z.infer<typeof GdsLogicFrameCollectSchema>;

export const GdsGraphFrameCollectSchema = gdsApplicationBase(z.literal('collections')).extend({
  op: z.literal('graphframe.collect'),
  program: GraphFrameProgram,
});
export type GdsGraphFrameCollect = z.infer<typeof GdsGraphFrameCollectSchema>;

// The Agent generator uses the keys as method groups and Rust module names.
// The call schema supplies the wire name. Dataset administration stays separate.
export const GdsCollectionsOperations = {
  dataframe: { call: GdsDataFrameCollectSchema, result: DataFrameResult },
  baseframe: { call: GdsBaseFrameCollectSchema, result: BaseFrameResult },
  metaframe: { call: GdsMetaFrameCollectSchema, result: MetaFrameResult },
  logicframe: { call: GdsLogicFrameCollectSchema, result: LogicFrameResult },
  graphframe: { call: GdsGraphFrameCollectSchema, result: GraphFrameResult },
} as const;

// The Frame owns the Agent API. On the wire the Component names its own method.
export const GdsLanguageOperations = {
  tokenize: {
    call: gdsApplicationBase(z.literal('collections')).extend({
      op: z.literal('language.tokenize'), program: Tokenize,
    }),
    result: Tokens,
  },
  parse: {
    call: gdsApplicationBase(z.literal('collections')).extend({
      op: z.literal('language.parse'), program: Parse,
    }),
    result: Readings,
  },
} as const;

export const GdsCorpusOperations = {
  wordIndex: {
    call: gdsApplicationBase(z.literal('collections')).extend({
      op: z.literal('corpus.wordIndex'), program: IndexDocuments,
    }),
    result: WordIndex,
  },
} as const;

export const GdsComponentOperations = [
  { frame: 'logicframe', name: 'language', methods: Object.entries(GdsLanguageOperations) },
  { frame: 'logicframe', name: 'corpus', methods: Object.entries(GdsCorpusOperations) },
] as const;

export const GdsDirectCollectionCalls = [
  ...Object.values(GdsCollectionsOperations).map(op => op.call),
  ...GdsComponentOperations.flatMap(({ methods }) => methods.map(([, op]) => op.call)),
];

export const GdsCollectionsCallSchema = z.union([
  ...GdsDirectCollectionCalls,
  GdsGraphFrameCallSchema,
]);
export type GdsCollectionsCall = z.infer<typeof GdsCollectionsCallSchema>;
