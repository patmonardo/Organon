import { collectionOperation } from './collection-operation';
import { z } from 'zod';
import { FrameComponentSchema, Oculus } from './oculus';

export const Idea = Oculus.m;

// Oculus declarations describe stored Object tables independently of the
// documents, predicate and claims accepted by the inline collector.
export const Component = FrameComponentSchema.safeExtend({
  frame: z.literal(Idea.name),
  name: z.enum([Idea.logic.a, Idea.logic.u, Idea.logic.m]),
});
export type Component = z.infer<typeof Component>;

// The first interpretation has one unary predicate over document IDs.
export const Formula = z.enum(['all x.Long(x)', 'exists x.Long(x)']);
export const Program = z.strictObject({
  documents: z.array(z.string().max(4096)).min(1).max(256),
  threshold: z.int().min(0).max(4096),
  formulas: z.array(Formula).min(1).max(2),
});
export type Program = z.infer<typeof Program>;

export const Result = z.strictObject({
  rows: z.array(z.strictObject({
    id: z.string(), text: z.string(), length: z.int().nonnegative(), long: z.boolean(),
  })),
  claims: z.array(z.strictObject({ formula: Formula, truth: z.boolean() })),
});
export type Result = z.infer<typeof Result>;

// Direct Language operations use standalone values, independent of saved corpora.
export const Tokenize = z.strictObject({ text: z.string().max(4096) });
export const Tokens = z.strictObject({
  tokens: z.array(z.strictObject({
    text: z.string().min(1), start: z.int().nonnegative(), end: z.int().positive(),
  })).max(4096),
});
export const Parse = z.strictObject({
  grammar: z.string().min(1).max(8192).refine(s => new TextEncoder().encode(s).length <= 8192),
  tokens: z.array(z.string().min(1).max(128)).min(1).max(64),
});
export const Readings = z.strictObject({
  readings: z.array(z.strictObject({
    features: z.record(z.string(), z.union([z.string(), z.int(), z.boolean()])),
    tree: z.string().min(1),
  })).max(32),
});

// The position of each document is its identity, even for identical texts.
// Each row packs (term index, start byte, end byte) triples in reading order.
export const IndexDocuments = z.strictObject({
  documents: z.array(z.string().max(4096)).min(1).max(25000),
}).refine(({ documents }) => documents.reduce((n, text) => n + text.length, 0) <= 1_500_000);
export const WordIndex = z.strictObject({
  terms: z.array(z.string().min(1)).max(250000),
  positions: z.array(z.array(z.int().nonnegative()).max(12288)).max(25000),
});

export const Collect = collectionOperation('logicframe.collect', Program, Result);
export const Language = {
  tokenize: collectionOperation('language.tokenize', Tokenize, Tokens),
  parse: collectionOperation('language.parse', Parse, Readings),
};
export const Corpus = {
  wordIndex: collectionOperation('corpus.wordIndex', IndexDocuments, WordIndex),
};
