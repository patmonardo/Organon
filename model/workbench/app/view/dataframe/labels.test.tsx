// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { LabelRecording } from '@data/schema/dataframe';
import { labels } from '@model/dataframe';
import DataFrame from '../../(controller)/dataframe/page';
import { LabelLesson } from './labels';

afterEach(cleanup);
const click = (name: string) => fireEvent.click(screen.getByRole('button', { name }));

it('shows why similar-looking labels merge only after normalization', () => {
  render(<DataFrame />);
  click('Clean & count labels');
  expect(screen.getByText('4 groups')).toBeTruthy();
  expect(screen.getByText('U+0301')).toBeTruthy();
  expect(screen.getByText('5 Unicode characters · 6 UTF-8 bytes')).toBeTruthy();
  click('Normalize');
  expect(screen.getByText('3 groups')).toBeTruthy();
  expect(screen.queryByText('U+0301')).toBeNull();
  expect(screen.getByText('U+00E9')).toBeTruthy();
  expect(screen.getByText('4 Unicode characters · 5 UTF-8 bytes')).toBeTruthy();
  expect(screen.getByText(/normalize\(UnicodeForm::NFC\)/)).toBeTruthy();
  const counts = within(screen.getByRole('group', { name: 'Label counts' }));
  fireEvent.click(counts.getByRole('button', { name: /“café” 4 chars 2/ }));
  expect(screen.getByText(/Batch 4 ·/)).toBeTruthy();
});

it('can be embedded separately and keeps the selected batch through each step', () => {
  render(<LabelLesson data={labels} />);
  click('As entered');
  click('chars 5, row 1');
  expect(screen.getAllByText('U+0020')).toHaveLength(2);
  click('Trim spaces');
  expect(screen.queryByText('U+0020')).toBeNull();
  expect(screen.getByText('6 groups')).toBeTruthy();
  click('Lowercase');
  expect(screen.getByText('4 groups')).toBeTruthy();
  click('label null, row 6');
  click('Normalize');
  expect(screen.getByText(/length is unknown/)).toBeTruthy();
});

it('rejects incorrect label counts and UTF-8 measurements', () => {
  const stale = structuredClone(labels);
  stale.lower.groups[0].batches++;
  expect(LabelRecording.safeParse(stale).success).toBe(false);
  const bad = structuredClone(labels);
  bad.raw.rows[4].bytes = 5;
  expect(LabelRecording.safeParse(bad).success).toBe(false);
});
