'use server';

import { SmlModel, type SmlRequest } from '@model/sml';
import { localAnalysis } from './analytics';

export async function runSml(request: SmlRequest) {
  return localAnalysis(() => new SmlModel().execute(request));
}
