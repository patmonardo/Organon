import { frameTransport } from './frame-port';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { registry, requirements } from '@/data/pinakes';
import { recordedShell } from './catalog';

const hol = readFileSync(resolve(process.cwd(), '../../../gds/examples/dataset_bf_identity.ml'), 'utf8');

export function load({ query }: PluginRequest) {
  const topic = query.topic === 'methods' || query.topic === 'squares' ? query.topic : 'hubs';
  const directoryQuery = query.query === 'coverage' || query.query === 'registry' ||
    query.query === 'shared' || query.query === 'distinct' || query.query === 'counts' ? query.query : 'entries';
  const word = typeof query.word === 'string' ? query.word.trim().slice(0, 80) : '';
  return { hol, topic, corpusWord: query.view === 'corpus' ? word || 'Hegel' : undefined,
    bibframe: query.study === 'bibframe', showStudies: query.study === 'studies',
    directory: {
      active: query.study === 'directory',
      query: directoryQuery,
      path: typeof query.entry === 'string' ? query.entry : undefined,
      registry, requirements, catalog: recordedShell,
    } as const,
    transport: frameTransport() } as const;
}
