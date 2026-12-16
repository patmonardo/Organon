import { expect, it } from 'vitest';
import { formOperator, ShellComponentSchema } from '../src/sdsl/shell-component';

it.each([
  ['bfs', 'algorithm', null, 'algo', 'algo.bfs'],
  ['node_classification.predict', 'pipeline', 'synthetic', 'shell.node_classification', 'shell.node_classification.predict'],
  ['analytics.gql', 'pipeline', 'analytic', 'shell.analytics', 'shell.analytics.gql'],
])('qualifies %s without changing the Component name', (name, kind, intension, namespace, operator) => {
  const row = { name, kind, intension, modes: ['stream'] };
  expect(ShellComponentSchema.parse(row)).toEqual({ ...row, namespace, operator });
});

it('rejects qualified inputs, wrong families and empty segments in the published registry', () => {
  for (const name of ['shell.analytics.gql', 'analytics.', 'analytics..gql', 'oculus.gql', 'node_regression.predict']) {
    expect(ShellComponentSchema.safeParse({ name, kind: 'pipeline', intension: 'analytic', modes: ['stream'] }).success).toBe(false);
  }
  expect(() => formOperator('algorithm', 'algo.bfs')).toThrow();
  expect(() => formOperator('pipeline', 'bfs')).toThrow();
});
