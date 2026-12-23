import { z } from 'zod';
import type { Idea } from '../../src/sdsl/idea';
import { Program } from '../../src/sdsl/graphframe';
import { agentResult, inspectorRead } from '../../src/sdsl/plugin-api';
import { GqlReceiptSchema } from '../../src/sdsl/analytics-gql';
import { Measurement, SmlReceiptSchema } from '../../src/sdsl/analytics-sml';
import { FormPreviewSchema } from '../../src/sdsl/form-preview';
import { exampleGraph as graph } from './operation-graph';

export const analytics = {
  kind: 'specialized',
  section: 'Operations',
  id: 'analytics',
  controller: 'AnalyticsController',
  name: 'Analytics',
  route: '/analytics',
} satisfies Idea['components'][number];

export const Analysis = z.strictObject({
  graph: Program, query: z.string().trim().min(1).max(4096), unit: Measurement.optional(),
});
export type Analysis = z.infer<typeof Analysis>;
const example: Analysis = { graph, query: 'MATCH (a)-[e]->(b) RETURN e.kind', unit: 'both' };
export const analyticsOperations = {
  preview: inspectorRead('Kernel', 'Inspect the analytic plan for a GQL query and optional SML measurement.',
    Analysis, agentResult(FormPreviewSchema), example),
  query: inspectorRead('Kernel', 'Run MATCH and inspect the returned rows and any SML Feature judgments.',
    Analysis, agentResult(z.object({
      preview: FormPreviewSchema, jobId: z.string().min(1), receipt: GqlReceiptSchema,
      stage: SmlReceiptSchema.optional(),
    })), example),
};
