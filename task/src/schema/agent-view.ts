import { z } from 'zod';
import { ClaimSchema, JustificationSchema, KnowledgeUnitSchema } from './knowledge';
import { EvidenceSchema, ProvenanceSchema } from './provenance';

const text = z.string().trim().min(1);
const evidence = z.array(EvidenceSchema.extend({
  id: text,
  description: text,
  dataRef: text,
})).min(1);

// The reviewer supplies the judgment. The runtime supplies the action and outcome.
const ConsequencesSchema = z.object({
  affected: text,
  consequence: text,
  proposedMethod: text.optional(),
});

export const AgentReviewSchema = ConsequencesSchema.extend({
  id: text,
  reviewerId: text,
  modelRef: text,
  statement: text,
  rationale: text,
  evidence,
}).strict();
export type AgentReview = z.input<typeof AgentReviewSchema>;

export const AgentViewSchema = KnowledgeUnitSchema.extend({
  id: text,
  claim: ClaimSchema.extend({
    statement: text,
    context: ConsequencesSchema.extend({
      goalId: text,
      contextId: text,
      correlationId: text.optional(),
      stepId: text.optional(),
      action: text,
      ok: z.boolean(),
    }),
  }),
  justification: JustificationSchema.extend({ rationale: text, modelRefs: z.array(text).min(1) }),
  provenance: ProvenanceSchema.extend({ origin: z.literal('reflective'), agentId: text, evidence }),
});
export type AgentView = z.infer<typeof AgentViewSchema>;
