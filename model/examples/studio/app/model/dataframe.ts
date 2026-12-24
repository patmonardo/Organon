import { frameTransport } from './frame-port';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { recordings } from '@/data/dataframe';

export function load({ query }: PluginRequest) {
  const example = query.example === 'before' || query.example === 'after' ? query.example : 'basic';
  return { ...recordings, transport: frameTransport(), example, initial: typeof query.lesson === 'string' ? query.lesson : '' } as const;
}
