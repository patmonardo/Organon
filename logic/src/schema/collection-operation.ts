import { z } from 'zod';
import { gdsApplicationBase } from './common';

// Each direct operation owns its routing literal, request and response together.
export function collectionOperation<const Op extends string, P extends z.ZodType, R extends z.ZodType>(
  op: Op, program: P, result: R,
) {
  const call = gdsApplicationBase(z.literal('collections')).extend({ op: z.literal(op), program });
  return { call, result };
}
