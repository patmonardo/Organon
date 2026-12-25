import type { PluginRequest } from '@sdk/sdsl/idea';
import { functionExample } from '@/data/metaframe';
import { languageStudies } from '@/data/baseframe';
import { frameTransport } from './frame-port';

export function load(request: PluginRequest) {
  const { studies, initial, showStudies } = languageStudies(request.query);
  const { study } = request.query;
  const mode = study === 'sml' || study === 'rsx' || study === 'relations' || study === 'sets' ? study : showStudies ? 'studies' : 'workspace';
  const exampleSource = study === 'rsx' && request.query.example === 'functions' ? functionExample() : undefined;
  const perspective = typeof request.query.perspective === 'string' ? request.query.perspective : undefined;
  return { initial, mode, perspective, exampleSource, transport: frameTransport(), walks: studies.walks.rows, estimates: studies.surprisal.rows } as const;
}
