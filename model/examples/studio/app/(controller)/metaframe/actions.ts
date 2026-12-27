'use server';

import type { Operation } from '@/data/metaframe/maxima';
import type { Program } from '@sdk/sdsl/metaframe';
import { MetaFrameController } from '@/controller/metaframe';

export async function collect(program: Program) {
  return MetaFrameController.collect(program);
}

export async function frameComponents() {
  return MetaFrameController.frameComponents();
}

export async function maxima(source: string, formula: string, op: Operation) {
  return MetaFrameController.maxima(source, formula, op);
}
