import { frameTransport } from '../server/frame-port';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { recordings } from '@/data/dataframe';

export class DataFrameModel {
  static load({ query }: PluginRequest) {
    const example = query.example === 'before' || query.example === 'after' ? query.example : 'basic';
    return { ...recordings, transport: frameTransport(), example, initial: typeof query.lesson === 'string' ? query.lesson : '' } as const;
  }
}

export type DataFrameData = ReturnType<typeof DataFrameModel.load>;
