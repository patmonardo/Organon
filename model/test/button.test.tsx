import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it, vi } from 'vitest';
import { defineButton } from '../src/schema/button';
import { ButtonRenderer, reactShapeAdapter } from '../src/graphics';

vi.mock('next/navigation', () => ({ useRouter: () => ({ refresh: vi.fn() }) }));

describe('React Button Shape', () => {
  it('routes the validated shape through the button renderer', () => {
    const shape = defineButton({ id: 'save', label: 'Save' });
    const element = reactShapeAdapter.render({ type: 'button', ...shape });
    const html = renderToStaticMarkup(element);
    expect(html).toContain('<button');
    expect(html).toContain('>Save</button>');
  });

  it('renders navigation as a link', () => {
    const shape = defineButton({ id: 'list', label: 'Contacts', href: '/contacts' });
    const html = renderToStaticMarkup(<ButtonRenderer shape={shape} />);
    expect(html).toContain('href="/contacts"');
    expect(html).toContain('>Contacts</a>');
  });

  it('renders a disabled button even when the shape includes a destination', () => {
    const shape = defineButton({ id: 'list', label: 'Contacts', href: '/contacts', disabled: true });
    const html = renderToStaticMarkup(<ButtonRenderer shape={shape} />);
    expect(html).toContain('<button');
    expect(html).toContain('disabled=""');
    expect(html).not.toContain('href=');
  });
});
