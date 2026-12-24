import { frameTransport } from './frame-port';
import type { PluginRequest } from '@sdk/sdsl/idea';
import type { Study } from '@/schema/baseframe';
import { lesson } from '@/data/baseframe';

export const { studies, notation } = lesson;

export function selection(study: unknown, row: unknown): { study: Study; index: number } | undefined {
  if (study !== 'walks' && study !== 'surprisal') return;
  if (typeof row !== 'string' || !/^\d+$/.test(row) || !studies[study].rows[Number(row)]) return;
  return { study, index: Number(row) };
}

export function load({ query }: PluginRequest) {
  const initial = selection(query.study ?? 'walks', query.row ?? '0') ?? { study: 'walks' as const, index: 0 };
  return { ...lesson, initial, showStudies: query.study !== undefined || query.row !== undefined,
    transport: frameTransport() };
}
