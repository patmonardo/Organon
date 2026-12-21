import { z } from "zod";

// =============================================================================
// CORE TYPES (Mirroring GDS fact_store.rs)
// =============================================================================

/**
 * Appearance - A raw mark
 *
 * The most primitive datum - something appeared.
 * No interpretation yet, just registration of a mark.
 */
export const AppearanceSchema = z.object({
  id: z.string(),
  groundHint: z.string().optional(),
  rawBlob: z.unknown(),
  recordedAtMs: z.number(),
  recordedBy: z.string().optional(),
});
export type Appearance = z.infer<typeof AppearanceSchema>;

/**
 * Fact - A dyadic structure
 *
 * Ground-Predicate-Value: what something IS.
 * Facts are the basic units of the FactStore.
 */
export const FactSchema = z.object({
  id: z.string(),
  ground: z.string(),
  predicate: z.string(),
  value: z.unknown(),
  originAppearance: z.string().optional(),
  createdAtMs: z.number(),
});
export type Fact = z.infer<typeof FactSchema>;

/**
 * Assertion - A triadic act
 *
 * A fact inhering in an interpretive act.
 * Who asserted it, with what confidence, in what context?
 */
export const AssertionSchema = z.object({
  id: z.string(),
  factId: z.string(),
  issuer: z.string(),
  context: z.string().optional(),
  confidence: z.number().min(0).max(1).optional(),
  tags: z.array(z.string()).default(() => []),
  provenanceBlob: z.unknown().optional(),
  validFromMs: z.number().optional(),
  validToMs: z.number().optional(),
  createdAtMs: z.number(),
});
export type Assertion = z.infer<typeof AssertionSchema>;
