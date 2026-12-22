import { z } from 'zod';
import { GdsGraphFrameCallSchema } from './graphframe';
import { gdsApplicationBase } from './common';
import { Program as DataFrameProgram, Result as DataFrameResult } from './dataframe';
import { Program as BaseFrameProgram, Result as BaseFrameResult } from './baseframe';
import { Program as MetaFrameProgram, Result as MetaFrameResult } from './metaframe';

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

// The Agent generator uses the keys as method groups and Rust module names.
// The call schema supplies the wire name. Dataset administration stays separate.
export const GdsCollectionsOperations = {
  dataframe: { call: GdsDataFrameCollectSchema, result: DataFrameResult },
  baseframe: { call: GdsBaseFrameCollectSchema, result: BaseFrameResult },
  metaframe: { call: GdsMetaFrameCollectSchema, result: MetaFrameResult },
} as const;

export const GdsCollectionsCallSchema = z.union([
  ...Object.values(GdsCollectionsOperations).map(op => op.call), GdsGraphFrameCallSchema,
]);
export type GdsCollectionsCall = z.infer<typeof GdsCollectionsCallSchema>;
