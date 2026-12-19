// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { ArithmeticRecording } from '@data/schema/dataframe';
import { arithmetic } from '@model/dataframe';
import DataFrame from '../../(controller)/dataframe/page';

afterEach(cleanup);

const click = (name: string | RegExp) => fireEvent.click(screen.getByRole('button', { name }));
const table = (name: string) => within(screen.getByRole('table', { name }));

it('keeps the selected day and column through quotient, remainder and division', () => {
  render(<DataFrame />);
  expect(screen.getByText('Mon · 14 // 4 = 3')).toBeTruthy();
  fireEvent.click(table('Rolls baked').getByRole('button', { name: 'seeded 17, row 2' }));
  expect(screen.getByText('Tue · 17 // 2 = 8')).toBeTruthy();
  click('Leftovers');
  expect(screen.getByText('Tue · 17 % 2 = 1')).toBeTruthy();
  click('Divide');
  expect(screen.getByText('Tue · 17 ÷ 2 = 8.5')).toBeTruthy();
  click(/^Two tables/);
  expect(screen.getByText('Tue · 17 ÷ 4 = 4.25')).toBeTruthy();
  expect(screen.getByText(/rolls.div_df/)).toBeTruthy();
  fireEvent.click(table('Bags').getByRole('button', { name: 'seeded null, row 3' }));
  expect(screen.getByText(/count is missing/)).toBeTruthy();
  click(/^One column/);
  expect(screen.getByText('Wed · 30 ÷ 5 = 6')).toBeTruthy();
  expect(table('Bags').getAllByRole('button')).toHaveLength(3);
});

it('applies a scalar everywhere and allows selecting the operand', () => {
  render(<DataFrame />);
  click(/^One number/);
  click('Add');
  expect(screen.getByText('Mon · 14 + 4 = 18')).toBeTruthy();
  click('Subtract');
  expect(screen.getByText('Mon · 14 − 4 = 10')).toBeTruthy();
  click('Multiply');
  expect(screen.getByText('Mon · 14 × 4 = 56')).toBeTruthy();
  click(/^One per day/);
  fireEvent.click(table('Batches').getByRole('button', { name: 'daily 2, row 2' }));
  expect(screen.getByText('Tue · 23 × 2 = 46')).toBeTruthy();
  expect(screen.getByRole('link', { name: /See tables/ }).getAttribute('href')).toBe('/baseframe');
});

it('rejects a malformed recording or one that fabricates a missing result', () => {
  const stale = structuredClone(arithmetic);
  stale.results.add.paired[1].values[2] = 0;
  expect(ArithmeticRecording.safeParse(stale).success).toBe(false);
  const short = structuredClone(arithmetic);
  short.sizes[0].values.pop();
  expect(ArithmeticRecording.safeParse(short).success).toBe(false);
});
