import { frameTransport } from '../server/frame-port';

export class GraphFrameModel {
  static load() {
    return { transport: frameTransport() };
  }
}

export type GraphFrameData = ReturnType<typeof GraphFrameModel.load>;
