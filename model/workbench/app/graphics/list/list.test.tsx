// @vitest-environment jsdom
import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { DisplayListSchema, type DisplayList } from '@graphics/schema/list';
import { renderList } from './render';

afterEach(cleanup);

const list: DisplayList = {
  label: 'customers',
  items: Array.from({ length: 12 }, (_, index) => ({
    id: 'private-' + index,
    content: { name: 'Customer ' + (index + 1), id: 'hidden', nested: { value: 'hidden' } },
    relations: [{ label: 'Edit', href: '/customers/' + index + '/edit', relation: 'action' }],
  })),
  layout: { type: 'linear' },
  relations: [{ label: 'Add Customer', href: '/customers/create', relation: 'action' }],
};
const paged = { ...list, navigation: { search: true, pagination: true } };

describe('List', () => {
  it('renders the complete static list and both levels of links without pagination', () => {
    render(renderList(list));
    expect(screen.getAllByRole('link', { name: 'Edit' })).toHaveLength(12);
    expect(screen.getByRole('link', { name: 'Add Customer' }).getAttribute('href')).toBe('/customers/create');
    expect(screen.queryByRole('searchbox')).toBeNull();
    expect(screen.queryByRole('navigation')).toBeNull();
    expect(screen.queryByText(/hidden|object Object/)).toBeNull();
  });

  it('resets pagination on search, limits matching to visible data and clears empty results', () => {
    render(renderList(paged));
    const search = screen.getByRole('searchbox', { name: 'Search customers' });
    fireEvent.click(screen.getByRole('button', { name: 'Next page' }));
    expect(screen.getByRole('status').textContent).toBe('11–12 of 12');
    fireEvent.change(search, { target: { value: '  CUSTOMER 2 ' } });
    expect(screen.getByText('Customer 2')).toBeTruthy();
    expect(screen.queryByRole('navigation')).toBeNull();
    fireEvent.change(search, { target: { value: 'hidden' } });
    expect(screen.getByText('No items found')).toBeTruthy();
    fireEvent.click(screen.getByRole('button', { name: 'Clear' }));
    expect(document.activeElement).toBe(search);
    expect(screen.getByRole('status').textContent).toBe('1–10 of 12');
  });

  it('respects page size and clamps the page when data shrinks', () => {
    const small = { ...paged, navigation: { pagination: true, pageSize: 2 } };
    const { rerender } = render(renderList(small));
    fireEvent.click(screen.getByRole('button', { name: 'Next page' }));
    expect(screen.getByRole('status').textContent).toBe('3–4 of 12');
    rerender(renderList({ ...small, items: small.items.slice(0, 1) }));
    expect(screen.getByText('Customer 1')).toBeTruthy();
  });

  it('can search relation labels without limiting results to one page', () => {
    render(renderList({ ...list, navigation: { search: true } }));
    fireEvent.change(screen.getByRole('searchbox'), { target: { value: 'edit' } });
    expect(screen.getAllByRole('link', { name: 'Edit' })).toHaveLength(12);
  });

  it('groups relations under their parent and supports a grid', () => {
    const { rerender } = render(renderList({ ...list, layout: { type: 'hierarchical' } }));
    const first = screen.getByText('Customer 1').closest('li')!;
    expect(within(first).getByRole('link', { name: 'Edit' }).getAttribute('href')).toBe('/customers/0/edit');
    expect(within(first).getByRole('list').classList.contains('border-l-2')).toBe(true);
    rerender(renderList({ ...list, layout: { type: 'grid' } }));
    expect(screen.getByRole('list', { name: 'customers' }).classList.contains('grid')).toBe(true);
  });

  it('rejects ambiguous keys, invalid page sizes and malformed relations', () => {
    expect(DisplayListSchema.safeParse({ ...list, items: [list.items[0], list.items[0]] }).success).toBe(false);
    expect(DisplayListSchema.safeParse({ ...list, navigation: { pageSize: 0 } }).success).toBe(false);
    expect(DisplayListSchema.safeParse({ ...list, relations: [{ label: 'Missing' }] }).success).toBe(false);
  });
});
