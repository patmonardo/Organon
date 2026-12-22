import type { PluginRequest } from '@sdk/sdsl/idea';
import { load as loadBaseFrame } from './baseframe';

// Only the recorded rows and their initial selection enter the browser study.
export function load(request: PluginRequest) {
  const { studies, initial } = loadBaseFrame(request);
  return { initial, walks: studies.walks.rows, estimates: studies.surprisal.rows };
}

export type MetaFrameModel = ReturnType<typeof load>;
