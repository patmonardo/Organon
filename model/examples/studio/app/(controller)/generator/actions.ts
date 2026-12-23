'use server';

import { GeneratorController } from '@/controller/generator';

export async function inspect(operation: string, text: string, execute: boolean) {
  return GeneratorController.inspect(operation, text, execute);
}
