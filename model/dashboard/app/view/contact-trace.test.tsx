// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { contactTrace } from '@controller/contact-trace';
import { GET as schema } from '../(controller)/contacts/schema/route';
import { GET } from '../(controller)/contacts/trace/context/route';
import { ContactTraceView } from './contact-trace';

afterEach(cleanup);
const url = 'http://localhost/contacts/trace/context';

it('follows every declaration from its asserted event to the same fact as the schema endpoint', async () => {
  const { context } = await schema().json();
  expect(context.facts).toHaveLength(8);
  for (const fact of context.facts) {
    const response = await GET(new Request(url + '?fact=' + encodeURIComponent(fact.id)));
    expect(response.status).toBe(200);
    const trace = await response.json();
    expect(trace.query.query).toEqual({ fieldId: fact.id });
    expect(trace.query.count).toBe(1);
    expect(trace.event.kind).toBe(fact.type);
    expect(trace.query.facts[0].value).toEqual(trace.event.payload);
    expect(trace.fact.value).toEqual(trace.event.payload);
    expect(trace.fact).toEqual(fact);
    expect(trace.context.facts).toEqual(context.facts);
    expect(JSON.stringify(trace)).not.toContain('@example.');
  }
  for (const query of ['?fact=', '?fact=unknown', '?fact=x&fact=y']) {
    expect((await GET(new Request(url + query))).status).toBe(404);
  }
});

it('shows the actual email input beside its Agent declaration and read/write links', async () => {
  const trace = await (await GET(new Request(url))).json();
  render(<ContactTraceView trace={trace} />);
  const input = screen.getByLabelText('Email') as HTMLInputElement;
  expect(input.type).toBe('email');
  expect(input.required).toBe(true);
  expect(input.maxLength).toBe(254);
  expect(input.value).toBe('');
  expect(input.matches(':disabled')).toBe(true);
  expect(JSON.parse(screen.getByLabelText('Agent fact').textContent!)).toEqual(trace.fact.value);
  const links = within(screen.getByRole('region', { name: 'Feature access' })).getAllByRole('link');
  expect(links.map(link => link.textContent)).toEqual(['List', 'Search', 'Create', 'Edit']);
  fireEvent.click(screen.getByRole('button', { name: 'Middleware trace' }));
  fireEvent.click(screen.getByRole('button', { name: 'AgentController' }));
  expect(JSON.parse(screen.getByLabelText('AgentController', { selector: 'pre' }).textContent!)).toEqual(trace.query);
});

it('keeps semantic address distinct from textarea and Delete inspection separate from execution', () => {
  const { rerender } = render(<ContactTraceView trace={contactTrace('sdsl.FeatureSpec:contact.address')!} />);
  expect(screen.getByLabelText('Address (optional)').tagName).toBe('TEXTAREA');
  expect(JSON.parse(screen.getByLabelText('Agent fact').textContent!).kind).toBe('address');
  rerender(<ContactTraceView trace={contactTrace('sdsl.PlanSpec:contact.delete')!} />);
  expect(screen.getByText('Delete uses the bound record ID only.')).toBeTruthy();
  expect(screen.queryByRole('button', { name: /delete/i })).toBeNull();
});
