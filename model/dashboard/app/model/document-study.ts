import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { z } from 'zod';
import { DocumentStudy } from '@data/schema/document-study';
import { readLesson } from './doctrine';

const root = join(process.cwd(), '../../gds');
export const lesson = readLesson(root, 'dataset/037-document-judgment.md');
export const fixture = 'collections/dataset/dataset_oculus/document-subsort.json';
export const documents = DocumentStudy.parse(JSON.parse(readFileSync(join(root, 'fixtures', fixture), 'utf8')));

const question = z.object({
  component: z.string().min(1), question: z.string().min(1), reading: z.string().min(1),
  example: z.string().regex(/^dataset_(bf|mf|lf)_[a-z0-9_]+$/),
});
const chapter = (name: string) => z.object({
  frame: z.literal(name), entries: z.tuple([question, question, question]),
});
export const chapters = z.tuple([chapter('BaseFrame'), chapter('MetaFrame'), chapter('LogicFrame')])
  .parse(JSON.parse(readFileSync(join(root, 'Doctrine/DATASET/analytics.json'), 'utf8')));
