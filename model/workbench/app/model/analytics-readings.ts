import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { z } from 'zod';

const root = join(process.cwd(), '../../gds');
const question = z.object({
  href: z.string().regex(/^\/doctrine\/(logicframe\/)?[a-z-]+$/).optional(),
  exemplar: z.string().regex(/^\d{3}-[a-z-]+\.md$/).optional(),
  component: z.string().min(1), question: z.string().min(1), reading: z.string().min(1),
  example: z.string().regex(/^dataset_(bf|mf|lf)_[a-z0-9_]+$/),
});
const chapter = (name: string) => z.object({
  frame: z.literal(name), entries: z.tuple([question, question, question]),
});
export const chapters = z.tuple([chapter('BaseFrame'), chapter('MetaFrame'), chapter('LogicFrame')])
  .parse(JSON.parse(readFileSync(join(root, 'Doctrine/DATASET/analytics.json'), 'utf8')));

const feature = chapters[1].entries.find(entry => entry.component === 'Feature');
if (!feature?.href) throw new Error('The Feature exercise requires a Doctrine page.');
export const featureExercise = { ...feature, href: feature.href };

export const logicExercises = chapters[2].entries.map(entry => {
  const slug = entry.component.toLowerCase();
  if (!entry.exemplar || entry.href !== '/doctrine/logicframe/' + slug || !entry.example.startsWith('dataset_lf_')) {
    throw new Error('Incomplete LogicFrame reading for ' + entry.component);
  }
  return { ...entry, slug, href: entry.href, exemplar: entry.exemplar };
});
