import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { FeatureStudy } from '@data/schema/feature-study';
import { featureExercise as exercise } from './analytics-readings';
import { readLesson } from './doctrine';

const root = join(process.cwd(), '../../gds');
export { exercise };
export const lesson = readLesson(root, 'dataset/038-feature-dependencies.md');
export const fixture = 'collections/dataset/metaframe/' + exercise.example + '.json';
export const study = FeatureStudy.parse(JSON.parse(readFileSync(join(root, 'fixtures.old', fixture), 'utf8')));

// Use authored positions as stable node IDs. Only the recorded topology is
// projected into GraphStore. MetaFrame derives its own DAG from the proposals.
export const featureGraph = {
  name: 'doctrine-038-features',
  labels: study.authored,
  nodeCount: study.authored.length,
  relationshipCount: study.links.length,
  snapshot: {
    nodes: study.authored.map((_, id) => id),
    relationships: study.links.map(({ provider, feature }) => ({
      type: 'PROVIDES', source: study.authored.indexOf(provider), target: study.authored.indexOf(feature),
    })),
  },
};
