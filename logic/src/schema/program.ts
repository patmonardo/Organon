import { z } from 'zod';
import { FormSpecificationsSchema } from './form-trace';

import {
  GdsApplicationFormKindSchema,
  GdsDatabaseIdSchema,
  GdsGraphNameSchema,
  GdsUserSchema,
} from './common';

/**
 * Program (Absolute Form / kernel surface)
 *
 * This is the TS-first contract for the Rust kernel FormProcessor.
 *
 * NOTE: This package defines the *shape* of the boundary only.
 * Execution is via a KernelPort adapter (e.g. TS-JSON/NAPI) in higher layers.
 */

export const GdsFormEvalFacadeSchema = z.literal('form_eval');
export type GdsFormEvalFacade = z.infer<typeof GdsFormEvalFacadeSchema>;

/**
 * Morph (Active Ground) schema
 *
 * The kernel executes `morph.patterns` (string operator chain).
 *
 * `morph.steps` is optional planning metadata that higher layers can use.
 */
export const GdslFormOpSchema = z.string().min(1);
export type GdslFormOp = z.infer<typeof GdslFormOpSchema>;

export const GdslMorphStepSchema = z.discriminatedUnion('kind', [
  // Non-discursive kernel Form ISA operator (must correspond to a kernel operator name).
  z
    .object({
      kind: z.literal('form'),
      op: GdslFormOpSchema,
      params: z.record(z.string(), z.unknown()).optional(),
    })
    .catchall(z.unknown()),

  // Discursive placeholders (kept structural; higher layers may interpret).
  z
    .object({
      kind: z.literal('judge'),
      moment: z
        .enum(['existence', 'reflection', 'necessity', 'concept'])
        .optional(),
    })
    .catchall(z.unknown()),

  z
    .object({
      kind: z.literal('syllogize'),
    })
    .catchall(z.unknown()),
]);
export type GdslMorphStep = z.infer<typeof GdslMorphStepSchema>;

export const GdslMorphSchema = z
  .object({
    /** Executable kernel operator chain. */
    patterns: z.array(GdslFormOpSchema).min(1),
    /** Optional structured plan. */
    steps: z.array(GdslMorphStepSchema).optional(),
  })
  .catchall(z.unknown());
export type GdslMorph = z.infer<typeof GdslMorphSchema>;

// PureForm appears as Shape, Context and Morph. The wire representation
// permits the Kernel to supply empty Shape and Context defaults.
export const PureFormSchema = z
  .object({
    /**
     * Optional structural metadata about the program.
     *
     * This mirrors the kernel's `Shape` envelope. The kernel may ignore it today,
     * but it is part of the contract for schema-first expansion.
     *
     * Dialectical convention (semantic mapping; not enforced by the boundary):
     * - `shape`   → Essence
     * - `context` → Determination of Essence / Reflection
     * - `morph`   → Ground as **Active Ground** (operator chain)
     */
    shape: z
      .object({
        required_fields: z.array(z.string()).optional(),
        optional_fields: z.array(z.string()).optional(),
        type_constraints: z.record(z.string(), z.string()).optional(),
        validation_rules: z.record(z.string(), z.string()).optional(),
      })
      .catchall(z.unknown())
      .optional(),

    /**
     * Optional execution-context metadata.
     * Mirrors the kernel's `Context` envelope.
     */
    context: z
      .object({
        dependencies: z.array(z.string()).optional(),
        execution_order: z.array(z.string()).optional(),
        runtime_strategy: z.string().optional(),
        conditions: z.array(z.string()).optional(),
      })
      .catchall(z.unknown())
      .optional(),

    // NOTE: kernel executes `morph.patterns`; `morph.steps` is optional planning metadata.
    morph: GdslMorphSchema,
  });
export type PureForm = z.infer<typeof PureFormSchema>;

