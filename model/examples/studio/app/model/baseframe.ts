import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import type { PluginRequest } from '@sdk/sdsl/idea';
import recording from '@gds/fixtures/collections/dataset/baseframe/dataset_bf_path_gql_surprisal.json';
import { BaseFrameStudies, type Study } from '@/schema/baseframe';

// The GQL notation explains the experiment. Only the recording supplies its plans and results.
const exemplar = readFileSync(join(process.cwd(),
  '../../../gds/Doctrine/EXEMPLARS/dataset/034-baseframe-gql.md'), 'utf8').replaceAll('\r\n', '\n');
const queries = Array.from(exemplar.matchAll(/^```gql\n([\s\S]*?)\n```$/gm), match => match[1]);
const principle = exemplar.match(/^## Principle\n+([\s\S]+?)\n\n/m)?.[1].replaceAll('**', '');
if (!principle || queries.length !== 2 || !queries[0].includes('HAS_LEMMA') || !queries[1].includes('count(t.word)')) {
  throw new Error('Expected the Token walk and unigram studies in Exemplar 034.');
}

export const studies = BaseFrameStudies.parse(recording);
export const notation = { walks: queries[0], surprisal: queries[1] };
const lesson = { studies, notation, principle };

export function selection(study: unknown, row: unknown): { study: Study; index: number } | undefined {
  if (study !== 'walks' && study !== 'surprisal') return;
  if (typeof row !== 'string' || !/^\d+$/.test(row) || !studies[study].rows[Number(row)]) return;
  return { study, index: Number(row) };
}

export function load({ query }: PluginRequest) {
  const initial = selection(query.study ?? 'walks', query.row ?? '0') ?? { study: 'walks' as const, index: 0 };
  return { ...lesson, initial, showStudies: query.study !== undefined || query.row !== undefined,
    collect, transport: process.env.ORGANON_APP_TOKEN ? 'Application Server' : 'tsjson_cli' };
}

export type BaseFrameModel = ReturnType<typeof load>;

export async function collect(program: import('@sdk/sdsl/baseframe').Program) {
  'use server';
  const { cookies, headers } = await import('next/headers');
  const { activeMonitor, sessionCookie } = await import('./monitor');
  const { studioApi } = await import('./plugin-api');
  const host = (await headers()).get('host');
  const monitor = activeMonitor((await cookies()).get(sessionCookie)?.value);
  try {
    return await studioApi({ host, monitor }).baseframe.collect(program);
  } catch (error) {
    return { ok: false as const, error: { message: error instanceof Error ? error.message : 'Collection failed' } };
  }
}
