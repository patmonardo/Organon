import { z } from 'zod';
import {
  RootShapeReferenceSchema, RootProvenanceSchema, RootPrincipleStageSchema, RootLawStageSchema,
} from '@organon/logic/dist/schema/root-shapes.js';

export const SdslShapeKindSchema = z.enum(['container', 'contained']);
export type SdslShapeKind = z.infer<typeof SdslShapeKindSchema>;

export const SdslModelShapeSchema = z.object({
  id: z.string(),
  language: z.literal('sdsl').default('sdsl'),
  dialect: z.string(),
  kind: SdslShapeKindSchema,
  payload: z.record(z.string(), z.unknown()).default({}),
  mapsTo: RootShapeReferenceSchema,
  provenance: RootProvenanceSchema,
});
export type SdslModelShape = z.infer<typeof SdslModelShapeSchema>;

export const SdslMorphicRestrictionSchema = z.object({
  requiredKeys: z.array(z.string()).default([]),
  forbiddenKeys: z.array(z.string()).default([]),
  stageCompatibility: z.array(
    z.object({
      sdslKind: SdslShapeKindSchema,
      gdslStage: z.union([RootPrincipleStageSchema, RootLawStageSchema]),
    }),
  ),
});
export type SdslMorphicRestriction = z.infer<
  typeof SdslMorphicRestrictionSchema
>;

export const SdslGdslIsomorphicClaimSchema = z
  .object({
    id: z.string(),
    sdslShape: SdslModelShapeSchema,
    gdslShapeRef: RootShapeReferenceSchema,
    restriction: SdslMorphicRestrictionSchema,
    correspondence: z.record(z.string(), z.string()).default({}),
    notes: z.string().optional(),
  })
  .superRefine((value, ctx) => {
    if (value.sdslShape.mapsTo.id !== value.gdslShapeRef.id) {
      ctx.addIssue({
        code: 'custom',
        message: 'sdslShape.mapsTo.id must equal gdslShapeRef.id',
        path: ['sdslShape', 'mapsTo', 'id'],
      });
    }

    if (value.sdslShape.mapsTo.stage !== value.gdslShapeRef.stage) {
      ctx.addIssue({
        code: 'custom',
        message: 'sdslShape.mapsTo.stage must equal gdslShapeRef.stage',
        path: ['sdslShape', 'mapsTo', 'stage'],
      });
    }

    const payloadKeys = Object.keys(value.sdslShape.payload);

    for (const key of value.restriction.requiredKeys) {
      if (!payloadKeys.includes(key)) {
        ctx.addIssue({
          code: 'custom',
          message: `Missing required SDSL key: ${key}`,
          path: ['sdslShape', 'payload', key],
        });
      }
    }

    for (const forbidden of value.restriction.forbiddenKeys) {
      if (payloadKeys.includes(forbidden)) {
        ctx.addIssue({
          code: 'custom',
          message: `Forbidden SDSL key present: ${forbidden}`,
          path: ['sdslShape', 'payload', forbidden],
        });
      }
    }

    const stageAllowed = value.restriction.stageCompatibility.some(
      (rule) =>
        rule.sdslKind === value.sdslShape.kind &&
        rule.gdslStage === value.gdslShapeRef.stage,
    );

    if (!stageAllowed) {
      ctx.addIssue({
        code: 'custom',
        message: 'SDSL kind is not compatible with referenced GDSL stage',
        path: ['restriction', 'stageCompatibility'],
      });
    }
  });
export type SdslGdslIsomorphicClaim = z.infer<
  typeof SdslGdslIsomorphicClaimSchema
>;
