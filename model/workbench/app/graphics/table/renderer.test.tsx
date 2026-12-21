// @vitest-environment jsdom
import { afterEach, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { CustomerInputSchema } from '@data/schema/customer';
import { AvatarImage } from '@graphics/image/avatar';
import { CustomerImage } from '@graphics/image/customer';
import { CustomerTable } from './customer';
import { TableRenderer } from './renderer';

vi.mock('next/navigation', () => ({
  useRouter: () => ({ replace: vi.fn() }),
  usePathname: () => '/customers',
  useSearchParams: () => new URLSearchParams('query=amy&page=5'),
}));

afterEach(cleanup);

const row = {
  id: '1', name: 'Amy Burns', email: 'amy@example.org', imageUrl: '/customers/amy-burns.png',
  createdAt: new Date(), updatedAt: new Date(),
};

it('renders named columns, row actions and page links that retain the query', () => {
  const table = new CustomerTable([row]);
  table.setState({ totalPages: 12 });
  render(<TableRenderer table={table} shape={table.getTableShape()} data={[row]} />);
  expect(screen.getByRole('heading', { name: 'Customers' })).toBeTruthy();
  expect(screen.getByRole('table', { name: 'Customers' })).toBeTruthy();
  expect(screen.getByRole('columnheader', { name: 'Name' }).getAttribute('scope')).toBe('col');
  expect(screen.getByText(row.email)).toBeTruthy();
  expect(screen.getByRole('searchbox', { name: 'Search customers' })).toBeTruthy();
  for (const [label, href] of [
    ['Add Customer', '/customers/create'], ['Edit', '/customers/1/edit'], ['Delete', '/customers/1/delete'],
    ['Previous page', '/customers?query=amy&page=4'], ['Next page', '/customers?query=amy&page=6'],
  ]) expect(screen.getByRole('link', { name: label }).getAttribute('href')).toBe(href);
  expect(screen.getByText('5').getAttribute('aria-current')).toBe('page');
});

it('honors disabled search and omits single-page navigation', () => {
  const table = new CustomerTable([], { overrideLayout: { searchable: false } });
  render(<TableRenderer table={table} shape={table.getTableShape()} data={[]} />);
  expect(screen.queryByRole('searchbox')).toBeNull();
  expect(screen.queryByRole('navigation')).toBeNull();
  expect(screen.getByRole('status').textContent).toBe('No customers to display.');
});

it('uses the input schema’s local image policy and substitutes initials on a failed load', () => {
  expect(new AvatarImage({ src: row.imageUrl }).render().data?.size.width).toBe(40);
  expect(new CustomerImage({ src: row.imageUrl }).render().data?.size.width).toBe(100);
  expect(CustomerImage.thumbnail(null)).toBeNull();
  const imageUrl = 'https://example.org/other.png';
  expect(CustomerInputSchema.safeParse({ ...row, imageUrl }).success).toBe(false);
  expect(CustomerImage.thumbnail(imageUrl)).toBeNull();
  const table = new CustomerTable([row]);
  const { container } = render(<TableRenderer table={table} shape={table.getTableShape()} data={[row]} />);
  const image = container.querySelector('img')!;
  expect(image.alt).toBe('');
  fireEvent.error(image);
  expect(screen.getByText('AB').getAttribute('aria-hidden')).toBe('true');
  expect(screen.getByText(row.name)).toBeTruthy();
});
