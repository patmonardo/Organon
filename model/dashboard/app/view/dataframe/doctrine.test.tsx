// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import DataFrame from '../../(controller)/dataframe/page';
import { DoctrineRecordings } from '@data/schema/dataframe';
import { studies } from '@model/dataframe';

afterEach(cleanup);

it('opens each recorded study and follows a run mean back to an event', () => {
  render(<DataFrame />);
  const click = (name: string) => fireEvent.click(screen.getByRole('button', { name }));
  for (const [lesson, view] of [
    ['042 · Types', 'Catalog'], ['043 · Clock', 'Missing or rejected'],
    ['044 · Predicates', 'Accept either'], ['045 · Scope', 'Run judgments'], ['046 · Windows', 'Window'],
  ]) {
    click(lesson);
    click(view);
    expect(screen.getByRole('button', { name: view }).getAttribute('aria-pressed')).toBe('true');
  }
  click('run_mean 12, row 1');
  expect(screen.getByText('Row 1 · run_mean = 12')).toBeTruthy();
});

it('rejects a mean attached to the wrong run', () => {
  const stale = structuredClone(studies);
  stale.windows.window_rows[0].run_mean++;
  expect(DoctrineRecordings.safeParse(stale).success).toBe(false);
});
