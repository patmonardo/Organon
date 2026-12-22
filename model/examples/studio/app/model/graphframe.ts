import type { PluginRequest } from '@sdk/sdsl/idea';
import type { Program } from '@sdk/sdsl/graphframe';
import { collectFrame, frameTransport } from './frame-action';

export function load(_request: PluginRequest) {
  return { transport: frameTransport(), collect };
}

export type GraphFrameModel = ReturnType<typeof load>;

export async function collect(program: Program) {
  'use server';
  return collectFrame(api => api.graphframe.collect(program));
}
