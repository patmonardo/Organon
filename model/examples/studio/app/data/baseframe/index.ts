import type { PluginRequest } from '@sdk/sdsl/idea';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import recording from '@gds/fixtures/collections/dataset/baseframe/dataset_bf_path_gql_surprisal.json';
import { BaseFrameStudies, type Study } from '@/schema/baseframe';
import { observationNotation } from '@sdk/sdsl/baseframe/observation';

// The GQL notation explains the experiment. Only the recording supplies its plans and results.
const exemplar = readFileSync(join(process.cwd(),
  '../../../gds/Doctrine/EXEMPLARS/dataset/034-baseframe-gql.md'), 'utf8').replaceAll('\r\n', '\n');
const queries = Array.from(exemplar.matchAll(/^```gql\n([\s\S]*?)\n```$/gm), match => match[1]);
const principle = exemplar.match(/^## Principle\n+([\s\S]+?)\n\n/m)?.[1].replaceAll('**', '');
if (!principle) throw new Error('Missing Principle in Exemplar 034.');

const studies = BaseFrameStudies.parse(recording);
const notation = observationNotation(queries);
export const lesson = { studies, notation, principle };

export function selection(study: unknown, row: unknown): { study: Study; index: number } | undefined {
  if (study !== 'walks' && study !== 'surprisal') return;
  if (typeof row !== 'string' || !/^\d+$/.test(row) || !studies[study].rows[Number(row)]) return;
  return { study, index: Number(row) };
}

export function languageStudies(query: PluginRequest['query']) {
  const initial = selection(query.study ?? 'walks', query.row ?? '0') ?? { study: 'walks' as const, index: 0 };
  return { ...lesson, initial, showStudies: query.study !== undefined || query.row !== undefined };
}
