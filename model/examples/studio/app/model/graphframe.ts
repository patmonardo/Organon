import type { PluginRequest } from '@sdk/sdsl/idea';
import { frameTransport } from './frame-port';

export function load(_request: PluginRequest) {
  return { transport: frameTransport() };
}
