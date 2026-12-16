import { z } from 'zod';

// These two identifiers also determine which files the server may read.
const example = z.string().regex(/^dataset_bf_[a-z0-9_]+$/);
export const BaseFrameCatalog = z.array(z.strictObject({
  example,
  topic: z.string().trim().min(1),
  question: z.string().trim().min(1),
  exemplar: z.string().regex(/^\d{3}-[a-z0-9-]+\.md$/).optional(),
})).min(1).refine(rows => new Set(rows.map(r => r.example)).size === rows.length,
  'Each BaseFrame example must have a single catalog entry.');

export type CatalogRow = z.infer<typeof BaseFrameCatalog>[number];

export const RecordedReview = z.object({
  examples: z.number().int().positive(),
  review: z.array(z.object({ example, sourceIndex: z.number().int().nonnegative() })),
});

// Editing the catalog must not silently relabel an old query result.
export function reviewMatches(rows: CatalogRow[], recording: z.infer<typeof RecordedReview>) {
  const pending = rows.flatMap((row, sourceIndex) => row.exemplar ? [] : [sourceIndex]);
  return recording.examples === rows.length && recording.review.length === pending.length &&
    recording.review.every(({ example, sourceIndex }, index) =>
      sourceIndex === pending[index] && example === rows[sourceIndex].example);
}

const batches = z.array(z.array(z.number().int()));
const partition = z.object({ defaultBatches: batches, plannedBatches: batches });
const filtered = z.object({
  sourceRows: z.number().int(), batchSize: z.number().int(),
  batches: z.array(z.array(z.tuple([z.number().int(), z.number()]))),
});

export function batchEvidence(name: string, record: unknown) {
  if (name === 'dataset_bf_streaming_procedure') {
    const run = partition.parse(record);
    return [
      { label: 'Default', counts: run.defaultBatches.map(rows => rows.length) },
      { label: 'Plan', counts: run.plannedBatches.map(rows => rows.length) },
    ];
  }
  if (name === 'dataset_bf_streaming_lazy') {
    const run = filtered.parse(record);
    return [
      { label: 'Input', counts: run.batches.map((_, i) => Math.min(run.batchSize, run.sourceRows - i * run.batchSize)) },
      { label: 'Filtered', counts: run.batches.map(rows => rows.length) },
    ];
  }
}
