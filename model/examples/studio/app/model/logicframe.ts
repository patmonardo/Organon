import type { PluginRequest } from '@sdk/sdsl/idea';
import { frameTransport } from './frame-port';
import { languageStudies } from '@/data/baseframe';

export function load({ query }: PluginRequest) {
  return { ...languageStudies(query), transport: frameTransport() };
}
