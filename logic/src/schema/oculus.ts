import { z } from 'zod';

// Stable addresses from Dataset's core/idea.rs. A, U and M are positions
// within each Frame. The Kernel catalog supplies the actual Object tables.
export const Oculus = {
  a: { level: 'bf', name: 'BaseFrame', logic: { a: 'node', u: 'link', m: 'path' } },
  u: { level: 'mf', name: 'MetaFrame', logic: { a: 'model', u: 'feature', m: 'plan' } },
  m: { level: 'lf', name: 'LogicFrame', logic: { a: 'corpus', u: 'language', m: 'logic' } },
} as const;
export type FrameIdea = typeof Oculus[keyof typeof Oculus];

export function frameIdeaOf(component: string): FrameIdea | undefined {
  return Object.values(Oculus).find(idea =>
    Object.values(idea.logic).some(name => name === component));
}

export const ComponentMoments = ['concept', 'judgment', 'syllogism'] as const;
const positions = ['a', 'u', 'm'] as const;

// Derive the two intersecting lines from the existing Frame declarations.
// Only the Kernel supplies the local question and its Object tables.
export function componentCellOf(component: string) {
  for (const frame of positions) {
    const row = Oculus[frame].logic;
    for (const slot of positions) {
      if (row[slot] === component) {
        return {
          coordinate: (frame + slot).toUpperCase(),
          frameAxis: positions.map(f => Oculus[f].logic[slot]),
          componentAxis: positions.map(c => row[c]),
        };
      }
    }
  }
}

const name = z.string().min(1);
export const FrameComponentSchema = z.object({
  type: z.literal('component'), name,
  frame: z.enum([Oculus.a.name, Oculus.u.name, Oculus.m.name]),
  tables: z.array(z.object({
    name, optional: z.boolean(), open: z.boolean(),
    columns: z.array(z.tuple([name, name])),
  })),
  objectIndex: name.nullable(),
}).refine(row => {
  const idea = frameIdeaOf(row.name);
  return !idea || idea.name === row.frame;
}, { path: ['frame'], message: 'Component belongs to a different Oculus Frame' });
export type FrameComponent = z.infer<typeof FrameComponentSchema>;
