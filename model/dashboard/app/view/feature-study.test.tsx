// @vitest-environment jsdom
import { afterEach, expect, it } from 'vitest';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { FeatureStudy, featureCase } from '@data/schema/feature-study';
import { exercise, fixture, lesson, study } from '@model/feature-study';
import Features from '../(controller)/doctrine/features/page';
import { GET } from '../(controller)/doctrine/features/context/route';
import Documents from '../(controller)/doctrine/documents/page';

afterEach(cleanup);
const click = (name: string | RegExp) => fireEvent.click(screen.getByRole('button', { name }));
const context = 'http://localhost/doctrine/features/context';

it('connects the MetaFrame reading list to its Rust recording', () => {
  render(<Documents />);
  click(/MetaFrame/);
  fireEvent.click(screen.getByText(/How far does a refusal/));
  expect(screen.getByRole('link', { name: 'Explore the Feature study' }).getAttribute('href')).toBe('/doctrine/features');
  expect(lesson.text).toContain(exercise.example + '.rs');
  expect(lesson.text).toContain(fixture);
});

it('distinguishes the first disagreement from its consequences and keeps independent columns', () => {
  render(<Features />);
  expect(screen.getByText('Conflicting unit')).toBeTruthy();
  expect(screen.getByText('Needs double')).toBeTruthy();
  expect(screen.getByText('Needs quad')).toBeTruthy();
  const table = within(screen.getByRole('table'));
  const headings = () => table.getAllByRole('columnheader').map(cell => cell.textContent);
  expect(headings()).toEqual(['value', 'plus']);
  click(/^plus /);
  expect(headings()).toEqual(['value', 'double', 'quad']);
  click(/^report /);
  expect(headings()).toEqual(['value', 'plus', 'double', 'quad']);
  click('Restore all');
  expect(headings()).toEqual(['value', 'plus', 'double', 'quad', 'report']);
  expect(screen.getByRole('button', { name: /report .*Gives 11/ })).toBeTruthy();
});

it('shows exactly the same row in the network, result table and Agent facts in all 15 selections', async () => {
  render(<Features />);
  for (const key of ['none', 'double', 'plus', 'quad', 'report']) {
    click(key === 'none' ? 'Restore all' : new RegExp('^' + key + ' '));
    const run = featureCase(study, key)!;
    for (const input of [1, 2, 3]) {
      click('Follow input ' + input);
      const href = screen.getByRole('link', { name: 'Agent evidence' }).getAttribute('href')!;
      const agent = await GET(new Request(new URL(href, context))).json();
      expect(agent.selected).toEqual(run);
      expect(agent.row.value).toBe(input);
      expect(agent.context.facts).toHaveLength(4);
      for (const { value: fact } of agent.context.facts) {
        const column = run.columns.find(c => c.name === fact.feature);
        const button = screen.getByRole('button', { name: new RegExp('^' + fact.feature + ' ') });
        expect(fact.input).toBe(input);
        if (column) {
          expect(fact.value).toBe(column.values[input - 1]);
          expect(button.textContent).toContain('Gives ' + fact.value);
          expect(fact.refusal).toBeNull();
        } else {
          expect(fact).not.toHaveProperty('value');
          expect(fact.refusal.feature).toBe(fact.feature);
          expect(button.textContent).toContain(fact.feature === key ? 'Conflict' : 'Blocked');
        }
      }
    }
  }
});

it('rejects ambiguous or unknown selections and inconsistent evidence', () => {
  for (const query of ['conflict=bad', 'conflict=none&conflict=quad', 'input=1&input=2', 'input=0', 'input=02']) {
    expect(GET(new Request(context + '?' + query)).status).toBe(400);
  }
  const stale = structuredClone(study);
  featureCase(stale, 'double')!.downstream.pop();
  expect(FeatureStudy.safeParse(stale).success).toBe(false);
  const changed = structuredClone(study);
  featureCase(changed, 'report')!.columns[1].values[0] = 100;
  expect(FeatureStudy.safeParse(changed).success).toBe(false);
});
