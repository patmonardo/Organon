// @vitest-environment jsdom
import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, render, screen } from '@testing-library/react';
import { LinkSchema } from '@graphics/schema/link';
import { renderLink } from './link';

afterEach(cleanup);

describe('Link', () => {
  it('keeps the Next destination and marks only the active page', () => {
    render(<>
      {renderLink({ label: 'List', href: '/contacts', active: true, icon: 'table' })}
      {renderLink({ label: 'Create', href: '/contacts/create', relation: 'action', icon: 'plus' })}
      {renderLink({ label: 'Context', href: '/contacts/context', relation: 'reference' })}
    </>);
    const [list, create, context] = screen.getAllByRole('link');
    expect(list.getAttribute('aria-current')).toBe('page');
    expect(list.querySelector('svg')?.getAttribute('aria-hidden')).toBe('true');
    expect(create.getAttribute('aria-current')).toBeNull();
    expect(create.getAttribute('href')).toBe('/contacts/create');
    expect(create.classList.contains('bg-action')).toBe(true);
    expect(context.getAttribute('href')).toBe('/contacts/context');
    expect(context.querySelector('svg')).toBeNull();
  });

  it('preserves encoded facts and validates link inputs before rendering', () => {
    const href = '/invoices/trace?fact=sdsl.PlanSpec%3Ainvoice.latest';
    render(renderLink({ href, label: 'Latest', icon: 'trace' }));
    expect(screen.getByRole('link', { name: 'Latest' }).getAttribute('href')).toBe(href);
    for (const bad of ['', 'javascript:alert(1)', 'data:text/html,unsafe', '//other.test/']) {
      expect(LinkSchema.safeParse({ href: bad, label: 'Example' }).success).toBe(false);
    }
    expect(LinkSchema.safeParse({ href, label: ' ' }).success).toBe(false);
    expect(LinkSchema.safeParse({ href, label: 'Unknown', icon: 'missing' }).success).toBe(false);
  });
});
