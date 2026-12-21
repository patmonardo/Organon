// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { SelectionRecording } from '@data/schema/dataframe';
import { selection } from '@model/dataframe';
import DataFrame from '../../(controller)/dataframe/page';
import { SelectionLesson } from './selection';

afterEach(cleanup);

const click = (name: string | RegExp) => fireEvent.click(screen.getByRole('button', { name }));
const metric = (label: string) => screen.getByText(label).nextElementSibling?.textContent;

it('tracks the missing batch through a change from filter to remove', () => {
  render(<DataFrame />);
  click(/Compare, filter/);
  expect(metric('Total rolls')).toBe('84');
  expect(metric('Mean per known batch')).toBe('21');
  click('mask null, row 6');
  expect(screen.getByText(/This batch leaves/)).toBeTruthy();
  click('Remove matches');
  expect(screen.getByText(/This batch stays/)).toBeTruthy();
  expect(metric('Rows')).toBe('2');
  expect(metric('Known counts')).toBe('1');
  expect(metric('Mean per known batch')).toBe('9');
  const result = within(screen.getByRole('table', { name: 'Selected batches' }));
  fireEvent.click(result.getByRole('button', { name: 'rolls 9, row 1' }));
  expect(screen.getByText(/9 ≥ 14 is false/)).toBeTruthy();
  expect(screen.getByText(/batches.remove/)).toBeTruthy();
});

it('handles empty results and all recorded comparisons when embedded separately', () => {
  render(<SelectionLesson data={selection} />);
  click('30 rolls');
  click('more than');
  expect(screen.getByText(/No batches match/)).toBeTruthy();
  expect(metric('Total rolls')).toBe('0');
  expect(metric('Mean per known batch')).toBe('—');
  click('exactly');
  expect(metric('Rows')).toBe('1');
  click('a count other than');
  expect(metric('Rows')).toBe('4');
  click('fewer than');
  expect(metric('Rows')).toBe('4');
  click('at most');
  expect(metric('Rows')).toBe('5');
  click('Remove matches');
  expect(metric('Rows')).toBe('1');
  expect(metric('Known counts')).toBe('0');
  expect(metric('Mean per known batch')).toBe('—');
});

it('rejects mismatched masks, reordered results and missing comparison cases', () => {
  const stale = structuredClone(selection);
  stale.cases[0].mask[5] = false;
  expect(SelectionRecording.safeParse(stale).success).toBe(false);
  const shuffled = structuredClone(selection);
  shuffled.cases[0].remove.included.reverse();
  expect(SelectionRecording.safeParse(shuffled).success).toBe(false);
  const duplicate = structuredClone(selection);
  duplicate.cases[0] = duplicate.cases[1];
  expect(SelectionRecording.safeParse(duplicate).success).toBe(false);
});
