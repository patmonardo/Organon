import { z } from 'zod';

import { gdsApplicationBase } from './common';
import { GdsCollectionsCallSchema, type GdsCollectionsCall } from './collections';
import { GdsFormGraphCallSchema } from './graphframe';
export * from './graphframe';
export * from './collections';
export { gdsApplicationBase };

import {
  GdsGraphStoreCatalogCallSchema,
  type GdsGraphStoreCatalogCall,
} from './graph-store-catalog';
import { GdsGraphStoreCallSchema, type GdsGraphStoreCall } from './graph-store';
import { GdsAlgorithmsCallSchema, type GdsAlgorithmsCall } from './algorithms';
import { GdsFormEvalCallSchema, type GdsFormEvalCall } from './program';

export const GdsApplicationCallSchema = z.union([
  GdsGraphStoreCatalogCallSchema,
  GdsGraphStoreCallSchema,
  GdsAlgorithmsCallSchema,
  GdsFormEvalCallSchema,
  GdsFormGraphCallSchema,
  GdsCollectionsCallSchema,
]);

export type GdsApplicationCall =
  | GdsGraphStoreCatalogCall
  | GdsGraphStoreCall
  | GdsAlgorithmsCall
  | GdsFormEvalCall
  | z.infer<typeof GdsFormGraphCallSchema>
  | GdsCollectionsCall;

export function gdsApplicationOperationId(call: GdsApplicationCall): string {
  return `gds.${call.facade}.${call.op}`;
}
