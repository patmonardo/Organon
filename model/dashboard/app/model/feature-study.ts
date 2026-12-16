import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { FeatureStudy } from '@data/schema/feature-study';
import { featureExercise as exercise } from './analytics-readings';
import { readLesson } from './doctrine';

const root = join(process.cwd(), '../../gds');
export { exercise };
export const lesson = readLesson(root, 'dataset/038-feature-dependencies.md');
export const fixture = 'collections/dataset/metaframe/' + exercise.example + '.json';
export const study = FeatureStudy.parse(JSON.parse(readFileSync(join(root, 'fixtures', fixture), 'utf8')));
