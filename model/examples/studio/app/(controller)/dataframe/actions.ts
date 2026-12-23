'use server';

import type { Program } from '@sdk/sdsl/dataframe';
import { DataFrameController } from '@/controller/dataframe';

export async function collect(program: Program) {
  return DataFrameController.collect(program);
}
