import { frameTransport } from './frame-port';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { recordings } from '@/data/dataframe';

export function load({ query }: PluginRequest) {
  return { ...recordings, transport: frameTransport(), initial: typeof query.lesson === 'string' ? query.lesson : '' };
}
