import { z } from 'zod';

import { gdsApplicationBase } from './common';
import { GraphFrameCommands } from './graphframe';

// Compatibility for callers using graph_store.put.
export const GdsGraphStoreFacadeSchema = z.literal('graph_store');
export type GdsGraphStoreFacade = z.infer<typeof GdsGraphStoreFacadeSchema>;

const GraphStoreBase = gdsApplicationBase(GdsGraphStoreFacadeSchema);

export const PutGraphStoreCallSchema = GraphStoreBase.extend({
  ...GraphFrameCommands.graphPut.shape,
  op: z.literal('put'),
});

export const GdsGraphStoreCallSchema = z.discriminatedUnion('op', [
  PutGraphStoreCallSchema,
]);
export type GdsGraphStoreCall = z.infer<typeof GdsGraphStoreCallSchema>;
