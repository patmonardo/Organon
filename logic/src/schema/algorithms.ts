import { z } from 'zod';

import { GdsGraphNameSchema } from './common';
import { gdsApplicationBase } from './application';

/**
 * Algorithms facade.
 *
 * Mirrors the catalog-driven algorithms service
 * (gds/src/applications/algorithms/service.rs). `op` names a cataloged
 * algorithm, or is `list`, which returns every algorithm with its modes.
 * The algorithm's settings go in `config`; the kernel parses them with the
 * algorithm's own configuration (camelCase keys, one name per setting,
 * unknown keys refused), so they are not modelled here.
 */
export const GdsAlgorithmsFacadeSchema = z.literal('algorithms');
export type GdsAlgorithmsFacade = z.infer<typeof GdsAlgorithmsFacadeSchema>;

/**
 * Algorithm execution mode.
 * - stream: the algorithm's full result
 * - stats: the algorithm's result as statistics
 * - mutate: writes the result to the graph as a node property (`mutateProperty`)
 */
export const AlgorithmModeSchema = z.enum(['stream', 'stats', 'mutate']);
export type AlgorithmMode = z.infer<typeof AlgorithmModeSchema>;

export const GdsAlgorithmsCallSchema = gdsApplicationBase(
  GdsAlgorithmsFacadeSchema,
)
  .extend({
    op: z.string().min(1),
    mode: AlgorithmModeSchema.optional(),
    graphName: GdsGraphNameSchema.optional(),
    config: z.record(z.string(), z.unknown()).optional(),
  })
  .strict();
export type GdsAlgorithmsCall = z.infer<typeof GdsAlgorithmsCallSchema>;
