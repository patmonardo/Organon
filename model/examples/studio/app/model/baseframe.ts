import type { PluginRequest } from '@sdk/sdsl/idea';
import { hol } from '../server/finite-image';
import { frameTransport } from '../server/frame-port';

export class BaseFrameModel {
  static load({ query }: PluginRequest) {
    const squares = query.study === 'squares' || (query.study === 'studies' && query.topic === 'squares');
    return { hol, squares, transport: frameTransport() };
  }
}

export type BaseFrameData = ReturnType<typeof BaseFrameModel.load>;
