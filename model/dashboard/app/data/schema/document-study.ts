import { z } from 'zod';

const text = z.string().min(1);
const document = z.object({ id: text, text: z.enum(['dog', 'cat']), source: text });
const judgment = z.object({
  model: text, stage_end: text, data_type: z.literal('bool'),
});
const run = z.object({
  predicate: text, some: z.boolean(), all: z.boolean(),
  premise: judgment.extend({
    feature: text, values: z.record(text, z.enum(['true', 'false'])),
  }),
  conclusion: judgment.extend({
    feature: z.literal('is_mammal'), values: z.record(text, z.literal('true').nullable()),
    inference: z.object({
      attribute: z.literal('text'), specific: text, general: z.literal('mammal'),
      premise_id: text, premise_fingerprint: text, taxonomy_fingerprint: text,
    }),
  }),
  refusal: z.object({ feature: z.literal('is_bird'), reason: z.literal('inappropriate'), ground: text }),
});

export const premises = ['dog', 'cat'] as const;
export type Premise = typeof premises[number];

// These checks belong to this experiment. A second recording must change the
// premise while preserving the domain and the taxonomy of the first.
export const DocumentStudy = z.object({
  plan: text, documents: z.array(document).length(3), runs: z.object({ dog: run, cat: run }),
}).refine(({ documents, runs }) => {
  const dogs = documents.filter(d => d.text === 'dog');
  if (new Set(documents.map(d => d.id)).size !== 3 || dogs.length !== 2 ||
      dogs[0].source !== dogs[1].source || new Set(documents.map(d => d.source)).size !== 2) return false;
  return premises.every(sort => {
    const { premise, conclusion, predicate, some, all } = runs[sort];
    const rule = conclusion.inference;
    return rule.specific === sort && predicate.toLowerCase() === sort &&
      premise.feature === 'is_' + sort && premise.model === conclusion.model &&
      premise.stage_end === conclusion.stage_end && premise.model === runs.dog.premise.model &&
      rule.taxonomy_fingerprint === runs.dog.conclusion.inference.taxonomy_fingerprint &&
      [premise, conclusion].every(j => Object.keys(j.values).length === documents.length) &&
      some === documents.some(d => d.text === sort) && all === documents.every(d => d.text === sort) &&
      documents.every(d => premise.values[d.id] === String(d.text === sort) &&
        conclusion.values[d.id] === (d.text === sort ? 'true' : null));
  });
}, 'Document identities, Feature values, rule and conclusions must agree across both fits.');
export type DocumentStudy = z.infer<typeof DocumentStudy>;

export function documentReading(study: DocumentStudy, sort: Premise, id: string) {
  const document = study.documents.find(d => d.id === id);
  if (!document) return;
  const { premise, conclusion, refusal, predicate, some, all } = study.runs[sort];
  return {
    document,
    model: premise.model, plan: study.plan, stage: premise.stage_end,
    feature: premise.feature, value: premise.values[id] === 'true', refusal,
    rule: conclusion.inference, result: conclusion.values[id] === null ? null : true,
    predicate, some, all,
  };
}