// The Kernel identifies the governing SDSL by declaration position. A
// listed SDSL has no authority until the GDSL selects it through form.logic.
export const LogicBindingSchema = z.object({
  name: z.string().min(1),
  version: z.string().nullable(),
  sourceFeature: z.object({ origin: z.literal('sdsl'), index: z.number().int().nonnegative() }),
});
export function matchesLogicBinding(
  target: string, sdsl: { name: string; version?: string | null }[] | undefined,
  binding: z.output<typeof LogicBindingSchema> | null | undefined,
) {
  const declaration = binding && sdsl?.[binding.sourceFeature.index];
  return !!declaration && declaration.name === target && binding.name === target &&
    binding.version === (declaration.version ?? null) && sdsl?.filter(s => s.name === target).length === 1;
}

const specification = z.looseObject({
  name: z.string().min(1),
  version: z.string().nullable().optional(),
  attributes: z.record(z.string(), z.string()).optional(),
});
const application = z.looseObject({
  name: z.string().optional(),
  domain: z.string().optional(),
  features: z.array(z.string()).optional(),
  patterns: z.array(GdslFormOpSchema).optional(),
  specifications: FormSpecificationsSchema.optional(),
});

// Keep the flat TSJSON spelling consumed by the Rust Program gateway.
export const GdsFormProgramSchema = PureFormSchema.extend({
  gdsl: specification.optional(),
  sdsl: z.array(specification).optional(),
  applicationForms: z.array(application).optional(),
  selectedForms: z.array(z.string()).optional(),
}).catchall(z.unknown());
export type GdsFormProgram = z.infer<typeof GdsFormProgramSchema>;

const scope = z.looseObject({
  kind: GdsApplicationFormKindSchema.optional(),
  facade: GdsFormEvalFacadeSchema,
  user: GdsUserSchema,
  databaseId: GdsDatabaseIdSchema,
});
const programCall = scope.extend({
  program: GdsFormProgramSchema,
  outputGraphName: GdsGraphNameSchema.optional(),
  artifacts: z.record(z.string(), z.unknown()).optional(),
  serviceId: z.string().min(1).optional(),
});

// The operations of handle_form_eval in gds/src/applications/services/form_dispatch.rs.
export const GdsFormOperations = {
  catalog: scope.extend({ op: z.literal('catalog') }),
  savedCatalog: scope.extend({ op: z.literal('savedCatalog') }),
  saveCatalog: scope.extend({ op: z.literal('saveCatalog') }),
  preview: programCall.extend({ op: z.literal('preview'), graphName: GdsGraphNameSchema.optional() }),
  evaluate: programCall.extend({ op: z.literal('evaluate'), graphName: GdsGraphNameSchema }),
} as const;

export const GdsFormEvalCallSchema = z.discriminatedUnion('op', [
  GdsFormOperations.catalog, GdsFormOperations.savedCatalog, GdsFormOperations.saveCatalog,
  GdsFormOperations.preview, GdsFormOperations.evaluate,
]);
export type GdsFormEvalCall = z.infer<typeof GdsFormEvalCallSchema>;

export function isGdsFormEvalCall(input: unknown): input is GdsFormEvalCall {
  return GdsFormEvalCallSchema.safeParse(input).success;
}

/**
 * TS-JSON response `data` for `form_eval.evaluate`.
 *
 * Mirrors: `gds/src/applications/services/tsjson_napi.rs` (handle_form_eval → "evaluate").
 */
export const GdsFormEvalEvaluateDataSchema = z
  .object({
    graphName: GdsGraphNameSchema,
    outputGraphName: GdsGraphNameSchema.nullable().optional(),
    persistedOutputGraph: z.boolean().optional(),
    operator: z.string().min(1),
    execution_time_ms: z.number().nonnegative().optional(),
    nodeCount: z.number().int().nonnegative().optional(),
    relationshipCount: z.number().int().nonnegative().optional(),
    proof: z.unknown(),
  })
  .catchall(z.unknown());
export type GdsFormEvalEvaluateData = z.infer<
  typeof GdsFormEvalEvaluateDataSchema
>;
