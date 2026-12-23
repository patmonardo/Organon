import type { PluginRequest } from '@sdk/sdsl/idea';
import { load as loadBaseFrame } from './baseframe';

export function load(request: PluginRequest) {
  const { studies, initial, showStudies, transport } = loadBaseFrame(request);
  const mode = request.query.study === 'relations' ? 'relations' : request.query.study === 'sets' ? 'sets' : showStudies ? 'studies' : 'workspace';
  return { initial, mode, transport, walks: studies.walks.rows, estimates: studies.surprisal.rows } as const;
}
