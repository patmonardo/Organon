import type { PluginRequest } from '@sdk/sdsl/idea';
import { frameTransport } from './frame-port';
import { languageStudies } from '@/data/baseframe';

export function load({ query }: PluginRequest) {
  const studies = languageStudies(query);
  const mode = query.study === 'tokens' || query.study === 'suppliers'
    ? query.study : studies.showStudies ? 'studies' : 'workspace';
  return { ...studies, mode, transport: frameTransport() } as const;
}
