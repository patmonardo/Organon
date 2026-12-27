import { frameTransport } from '../server/frame-port';
import type { PluginRequest } from '@sdk/sdsl/idea';

export class DataFrameModel {
  static load({ query }: PluginRequest) {
    const example = query.example === 'before' || query.example === 'after' ? query.example : 'basic';
    return { transport: frameTransport(), example } as const;
  }
}

export type DataFrameData = ReturnType<typeof DataFrameModel.load>;
