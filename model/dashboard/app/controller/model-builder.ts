'use server';

import { ModelBuilder, type ModelRequest } from '@model/model-builder';
import { localAnalysis } from './analytics';

export async function runModel(request: ModelRequest) {
  return localAnalysis(() => new ModelBuilder().execute(request));
}
