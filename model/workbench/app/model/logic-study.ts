import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { CorpusStudy, LanguageStudy, LogicStudy } from '@data/schema/logic-study';
import { logicExercises } from './analytics-readings';
import { readLesson } from './doctrine';

const root = join(process.cwd(), '../../gds');

// Resolve files only through the Doctrine catalog. Both readers select the same recording.
export function logicStudy(component: string, select?: string | string[]) {
  const exercise = logicExercises.find(e => e.slug === component);
  if (!exercise || Array.isArray(select)) return;
  const fixture = 'collections/dataset/logicframe/' + exercise.example + '.json';
  const lesson = readLesson(root, 'dataset/' + exercise.exemplar);
  const recording = JSON.parse(readFileSync(join(root, 'fixtures.old', fixture), 'utf8'));
  const common = { exercise, fixture, lesson };

  if (component === 'corpus') {
    const study = CorpusStudy.parse(recording);
    const selected = select ?? 'original';
    if (selected !== 'original' && selected !== 'revised') return;
    const { annotation, annotations, documents } = study;
    return { ...common, selected, evidence: {
      kind: component, annotation, annotations, documents, pinned: study.original.guideline,
      verdict: study[selected],
    } } as const;
  }
  if (component === 'language') {
    const study = LanguageStudy.parse(recording);
    const selected = select ?? 'unassessed';
    const row = study.rows.find(r => r.text === selected);
    if (!row) return;
    return { ...common, selected, evidence: {
      kind: component, fingerprint: study.fingerprint, row,
      comparison: study.rows.map(({ id, text, decision }) => ({ id, text, decision })),
    } } as const;
  }
  if (component === 'logic') {
    const study = LogicStudy.parse(recording);
    const selected = select ?? 'all';
    if (selected !== 'all' && selected !== 'exists') return;
    const claim = study.claims[selected === 'all' ? 0 : 1];
    const decisive = study.rows.find(r => r.long === (selected === 'exists'))!;
    return { ...common, selected, evidence: {
      kind: component, claim, decisive, domain: study.rows,
    } } as const;
  }
}

export type Investigation = NonNullable<ReturnType<typeof logicStudy>>;
