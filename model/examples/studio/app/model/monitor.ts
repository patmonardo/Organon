import type { PluginRequest } from '@sdk/sdsl/idea';
import { localHost } from '../server/monitor';

export class MonitorModel {
  static load({ host, query }: PluginRequest) {
    return { local: localHost(host), method: typeof query.method === 'string' ? query.method : undefined };
  }
}

export type MonitorData = ReturnType<typeof MonitorModel.load>;
