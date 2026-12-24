import { frameTransport } from './frame-port';
import type { PluginRequest } from '@sdk/sdsl/idea';
import type { Study } from '@/schema/baseframe';
import { lesson } from '@/data/baseframe';
import { registry, requirements } from '@/data/pinakes';
import { recordedShell } from './catalog';

export const { studies, notation } = lesson;

export function selection(study: unknown, row: unknown): { study: Study; index: number } | undefined {
  if (study !== 'walks' && study !== 'surprisal') return;
  if (typeof row !== 'string' || !/^\d+$/.test(row) || !studies[study].rows[Number(row)]) return;
  return { study, index: Number(row) };
}

export function load({ query }: PluginRequest) {
  const initial = selection(query.study ?? 'walks', query.row ?? '0') ?? { study: 'walks' as const, index: 0 };
  const directoryQuery = query.query === 'coverage' || query.query === 'registry' ||
    query.query === 'shared' || query.query === 'distinct' || query.query === 'counts' ? query.query : 'entries';
  return { ...lesson, initial, showStudies: query.study !== undefined || query.row !== undefined,
    directory: {
      active: query.study === 'directory',
      query: directoryQuery,
      path: typeof query.entry === 'string' ? query.entry : undefined,
      registry, requirements, catalog: recordedShell,
    } as const,
    transport: frameTransport() };
}
