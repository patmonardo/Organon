import { expect, it } from 'vitest';
import recording from '../../gds/fixtures/collections/dataset/baseframe/dataset_bf_path_gql_surprisal.json';
import { BaseFrameStudies } from '../examples/studio/app/schema/baseframe';
import { countWalks, measureWords } from '../examples/studio/app/model/metaframe-design';

const { walks, surprisal } = BaseFrameStudies.parse(recording);

it('keeps both witnesses of a Token and distinguishes false Features from refused returns', () => {
  const rows = walks.rows;
  const grouped = countWalks(rows, { unit: 'token', minimum: 2, plan: 'group' });
  expect(grouped.output).toEqual([{ key: 't1', count: 2, sources: [0, 1], supported: true }]);

  const duplicate = countWalks(rows, { unit: 'token', minimum: 2, plan: 'keep' });
  expect(duplicate.refusal).toContain('one row per key');
  expect(duplicate.output).toEqual([]);

  const separate = countWalks(rows, { unit: 'walk', minimum: 2, plan: 'keep' });
  expect(separate.refusal).toBeNull();
  expect(separate.output.map(row => row.supported)).toEqual([false, false]);
  expect(separate.output.map(row => row.sources)).toEqual([[0], [1]]);
  expect(rows).toEqual(recording.walks.rows);
});

it('accepts only a Plan that returns the requested measure', () => {
  const rows = surprisal.rows;
  const computed = measureWords(rows, { measure: 'bits', field: 'p', plan: 'log' });
  const direct = measureWords(rows, { measure: 'bits', field: 'bits', plan: 'read' });
  expect(computed).toEqual(direct);
  expect(computed.output[1]).toEqual({ key: 'sing', sources: [1], value: 2 });
  expect(measureWords(rows, { measure: 'p', field: 'p', plan: 'read' }).output[1].value).toBe(0.25);

  for (const design of [
    { measure: 'bits', field: 'p', plan: 'read' },
    { measure: 'p', field: 'bits', plan: 'read' },
    { measure: 'p', field: 'p', plan: 'log' },
    { measure: 'bits', field: 'bits', plan: 'log' },
    { measure: 'p', field: 'bits', plan: 'log' },
  ] as const) {
    const result = measureWords(rows, design);
    expect(result.refusal).toBeTruthy();
    expect(result.output).toEqual([]);
  }
  expect(rows).toEqual(recording.surprisal.rows);
});
