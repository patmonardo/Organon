'use server';

import type { StudioApi } from '../../api.generated';
import { AlgorithmsController } from '@/controller/algorithms';

export async function pageRank(input: Parameters<StudioApi['algorithms']['pageRank']>[0]) {
  return AlgorithmsController.pageRank(input);
}

export async function degreeCentrality(input: Parameters<StudioApi['algorithms']['degreeCentrality']>[0]) {
  return AlgorithmsController.degreeCentrality(input);
}

export async function wcc(input: Parameters<StudioApi['algorithms']['wcc']>[0]) {
  return AlgorithmsController.wcc(input);
}
