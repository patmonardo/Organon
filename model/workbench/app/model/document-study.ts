import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { DocumentStudy } from '@data/schema/document-study';
import { readLesson } from './doctrine';
export { chapters } from './analytics-readings';

const root = join(process.cwd(), '../../gds');
export const lesson = readLesson(root, 'dataset/037-document-judgment.md');
export const fixture = 'collections/dataset/dataset_oculus/document-subsort.json';
export const documents = DocumentStudy.parse(JSON.parse(readFileSync(join(root, 'fixtures.old', fixture), 'utf8')));
