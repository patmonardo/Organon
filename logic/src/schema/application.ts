import { z } from 'zod';

import { gdsApplicationBase } from './common';
import { Program as DataFrameProgram } from './dataframe';
import { Program as BaseFrameProgram } from './baseframe';
import { Program as MetaFrameProgram } from './metaframe';
export { gdsApplicationBase };

import {
  GdsGraphStoreCatalogCallSchema,
  type GdsGraphStoreCatalogCall,
} from './graph-store-catalog';
import { GdsGraphStoreCallSchema, type GdsGraphStoreCall } from './graph-store';
import { GdsAlgorithmsCallSchema, type GdsAlgorithmsCall } from './algorithms';
import { GdsFormEvalCallSchema, type GdsFormEvalCall } from './program';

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

export const GdsApplicationCallSchema = z.union([
  GdsGraphStoreCatalogCallSchema,
  GdsGraphStoreCallSchema,
  GdsAlgorithmsCallSchema,
  GdsFormEvalCallSchema,
  GdsDataFrameCollectSchema,
  GdsBaseFrameCollectSchema,
  GdsMetaFrameCollectSchema,
]);

export type GdsApplicationCall =
  | GdsGraphStoreCatalogCall
  | GdsGraphStoreCall
  | GdsAlgorithmsCall
  | GdsFormEvalCall
  | GdsDataFrameCollect
  | GdsBaseFrameCollect
  | GdsMetaFrameCollect;

export function gdsApplicationOperationId(call: GdsApplicationCall): string {
  return `gds.${call.facade}.${call.op}`;
}
