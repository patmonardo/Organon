import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { type CatalogRow, BaseFrameCatalog, batchEvidence, RecordedReview, reviewMatches, SentenceStudy } from '@data/schema/doctrine';
import { BaseFrameStudies } from '@data/schema/baseframe';
import { readLesson } from './doctrine';
import { featureExercise, logicExercises } from './analytics-readings';

const root = join(process.cwd(), '../../gds');
export const catalog = BaseFrameCatalog.parse(JSON.parse(
  readFileSync(join(root, 'Doctrine/DATASET/baseframe.json'), 'utf8'),
));

type Entry = CatalogRow & {
  sourceIndex: number;
  source: string;
  lesson?: ReturnType<typeof readLesson>;
  fixture?: string;
  evidence?: string;
  batches?: ReturnType<typeof batchEvidence>;
};

export function doctrineCollection() {
  const entries = catalog.map<Entry>((row, sourceIndex) => {
    const source = readFileSync(join(root, 'examples.old', row.example + '.rs'), 'utf8');
    if (!row.exemplar) return { ...row, sourceIndex, source };
    const lesson = readLesson(root, 'dataset/' + row.exemplar);
    const fixture = 'collections/dataset/baseframe/' + row.example + '.json';
    const evidence = readFileSync(join(root, 'fixtures.old', fixture), 'utf8').trim();
    return { ...row, sourceIndex, source, lesson, fixture, evidence, batches: batchEvidence(row.example, JSON.parse(evidence)) };
  });
  const study = entries.find(row => row.example === 'dataset_bf_framing_curation');
  if (!study?.evidence) throw new Error('Missing BaseFrame curation recording.');
  const observation = entries.find(row => row.example === 'dataset_bf_path_gql_surprisal');
  if (!observation?.evidence) throw new Error('Missing Token and Lemma recording.');
  const { nodes, links, rows } = BaseFrameStudies.parse(JSON.parse(observation.evidence)).walks;
  const token = nodes.find(n => n.id === rows[0].token)!;
  const other = nodes.find(n => n.label === 'Token' && n !== token)!;
  const lemma = nodes.find(n => n.id === rows[0].lemma)!;
  const featured = {
    example: observation.example, question: observation.question, token, other, lemma, links,
    units: {
      Links: links.map(link => ({ id: link.id, token: link.source })),
      Tokens: [token, other].map(node => ({ id: node.id, token: node.id })),
    },
  };
  const recorded = RecordedReview.parse(JSON.parse(study.evidence));
  const scope = entries.find(row => row.example === 'dataset_bf_path_gql_scope');
  if (!scope?.evidence || scope.lesson?.queries.length !== 2 || !scope.lesson.queries[1].includes('WHERE EXISTS')) {
    throw new Error('Exemplar 036 requires the sentence recording and both GQL readings.');
  }
  const language = { example: scope.example, study: SentenceStudy.parse(JSON.parse(scope.evidence)) };
  return { entries, recorded, featured, language, featureExercise, logicExercises, current: reviewMatches(catalog, recorded) };
}

export type DoctrineCollection = ReturnType<typeof doctrineCollection>;
