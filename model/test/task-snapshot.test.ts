import { expect, it } from 'vitest';
import { ComponentPlanSchema, componentLimit } from '../src/sdsl/task-snapshot';

const train = { index: 1, component: 'node_classification.train', mode: 'train', intension: 'synthetic', requires: [] };
const predict = { index: 0, component: 'node_classification.predict', mode: 'stream', intension: 'synthetic', requires: [1] };
const plan = { version: 1, componentCount: 2, components: [train, predict] };

it('validates dependencies by declaration identity in execution order', () => {
  expect(ComponentPlanSchema.parse(plan)).toEqual(plan);
  for (const components of [
    [predict, train], [train, train], [train], [train, { ...predict, requires: [1, 1] }],
  ]) {
    expect(ComponentPlanSchema.safeParse({ ...plan, components }).success).toBe(false);
  }
});

it('accepts a count alone only for plans above the display limit', () => {
  const large = { ...plan, componentCount: componentLimit + 1, components: null };
  expect(ComponentPlanSchema.parse(large)).toEqual(large);
  expect(ComponentPlanSchema.safeParse({ ...plan, components: null }).success).toBe(false);
});
