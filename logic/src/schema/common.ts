import { z } from 'zod';

/**
 * Shared GDS boundary primitives.
 *
 * Split out to avoid circular imports between application facades.
 */

export const GdsUserSchema = z.object({
	username: z.string().min(1),
	isAdmin: z.boolean().optional().default(false),
});
export type GdsUser = z.infer<typeof GdsUserSchema>;

export const GdsDatabaseIdSchema = z.string().min(1);
export type GdsDatabaseId = z.infer<typeof GdsDatabaseIdSchema>;

export const GdsGraphNameSchema = z.string().min(1);
export type GdsGraphName = z.infer<typeof GdsGraphNameSchema>;

// The operation is one field even when its owner and method are separated by a dot.
export const GdsApplicationAddressSchema = z.object({
  facade: z.string().regex(/^[a-z][a-z0-9_]*$/),
  op: z.string().min(1),
});
export type GdsApplicationAddress = z.infer<typeof GdsApplicationAddressSchema>;

export function gdsApplicationOperationId({ facade, op }: GdsApplicationAddress): string {
  return `gds.${facade}.${op}`;
}

/**
 * ApplicationForm (wire/program envelope marker)
 *
 * Optional discriminator to make it explicit that a request payload is a submitted
 * Application Form (client ENC → kernel DEC → execution).
 *
 * This is intentionally optional to keep the wire format permissive while the
 * protocol is still evolving.
 */
export const GdsApplicationFormKindSchema = z.literal('ApplicationForm');
export type GdsApplicationFormKind = z.infer<typeof GdsApplicationFormKindSchema>;

/**
 * Shared base shape for all GDS application calls.
 *
 * Rust expects `{ facade, op, ... }` payloads for TS-JSON routing.
 */
export function gdsApplicationBase<F extends z.ZodTypeAny>(facade: F) {
  return z.object({
    kind: GdsApplicationFormKindSchema.optional(),
    facade,
    user: GdsUserSchema,
    databaseId: GdsDatabaseIdSchema,
  });
}
