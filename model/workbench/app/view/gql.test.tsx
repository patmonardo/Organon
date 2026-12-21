// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { gqlLesson } from '@model/gql-lesson';
import { runGql } from '@controller/gql';
import { GqlBrowser } from './gql';

vi.mock('@controller/gql', () => ({ runGql: vi.fn() }));
afterEach(() => { cleanup(); vi.resetAllMocks(); });

it('keeps the recording readable offline without offering a job', () => {
  render(<GqlBrowser lesson={gqlLesson} />);
  expect(screen.getByText('Recorded example')).toBeTruthy();
  expect(screen.getByRole('heading', { name: 'Analytics GQL' })).toBeTruthy();
  expect(screen.getByText('shell.analytics.gql')).toBeTruthy();
  expect(screen.getByRole('link', { name: 'Analytics' }).getAttribute('href')).toBe('/analytics');
  expect(screen.getByText('5 matches', { exact: false })).toBeTruthy();
  expect(screen.queryByText('Preview query')).toBeNull();
  expect(screen.queryByText(/Inspect job/)).toBeNull();
  fireEvent.click(screen.getByText('Form IR'));
  fireEvent.click(screen.getByText('Agent context'));
  expect(screen.getByLabelText('Agent context').textContent).toContain('baseframe.gql.matches');
  expect(screen.getByLabelText('Agent context').textContent).toContain('shell.analytics.gql');
  expect(screen.getByText('Query admitted')).toBeTruthy();
  expect(runGql).not.toHaveBeenCalled();
});

it('requires a new preview after edits and links live evidence to its job', async () => {
  const action = vi.mocked(runGql);
  action.mockResolvedValue({ result: { preview: gqlLesson.preview } });
  render(<GqlBrowser lesson={gqlLesson} graphs={[]} />);
  expect(action).not.toHaveBeenCalled();
  const click = (name: string) => fireEvent.click(screen.getByRole('button', { name }));
  click('Preview query');
  await screen.findByText('Run query');
  click('Link types');
  expect(screen.queryByText('Run query')).toBeNull();
  expect(screen.getByRole('textbox').textContent).toContain('e.kind');
  click('Recipients');
  click('Preview query');
  await screen.findByText('Run query');
  action.mockResolvedValueOnce({ result: { ...gqlLesson, jobId: 'job-123' } });
  click('Run query');
  expect((await screen.findByRole('link', { name: /Inspect job/ })).getAttribute('href')).toBe('/jobs?job=job-123');
  expect(action.mock.calls.map(([r]) => r.action)).toEqual(['preview','preview','evaluate']);
  fireEvent.change(screen.getByRole('textbox'), { target: { value: 'bad query' } });
  expect(screen.queryByText(/Inspect job/)).toBeNull();
  action.mockResolvedValueOnce({ error: 'Invalid query' });
  click('Preview query');
  expect((await screen.findByRole('alert')).textContent).toBe('Invalid query');
});
