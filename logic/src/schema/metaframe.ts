import { collectionOperation } from './collection-operation';
import { z } from 'zod';
import { Expression, Program as DataFrame, Result as Table, name } from './dataframe';
import { FrameComponentSchema, Oculus } from './oculus';

export const Idea = Oculus.u;
// The Form catalog describes the Object tables of a stage. Its entries carry
// column declarations only. A trained model resource has a different type.
export const Component = FrameComponentSchema.safeExtend({
  frame: z.literal(Idea.name),
  name: z.enum([Idea.logic.a, Idea.logic.u, Idea.logic.m]),
});
export type Component = z.infer<typeof Component>;

// Inline inputs accepted by metaframe.collect. The Kernel materializes
// these without requiring an Oculus folder or a saved stage.
export const Pos = z.enum(['noun', 'verb']);
export type Pos = z.infer<typeof Pos>;
export const Tagger = z.strictObject({ id: name, pos: Pos });
export const ModelInput = z.union([Tagger, z.strictObject({ id: name })]);
export type ModelInput = z.infer<typeof ModelInput>;
export const SetOperation = z.enum(['intersection', 'union', 'difference', 'symmetric']);
export type SetOperation = z.infer<typeof SetOperation>;
export const FeatureInput = z.strictObject({
  name,
  expr: z.union([
    z.strictObject({ len_chars: name }),
    z.strictObject({ set_op: SetOperation, left: name, right: name }),
    Expression.omit({ alias: true }),
  ]),
  pos: Pos.optional(),
});
export type FeatureInput = z.infer<typeof FeatureInput>;
export const PlanInput = z.strictObject({
  select_where: name.optional(),
  image: z.strictObject({
    input: name, output: name, relation: z.literal(true).optional(),
    predicates: z.array(name).min(1).max(16),
  }).optional(),
  project: z.array(name).min(1).max(32),
});
export type PlanInput = z.infer<typeof PlanInput>;

export const Program = z.strictObject({
  columns: DataFrame.shape.columns,
  model: ModelInput,
  features: z.array(FeatureInput).min(1).max(16),
  plan: PlanInput,
});
export type Program = z.infer<typeof Program>;

export const Result = z.strictObject({
  table: Table,
  images: z.array(z.strictObject({
    predicate: name,
    values: z.array(z.string().max(256)).max(1000),
    preimage: z.array(z.string().max(256)).max(1000),
  })).min(1).max(16).optional(),
  admitted: z.array(name).max(16),
  refused: z.array(z.strictObject({
    feature: name, reason: z.string().min(1), ground: z.string(),
  })).max(16),
});
export type Result = z.infer<typeof Result>;

export const Collect = collectionOperation('metaframe.collect', Program, Result);
