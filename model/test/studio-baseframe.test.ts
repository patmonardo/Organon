import { expect, it } from 'vitest';
import recording from '../../gds/fixtures/collections/dataset/baseframe/dataset_bf_path_gql_surprisal.json';
import { BaseFrameStudies, projectEstimate } from '../examples/studio/app/schema/baseframe';

it('retains the Tokens behind a projected BaseFrame estimate', () => {
  const { surprisal } = BaseFrameStudies.parse(recording);
  const sing = surprisal.rows.find(row => row.word === 'sing')!;
  expect(projectEstimate(sing)).toEqual({ word: 'sing', n: 2, p: 0.25, bits: 2 });
  expect(sing.ids).toEqual(['t2', 't6']);
  sing.ids.pop();
  expect(BaseFrameStudies.safeParse({ ...recording, surprisal }).success).toBe(false);
});

it('rejects a walk that reuses a Link or a plan that changes the result type', () => {
  const { walks } = BaseFrameStudies.parse(recording);
  const row = walks.rows[0];
  row.second = row.first;
  expect(BaseFrameStudies.safeParse({ ...recording, walks }).success).toBe(false);

  const stale = structuredClone(recording);
  stale.walks.plan.optimizedOps[0].fields[0].dtype = 'Int64';
  expect(BaseFrameStudies.safeParse(stale).success).toBe(false);
});
