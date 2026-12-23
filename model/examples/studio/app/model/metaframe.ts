import type { PluginRequest } from '@sdk/sdsl/idea';
import { load as loadBaseFrame } from './baseframe';

// Only the recorded rows and their initial selection enter the browser study.
export function load(request: PluginRequest) {
  const { studies, initial, showStudies, transport } = loadBaseFrame(request);
  return { initial, showStudies, transport, walks: studies.walks.rows, estimates: studies.surprisal.rows };
}
