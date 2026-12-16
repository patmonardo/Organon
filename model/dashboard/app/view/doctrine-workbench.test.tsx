// @vitest-environment jsdom
import { readdirSync } from 'node:fs';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { catalog, doctrineCollection } from '@model/doctrine-catalog';
import { BaseFrameCatalog, reviewMatches } from '@data/schema/doctrine';
import { GET } from '../(controller)/doctrine/context/route';
import { DoctrineWorkbench } from './doctrine-workbench';

afterEach(() => { cleanup(); localStorage.clear(); });
const collection = doctrineCollection();
const click = (name: RegExp | string) => fireEvent.click(screen.getByRole('button', { name }));

it('covers every BaseFrame example exactly once and gives each lesson one current recording', () => {
  const examples = readdirSync('../../gds/examples').filter(f => /^dataset_bf_.*\.rs$/.test(f)).sort();
  expect(catalog.map(r => r.example + '.rs').sort()).toEqual(examples);
  const fixtures = readdirSync('../../gds/fixtures/collections/dataset/baseframe').sort();
  const lessons = collection.entries.filter(e => e.exemplar);
  expect(lessons.map(e => e.example + '.json').sort()).toEqual(fixtures);
  for (const e of lessons) {
    expect(e.lesson?.text).toContain(e.example + '.rs');
    expect(e.lesson?.text).toContain(e.fixture);
    expect(JSON.parse(e.evidence!)).toBeTruthy();
  }
  expect(BaseFrameCatalog.safeParse([...catalog, catalog[0]]).success).toBe(false);
  expect(BaseFrameCatalog.safeParse([{ ...catalog[0], exemplar: '../secrets' }]).success).toBe(false);
});

it('checks the GQL review against catalog positions and the Agent selection', async () => {
  expect(collection.current).toBe(true);
  expect(reviewMatches(catalog.toReversed(), collection.recorded)).toBe(false);
  const agent = await GET().json();
  expect(agent.current).toBe(true);
  expect(agent.context.facts.map((fact: { value: { example: string } }) => fact.value.example))
    .toEqual(catalog.map(e => e.example));
  expect(agent.recorded.review.map((item: { example: string }) => item.example))
    .toEqual(catalog.filter(e => !e.exemplar).map(e => e.example));
});

it('searches, adds examples in reading order, restores the list and exports only catalog fields', () => {
  const page = render(<DoctrineWorkbench collection={collection} />);
  click(/^Needs a lesson/);
  fireEvent.change(screen.getByLabelText('Topic'), { target: { value: 'Graph' } });
  fireEvent.change(screen.getByRole('searchbox'), { target: { value: 'reverse' } });
  expect(screen.getByRole('article').textContent).toContain('dataset_bf_link_gql');
  click('Add to reading list');
  click(/^Lessons/);
  click(/What counts as an observation/);
  expect(screen.getByRole('link', { name: /Explore in BaseFrame/ }).getAttribute('href')).toBe('/baseframe');
  click('Add to reading list');
  page.unmount();
  render(<DoctrineWorkbench collection={collection} />);
  click('Reading list · 2');
  const rows = within(screen.getByRole('region')).getAllByRole('button');
  expect(rows.map(b => b.textContent)).toEqual([expect.stringContaining('reverse'), expect.stringContaining('observation')]);
  const link = screen.getByRole('link', { name: /Export list/ });
  const list = JSON.parse(decodeURIComponent(link.getAttribute('href')!.split(',')[1]));
  expect(BaseFrameCatalog.parse(list).map(e => e.example)).toEqual(['dataset_bf_link_gql', 'dataset_bf_path_gql_surprisal']);
  click('Remove from list');
  expect(screen.getByRole('button', { name: 'Reading list · 1' })).toBeTruthy();
});

it('shows the verified review and preserves the empty first batch in the lesson', () => {
  render(<DoctrineWorkbench collection={collection} />);
  click('Review unpaired examples');
  expect(screen.getByRole('article').textContent).toContain(collection.recorded.review[0].example);
  click(/^Lessons/);
  click(/Does an empty batch/);
  const article = within(screen.getByRole('article'));
  expect(article.getByText('0')).toBeTruthy();
  expect(article.getByText('8 total')).toBeTruthy();
  expect(article.getByText('5 total')).toBeTruthy();
  click(/Can a Plan change batch/);
  expect(within(screen.getByRole('article')).getAllByText('10 total')).toHaveLength(2);
});
