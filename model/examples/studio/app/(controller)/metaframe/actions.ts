'use server';

import type { Program } from '@sdk/sdsl/metaframe';
import { MetaFrameController } from '@/controller/metaframe';

export async function collect(program: Program) {
  return MetaFrameController.collect(program);
}
