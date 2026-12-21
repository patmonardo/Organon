// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import Search from './search';

const replace = vi.fn();
let params: URLSearchParams;

vi.mock('next/navigation', () => ({
  useRouter: () => ({ replace }),
  useSearchParams: () => params,
}));

beforeEach(() => {
  vi.useFakeTimers();
  params = new URLSearchParams('query=old&page=3&status=paid');
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  replace.mockClear();
});

const view = <Search placeholder="Search invoices…" label="Search invoices" />;

it('combines rapid edits, resets the page and retains other filters', () => {
  render(view);
  const input = screen.getByRole('searchbox', { name: 'Search invoices' });
  expect(document.activeElement).not.toBe(input);
  fireEvent.change(input, { target: { value: 'A' } });
  fireEvent.change(input, { target: { value: 'A&B' } });
  expect(replace).not.toHaveBeenCalled();
  act(() => vi.advanceTimersByTime(250));
  expect(replace.mock.calls).toEqual([['?query=A%26B&page=1&status=paid', { scroll: false }]]);
});

it('respects composition, submits on Enter and cancels pending input on clear', () => {
  render(view);
  const input = screen.getByRole('searchbox');
  fireEvent.compositionStart(input);
  fireEvent.change(input, { target: { value: '東' } });
  act(() => vi.advanceTimersByTime(300));
  expect(replace).not.toHaveBeenCalled();
  fireEvent.compositionEnd(input);
  fireEvent.submit(screen.getByRole('search'));
  expect(replace.mock.calls[0][0]).toContain(encodeURIComponent('東'));
  fireEvent.change(input, { target: { value: 'draft' } });
  fireEvent.click(screen.getByRole('button', { name: 'Clear search' }));
  act(() => vi.advanceTimersByTime(300));
  expect(replace).toHaveBeenCalledTimes(2);
  expect(replace.mock.calls[1][0]).toBe('?page=1&status=paid');
  expect(document.activeElement).toBe(input);
});

it('follows URL changes and cancels scheduled navigation on unmount', () => {
  const { rerender, unmount } = render(view);
  const input = screen.getByRole<HTMLInputElement>('searchbox');
  params = new URLSearchParams('query=history');
  rerender(<Search placeholder="Search invoices…" />);
  expect(input.value).toBe('history');
  fireEvent.change(input, { target: { value: 'abandoned' } });
  unmount();
  act(() => vi.advanceTimersByTime(300));
  expect(replace).not.toHaveBeenCalled();
});
