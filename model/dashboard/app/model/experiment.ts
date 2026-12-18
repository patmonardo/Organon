import { isDeepStrictEqual } from 'node:util';
import { z } from 'zod';
import { featureForm } from '@organon/model/sdsl/analytics-sml';
import { RecognitionStudy, RecognitionReceipt, draftMatrix, rules, type RecognitionReview } from '@organon/model/sdsl/recognition';
import { AnalyticsForm } from './analytics-form';

const request = z.strictObject({ study: RecognitionStudy, action: z.enum(['preview', 'evaluate']) });
export type ExperimentRequest = z.infer<typeof request>;

function checkDesign(study: RecognitionStudy, review?: RecognitionReview) {
  const draft = draftMatrix(study);
  if (!review || !isDeepStrictEqual(study, review.study) ||
      review.trials.length !== draft.length ||
      review.trials.some(({ settings, admitted }, i) => !admitted.includes('correct') ||
        rules.some(r => settings[r] !== draft[i].settings[r]))) {
    throw new Error('The Kernel did not prepare the requested design.');
  }
}

// Check identity and completeness across the wire. Only Plan judges the claim.
function checkRun(review: RecognitionReview, receipt: RecognitionReceipt) {
  const { study, trials } = review;
  const { observations, effects, comparisons, factor, publishedTrial } = receipt.experiment;
  const ids = new Set(study.tokens.map(t => t.token));
  const pairs = new Set(comparisons.map(p => JSON.stringify([p.token, p.from, p.to])));
  const responses = observations.map(rows => new Map(rows.map(row => [row.token, row.correct])));
  if (!isDeepStrictEqual(study, receipt.experiment.study) || factor !== study.test ||
      publishedTrial !== trials.length - 1 || receipt.rowCount !== ids.size ||
      receipt.facts.admitted !== trials[publishedTrial].admitted.length ||
      observations.length !== trials.length || observations.some((rows, i) => rows.length !== ids.size ||
        responses[i].size !== ids.size || rows.some(r => !ids.has(r.token))) ||
      effects.length !== trials.length - 1 ||
      new Set(effects.map(e => [...e.factors].sort().join())).size !== effects.length ||
      effects.some(e => new Set(e.factors).size !== e.factors.length || e.factors.some(f => study.rules[f] !== 'vary')) ||
      pairs.size !== comparisons.length || pairs.size !== ids.size * trials.length / 2 ||
      comparisons.some(({ token, from, to, changed }) => !ids.has(token) || !trials[from] || !trials[to] ||
        changed !== (responses[from].get(token) !== responses[to].get(token)) ||
        trials[from].settings[factor] || !trials[to].settings[factor] ||
        rules.some(r => r !== factor && trials[from].settings[r] !== trials[to].settings[r]))) {
    throw new Error('The evidence does not match the reviewed trials and token IDs.');
  }
  return receipt;
}

export class Experiment extends AnalyticsForm {
  async execute(input: unknown) {
    const { study, action } = request.parse(input);
    const { preview, jobId, outputs } = await this.submit({ study: 'model' }, action,
      (name, op) => featureForm(name, { kind: 'recognition', study }, op),
      prepared => checkDesign(study, prepared.task?.modelReview?.experiment));
    const review = preview.task!.modelReview!.experiment!;
    const receipt = outputs ? checkRun(review, RecognitionReceipt.parse(outputs[0].rows)) : undefined;
    return { preview, review, jobId, receipt };
  }
}

export type ExperimentEvidence = Awaited<ReturnType<Experiment['execute']>>;
