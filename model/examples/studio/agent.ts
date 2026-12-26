import { z } from 'zod';
import type { Idea } from '../../src/sdsl/idea';
import { inspectorRead } from '../../src/sdsl/plugin-api';

export const agent = {
  kind: 'specialized',
  section: 'System',
  id: 'agent',
  controller: 'AgentController',
  name: 'Agent',
  route: '/agent',
} satisfies Idea['components'][number];

const evidence = z.object({
  verse: z.string(), study: z.enum(['Kārikā', 'Bhāṣya']), path: z.string(), start: z.int().positive(), end: z.int().positive(), excerpt: z.string(),
});
const claim = z.object({
  id: z.string(), type: z.literal('claim'), label: z.string(),
  metadata: z.object({
    verse: z.string(), workbook: z.string(), line: z.int().positive(), review: z.literal('review_pending'),
    subject: z.string(), predicate: z.string(), object: z.string(), modality: z.string(), evidence: z.array(evidence).min(1),
  }),
});

export const agentOperations = {
  claim: inspectorRead('Studio', 'Read one Kośa claim with its modality, Workbook location and cited passages.',
    z.strictObject({ id: z.string().regex(/^(dhatu|indriya|loka)-\d{3}-[\w-]+-c\d+$/) }),
    claim.nullable(), { id: 'indriya-253-moon-c2' }),
};
