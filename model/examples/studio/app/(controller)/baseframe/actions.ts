'use server';

import type { Program } from '@sdk/sdsl/baseframe';
import { BaseFrameController } from '@/controller/baseframe';

export async function collect(program: Program) {
  return BaseFrameController.collect(program);
}
