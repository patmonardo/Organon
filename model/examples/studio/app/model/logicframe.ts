import type { PluginRequest } from '@sdk/sdsl/idea';
import type { Program } from '@sdk/sdsl/logicframe';
import { collectFrame, frameTransport } from './frame-action';

export function load(_request: PluginRequest) {
  return { transport: frameTransport(), collect };
}

export type LogicFrameModel = ReturnType<typeof load>;

export async function collect(program: Program) {
  'use server';
  return collectFrame(api => api.logicframe.collect(program));
}
