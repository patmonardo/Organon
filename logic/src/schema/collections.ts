import { z } from 'zod';
import { GdsGraphFrameCallSchema } from './graphframe';
import { gdsApplicationBase } from './common';
import { Program as DataFrameProgram, Result as DataFrameResult } from './dataframe';
import { Program as BaseFrameProgram, Result as BaseFrameResult } from './baseframe';
import { Program as MetaFrameProgram, Result as MetaFrameResult } from './metaframe';
import { Program as LogicFrameProgram, Result as LogicFrameResult, Tokenize, Tokens, Parse, Readings, IndexDocuments, WordIndex } from './logicframe';
import { Program as GraphFrameProgram, Result as GraphFrameResult } from './graphframe-collect';

export const GdsDataFrameCollectSchema = gdsApplicationBase(z.literal('collections')).extend({
  op: z.literal('dataframeCollect'),
  program: DataFrameProgram,
});
export type GdsDataFrameCollect = z.infer<typeof GdsDataFrameCollectSchema>;

export const GdsBaseFrameCollectSchema = gdsApplicationBase(z.literal('collections')).extend({
  op: z.literal('baseframeCollect'),
  program: BaseFrameProgram,
});
export type GdsBaseFrameCollect = z.infer<typeof GdsBaseFrameCollectSchema>;

export const GdsMetaFrameCollectSchema = gdsApplicationBase(z.literal('collections')).extend({
  op: z.literal('metaframeCollect'),
  program: MetaFrameProgram,
});
export type GdsMetaFrameCollect = z.infer<typeof GdsMetaFrameCollectSchema>;

export const GdsLogicFrameCollectSchema = gdsApplicationBase(z.literal('collections')).extend({
  op: z.literal('logicframeCollect'),
  program: LogicFrameProgram,
});
export type GdsLogicFrameCollect = z.infer<typeof GdsLogicFrameCollectSchema>;

export const GdsGraphFrameCollectSchema = gdsApplicationBase(z.literal('collections')).extend({
  op: z.literal('graphframeCollect'),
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

// Component methods keep their owning Frame. A tokenizer isn't a sixth Frame.
export const GdsLanguageOperations = {
  tokenize: {
    call: gdsApplicationBase(z.literal('collections')).extend({
      op: z.literal('logicframeLanguageTokenize'), program: Tokenize,
    }),
    result: Tokens,
  },
  parse: {
    call: gdsApplicationBase(z.literal('collections')).extend({
      op: z.literal('logicframeLanguageParse'), program: Parse,
    }),
    result: Readings,
  },
} as const;

export const GdsCorpusOperations = {
  wordIndex: {
    call: gdsApplicationBase(z.literal('collections')).extend({
      op: z.literal('logicframeCorpusWordIndex'), program: IndexDocuments,
    }),
    result: WordIndex,
  },
} as const;

export const GdsCollectionsCallSchema = z.union([
  ...Object.values(GdsCollectionsOperations).map(op => op.call),
  ...Object.values(GdsLanguageOperations).map(op => op.call),
  ...Object.values(GdsCorpusOperations).map(op => op.call),
  GdsGraphFrameCallSchema,
]);
export type GdsCollectionsCall = z.infer<typeof GdsCollectionsCallSchema>;
