'use server';

import type { Program } from '@sdk/sdsl/graphframe';
import { GraphFrameController } from '@/controller/graphframe';

export async function collect(program: Program) {
  return GraphFrameController.collect(program);
}
