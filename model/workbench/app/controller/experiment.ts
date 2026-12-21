'use server';

import { Experiment, type ExperimentRequest } from '@model/experiment';
import { localAnalysis } from './analytics';

export async function runExperiment(input: ExperimentRequest) {
  return localAnalysis(() => new Experiment().execute(input));
}
