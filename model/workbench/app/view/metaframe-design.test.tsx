// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import MetaFrame from '../(controller)/metaframe/page';
import { studies } from '@model/baseframe';
import { countWalks, measureWords } from '@model/metaframe-design';

afterEach(cleanup);
const click = (name: string | RegExp) => fireEvent.click(screen.getByRole('button', { name }));
const returned = () => within(screen.getByRole('table', { name: 'Returned Node' }));

it('keeps the two witnesses of a Token and distinguishes a false Feature from a refused return', async () => {
  render(await MetaFrame({ searchParams: Promise.resolve({}) }));
  expect(returned().getByText('true')).toBeTruthy();
  click(/Returned Node row 1/);
  expect(screen.getByText(/Walk 2 leaves/)).toBeTruthy();
  click('Keep walks');
  expect(screen.queryByRole('table', { name: 'Returned Node' })).toBeNull();
  expect(screen.getByText(/The key t1 occurs 2 times/)).toBeTruthy();
  expect(screen.getByRole('button', { name: /Given Node row 2/ }).getAttribute('aria-pressed')).toBe('true');
  click('Ordered walk');
  expect(returned().getAllByText('false')).toHaveLength(2);
  click('≥ 1 walk');
  expect(returned().getAllByText('true')).toHaveLength(2);
  click('Token');
  click('Group by Token');
  expect(returned().getByText('2')).toBeTruthy();
  expect(countWalks(studies.walks.rows, { unit: 'token', minimum: 2, plan: 'group' }).output)
    .toEqual([{ key: 't1', sources: [0, 1], count: 2, supported: true }]);
});

it('checks the meaning of the measure independently of its Float64 storage', async () => {
  render(await MetaFrame({ searchParams: Promise.resolve({ study: 'surprisal' }) }));
  click('Given Node row 2, sing');
  expect(screen.getByText(/t2, t6/)).toBeTruthy();
  expect(returned().getByText('2')).toBeTruthy();
  click('As given');
  expect(screen.getByText(/Model requires surprisal/)).toBeTruthy();
  click('Read bits directly');
  expect(returned().getByText('2')).toBeTruthy();
  click('−log₂(x)');
  expect(screen.getByText(/already holds surprisal/)).toBeTruthy();
  click('Probability');
  click('Read p directly');
  expect(returned().getByText('0.25')).toBeTruthy();
  click('Reset');
  expect(screen.getByRole('button', { name: 'Surprisal' }).getAttribute('aria-pressed')).toBe('true');
  const { rows } = studies.surprisal;
  expect(measureWords(rows, { measure: 'bits', field: 'p', plan: 'log' }).output.map(r => r.value))
    .toEqual(rows.map(row => row.bits));
  click('Token and Lemma');
  expect(returned().getByText('t1')).toBeTruthy();
});
