import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { type CatalogRow, BaseFrameCatalog, batchEvidence, RecordedReview, reviewMatches } from '@data/schema/doctrine';
import { readLesson } from './doctrine';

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
    const source = readFileSync(join(root, 'examples', row.example + '.rs'), 'utf8');
    if (!row.exemplar) return { ...row, sourceIndex, source };
    const lesson = readLesson(root, 'dataset/' + row.exemplar);
    const fixture = 'collections/dataset/baseframe/' + row.example + '.json';
    const evidence = readFileSync(join(root, 'fixtures', fixture), 'utf8').trim();
    return { ...row, sourceIndex, source, lesson, fixture, evidence, batches: batchEvidence(row.example, JSON.parse(evidence)) };
  });
  const study = entries.find(row => row.example === 'dataset_bf_framing_curation');
  if (!study?.evidence) throw new Error('Missing BaseFrame curation recording.');
  const recorded = RecordedReview.parse(JSON.parse(study.evidence));
  return { entries, recorded, current: reviewMatches(catalog, recorded) };
}

export type DoctrineCollection = ReturnType<typeof doctrineCollection>;
