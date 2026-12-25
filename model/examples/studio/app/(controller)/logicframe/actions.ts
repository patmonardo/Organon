'use server';

import type { Program } from '@sdk/sdsl/logicframe';
import { LogicFrameController } from '@/controller/logicframe';

export async function collect(program: Program) {
  return LogicFrameController.collect(program);
}

export async function askSupplier(question: string, execute: boolean) {
  return LogicFrameController.askSupplier(question, execute);
}
