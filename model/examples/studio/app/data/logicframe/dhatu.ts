import { z } from 'zod';

// The study owns the normalized token order. The grammar consumes that same buffer.
export const draftSchema = z.strictObject({
  tokens: z.string().trim().min(1).max(2048).refine(s => s.split(/\s+/).length <= 64),
  grammar: z.string().trim().min(1).max(16000),
  theories: z.string().trim().min(1).max(8000),
  valuation: z.string().trim().min(1).max(4000),
  goal: z.string().trim().min(1).max(512),
});
export type Draft = z.infer<typeof draftSchema>;

export const sharedWitness = 'exists x.(RaisedFrom(x,world,samsara_mire) & BowedTo(speaker,x))';
export const buddhaWitness = sharedWitness.slice(0, -1) + ' & IsBuddha(x))';

export function readDhatu(source: string) {
  const text = source.replaceAll('\r', '');
  function block(kind: string, section = text) {
    const blocks = section.split('```' + kind + '\n');
    if (blocks.length !== 2 || !blocks[1].includes('\n```')) throw new Error('Missing or ambiguous ' + kind);
    return blocks[1].split('\n```')[0].trim();
  }
  const grammar = block('nltk-fcfg');
  const tokens = grammar.match(/^# tokens: (.+)$/m)?.[1];
  const verse = block('text', text.split('## 3. Lexical Analysis')[0]);
  if (!tokens || tokens !== text.match(/^# tokens: (.+)$/m)?.[1]) throw new Error('Inconsistent tokens');
  const draft = draftSchema.parse({
    tokens, grammar: grammar.replace(/^# tokens: .+\n/m, ''),
    theories: block('nltk-fol'), valuation: block('nltk-valuation'), goal: sharedWitness,
  });
  const lexicon = text.split('## 3. Lexical Analysis')[1].split('## 4. Grammar')[0]
    .split('\n').filter(line => line.startsWith('| ')).slice(1).map(line => {
      const [, word, morphology, gloss] = line.split('|').map(s => s.trim().replaceAll('*', ''));
      return { word, morphology, gloss };
    });
  return { verse, lexicon, translation: text.match(/### Literal Translation\s+> (.+)/)?.[1], draft };
}

const result = z.object({
  spans: z.array(z.object({ label: z.string(), start: z.number(), end: z.number() })),
  sem: z.string(), verseMatches: z.boolean(), proved: z.boolean(), trace: z.string(),
  goalTrue: z.boolean(), semTrue: z.boolean(),
  checks: z.array(z.object({ name: z.string(), truth: z.boolean(), expected: z.boolean() })),
});
export const replySchema = z.discriminatedUnion('ok', [
  z.object({ ok: z.literal(true), result }),
  z.object({ ok: z.literal(false), error: z.string() }),
]);
export type Reply = z.infer<typeof replySchema>;

export const grammarSchema = draftSchema.pick({ tokens: true, grammar: true });
export type GrammarInput = z.infer<typeof grammarSchema>;
const node = z.object({
  label: z.string(), depth: z.int().nonnegative(), start: z.int().nonnegative(), end: z.int().nonnegative(),
  features: z.record(z.string(), z.string()), sem: z.string().nullable(),
});
export const treeSchema = z.discriminatedUnion('ok', [
  z.object({ ok: z.literal(true), result: z.object({ nodes: z.array(node).min(1), edges: z.int() }) }),
  z.object({ ok: z.literal(false), error: z.string() }),
]);
export type Branch = z.infer<typeof node>;
export type Reading = z.infer<typeof treeSchema>;
