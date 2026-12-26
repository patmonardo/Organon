import { z } from 'zod';
import type { Idea } from '../../src/sdsl/idea';
import { inspectorRead } from '../../src/sdsl/plugin-api';

export const logic = {
  kind: 'specialized', section: 'System', id: 'logic',
  controller: 'LogicController', name: 'Logic', route: '/logic',
} satisfies Idea['components'][number];

const id = z.string().regex(/^[a-z0-9-]+$/);
export const logicOperations = {
  inference: inspectorRead('Studio', 'Inspect a Hegel Part entry and optionally withdraw one claim to expose dependent references and uncited lines.',
    z.strictObject({ entry: id, without: id.optional() }),
    z.object({
      entry: id, retained: z.array(id), affected: z.array(z.string()), warrant: z.literal('unestablished'),
      uncited: z.array(z.object({ file: z.string(), start: z.int().positive(), end: z.int().positive() })),
    }).nullable(), { entry: 'syllo-ref-b-003', without: 'syllo-ref-b-003-c3' }),
};
