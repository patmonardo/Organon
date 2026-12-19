// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { BaseFrameStudies } from '@data/schema/baseframe';
import { studies } from '@model/baseframe';
import BaseFrame from '../(controller)/baseframe/page';
import { GET } from '../(controller)/baseframe/context/route';

afterEach(cleanup);
const click = (name: string | RegExp) => fireEvent.click(screen.getByRole('button', { name }));

it('follows a Link from a result cell through its role to the selected walk and Agent evidence', async () => {
  render(<BaseFrame />);
  expect(screen.getByText('Kernel recording · Doctrine 034')).toBeTruthy();
  expect(screen.getByRole('link', { name: 'GQL browser' }).getAttribute('href')).toBe('/analytics/gql');
  click(/^Node DataFrame/);
  click('first b, row 2');
  expect(screen.getByText('r.id → b')).toBeTruthy();
  click('Schema');
  expect(screen.getByRole('button', { name: 'first' }).getAttribute('aria-pressed')).toBe('true');
  click('second');
  expect(screen.getByText('s.id → a')).toBeTruthy();
  click('GQL');
  expect(screen.getByText(/MATCH \(t:Token\)-/)).toBeTruthy();
  click('Trace in Graph');
  expect(screen.getByRole('img', { name: 'runs to run via b, back via a' })).toBeTruthy();
  const href = screen.getByRole('link', { name: 'Agent context' }).getAttribute('href')!;
  const agent = await GET(new Request(new URL(href, 'http://localhost'))).json();
  expect(agent.selectedRow).toBe(1);
  expect(agent.context.facts[0].value.plan.columns).toEqual(studies.walks.plan.columns);
});

it('inspects Link expressions and independent Path traversals, resetting positions across studies', () => {
  render(<BaseFrame />);
  click(/^Link LazyFrame/);
  click('Same Token');
  expect(screen.getByText(/Equality excludes/)).toBeTruthy();
  click('Distinct Links');
  expect(screen.getByLabelText('Polars expressions').textContent).toContain('l1_id');
  const ops = () => within(screen.getByRole('group', { name: 'Operations' })).getAllByRole('button');
  const { plan } = studies.walks;
  const join = plan.lazy.findIndex(step => step.kind === 'Join');
  fireEvent.click(ops()[join]);
  expect(screen.getByLabelText('Polars expressions').textContent).toBe(plan.lazy[join].expressions.join('\n\n'));
  click(/^Path Plan/);
  expect(ops()).toHaveLength(plan.resolvedOps.length);
  fireEvent.click(ops().at(-1)!);
  click('Optimized');
  expect(ops()).toHaveLength(plan.optimizedOps.length);
  expect(ops()[0].getAttribute('aria-pressed')).toBe('true');
  fireEvent.click(ops().at(-1)!);
  click('Unigram surprisal');
  expect(ops()).toHaveLength(studies.surprisal.plan.resolvedOps.length);
  expect(screen.getByText('p').textContent).toContain('Float64');
  click(/^Link LazyFrame/);
  click('Probability');
  expect(screen.getByLabelText('Polars expressions').textContent).toContain('Float64');
  click('Surprisal');
  expect(screen.getByLabelText('Polars expressions').textContent).toContain('log(');
  click(/^Node DataFrame/);
  click('p 0.25, row 2');
  expect(screen.getByText('n / 8.0 → 0.25')).toBeTruthy();
  click('Trace in Graph');
  expect(screen.getByRole('button', { name: 't6 sing' }).getAttribute('aria-pressed')).toBe('true');
});

it('rejects stale output types, missing Series and inconsistent profile counts', () => {
  const changed = structuredClone(studies);
  changed.walks.plan.optimizedOps[0].fields[0].dtype = 'Int64';
  expect(BaseFrameStudies.safeParse(changed).success).toBe(false);
  const incomplete = structuredClone(studies);
  incomplete.surprisal.plan.columns.pop();
  expect(BaseFrameStudies.safeParse(incomplete).success).toBe(false);
  const stale = structuredClone(studies);
  stale.walks.sources.links[0].distinct = 0;
  expect(BaseFrameStudies.safeParse(stale).success).toBe(false);
});
