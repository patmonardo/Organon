// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { NestedRecording } from '@data/schema/dataframe';
import { nested } from '@model/dataframe';
import DataFrame from '../../(controller)/dataframe/page';
import { NestedLesson } from './nested';

afterEach(cleanup);
const button = (name: string) => screen.getByRole('button', { name });
const click = (name: string) => fireEvent.click(button(name));

it('follows an order from the original list to all three named columns', () => {
  render(<DataFrame />);
  click('Price an order');
  expect(screen.getByText('$7')).toBeTruthy();
  click('items [seeded], row 2');
  click('Array');
  expect(button('counts [0, 1], row 2').getAttribute('aria-pressed')).toBe('true');
  click('Struct');
  expect(screen.getByText(/dot\(&prices\)/)).toBeTruthy();
  expect(button('receipt {plain: 0, seeded: 1, total: 3}, row 2').getAttribute('aria-pressed')).toBe('true');
  click('Unnest');
  expect(screen.getAllByRole('columnheader').map(h => h.textContent)).toEqual(['Order', 'plainu32', 'seededu32', 'totalu32']);
  click('total 4, row 3');
  expect(screen.getByText('$4')).toBeTruthy();
  click('List');
  expect(button('items [plain, plain], row 3').getAttribute('aria-pressed')).toBe('true');
});

it('keeps empty orders when embedded on another page', () => {
  render(<NestedLesson data={nested} />);
  click('items [], row 4');
  click('Array');
  expect(button('counts [0, 0], row 4').getAttribute('aria-pressed')).toBe('true');
  expect(screen.getByText('$0')).toBeTruthy();
  expect(screen.getByText(/two known counts/)).toBeTruthy();
});

it('rejects stale or transposed receipts', () => {
  const stale = structuredClone(nested);
  stale.rows[0].receipt.total++;
  expect(NestedRecording.safeParse(stale).success).toBe(false);
  const swapped = structuredClone(nested);
  swapped.rows[0].counts.reverse();
  expect(NestedRecording.safeParse(swapped).success).toBe(false);
});
