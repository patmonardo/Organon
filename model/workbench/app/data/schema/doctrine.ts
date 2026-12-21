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
  sourceRows: z.number().int().positive(), batchSize: z.number().int().positive(),
  batches: z.array(z.array(z.tuple([z.number().int(), z.number()]))),
});

export type BatchSeries = {
  label: string;
  counts: number[];
  rows?: number[][];
  pairs?: [number, number][][];
};

export function batchEvidence(name: string, record: unknown): BatchSeries[] | undefined {
  if (name === 'dataset_bf_streaming_procedure') {
    const run = partition.parse(record);
    const ids = run.defaultBatches.flat();
    const planned = run.plannedBatches.flat();
    if (!ids.length || new Set(ids).size !== ids.length || ids.length !== planned.length || ids.some((id, i) => id !== planned[i])) {
      throw new Error('The two batch recordings must carry the same IDs in order.');
    }
    return [
      { label: 'Default', rows: run.defaultBatches, counts: run.defaultBatches.map(rows => rows.length) },
      { label: 'Plan', rows: run.plannedBatches, counts: run.plannedBatches.map(rows => rows.length) },
    ];
  }
  if (name === 'dataset_bf_streaming_lazy') {
    const run = filtered.parse(record);
    const input = run.batches.map((_, i) => Math.min(run.batchSize, run.sourceRows - i * run.batchSize));
    if (run.batches.length !== Math.ceil(run.sourceRows / run.batchSize) ||
        run.batches.some((batch, i) => batch.length > input[i])) {
      throw new Error('The filtered stream must preserve one result per input batch.');
    }
    return [
      { label: 'Input', counts: input },
      { label: 'Filtered', counts: run.batches.map(rows => rows.length), pairs: run.batches },
    ];
  }
}

// Exemplar 036 is a two-by-two experiment. Keep the sentence witness
// independent of the candidate selected through the shared subject.
const identity = z.string().min(1);
const action = z.object({ id: identity, text: identity, link: identity });
const sentence = z.object({
  id: identity, text: identity, subjectLink: identity, verbLink: identity, verbId: identity, verb: identity,
});
export const SentenceStudy = z.object({
  subject: z.object({ id: identity, text: identity, actions: z.tuple([action, action]) }),
  sentences: z.tuple([sentence, sentence]),
}).refine(({ subject, sentences }) => {
  const nodes = [subject.id, ...sentences.map(s => s.id), ...subject.actions.map(v => v.id)];
  const links = [...sentences.flatMap(s => [s.subjectLink, s.verbLink]), ...subject.actions.map(v => v.link)];
  return new Set(nodes).size === nodes.length && new Set(links).size === links.length &&
    sentences[0].verbId !== sentences[1].verbId &&
    sentences.every(s => subject.actions.some(v => v.id === s.verbId && v.text === s.verb));
}, 'Each sentence must have a distinct recorded verb among the two candidates.');
export type SentenceStudy = z.infer<typeof SentenceStudy>;

export function testVerb(study: SentenceStudy, sentenceId: string, verbId: string) {
  const sentence = study.sentences.find(s => s.id === sentenceId);
  const candidate = study.subject.actions.find(v => v.id === verbId);
  if (!sentence || !candidate) return;
  const { id, text } = study.subject;
  return { sentence, subject: { id, text }, candidate, attested: sentence.verbId === candidate.id };
}
