// @vitest-environment jsdom
import { readdirSync } from 'node:fs';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { catalog, doctrineCollection } from '@model/doctrine-catalog';
import { BaseFrameCatalog, reviewMatches, SentenceStudy } from '@data/schema/doctrine';
import { GET } from '../(controller)/doctrine/context/route';
import { DoctrineWorkbench } from './doctrine-workbench';

afterEach(() => { cleanup(); localStorage.clear(); });
const collection = doctrineCollection();
const click = (name: RegExp | string) => fireEvent.click(screen.getByRole('button', { name }));

it('accounts for each archived BaseFrame study and pairs each Workbench lesson with its recording', () => {
  const examples = readdirSync('../../gds/examples.old').filter(f => /^dataset_bf_.*\.rs$/.test(f)).sort();
  // Studio's BIBFRAME study has its own RDF source and compressed Hubs recording.
  expect([...catalog.map(r => r.example + '.rs'), 'dataset_bf_rdf.rs'].sort()).toEqual(examples);
  const fixtures = readdirSync('../../gds/fixtures.old/collections/dataset/baseframe')
    .filter(f => f.endsWith('.json')).sort();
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
  const agent = await GET(new Request('http://localhost/doctrine/context')).json();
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
  expect(screen.getByRole('link', { name: /Explore in Analytics/ }).getAttribute('href')).toBe('/analytics#studies');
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

it('opens the exact lesson named by the panel and gives the Agent its principle', async () => {
  const example = 'dataset_bf_path_gql_surprisal';
  render(<DoctrineWorkbench collection={collection} initial={example} />);
  expect(screen.getByRole('article').id).toBe('reading');
  const principle = collection.entries.find(row => row.example === example)!.lesson!.principle;
  expect(screen.getByRole('article').textContent).toContain(principle);
  const patterns = screen.getByText('GQL patterns from the lesson').parentElement!;
  const queries = Array.from(patterns.querySelectorAll('pre'), block => block.textContent);
  expect(queries).toEqual(expect.arrayContaining([
    expect.stringContaining('HAS_LEMMA'),
    expect.stringContaining('count(t.word)'),
    expect.stringContaining('count(b.id)'),
  ]));
  const agent = async () => {
    const href = screen.getByRole('link', { name: 'Agent context' }).getAttribute('href')!;
    return GET(new Request(new URL(href, 'http://localhost'))).json();
  };
  expect((await agent()).selected).toMatchObject({ example, principle });
  click(/Which BaseFrame examples/);
  expect((await agent()).selected.example).toBe('dataset_bf_framing_curation');
  for (const query of ['example=../secret', 'example=' + example + '&example=' + example]) {
    expect(GET(new Request('http://localhost/doctrine/context?' + query)).status).toBe(404);
  }
});

it('counts the same recorded graph by Links and Tokens and opens the right lesson', async () => {
  render(<DoctrineWorkbench collection={collection} />);
  const agent = await GET(new Request('http://localhost/doctrine/context')).json();
  expect(agent.featured.units.Links.map((row: { token: string }) => row.token)).toEqual(['t1', 't1', 't2']);
  expect(agent.featured.units.Tokens).toHaveLength(2);
  click('Count observations');
  expect(screen.getByText(/2 of 3 Links/)).toBeTruthy();
  click('Count Tokens');
  expect(screen.getByText(/1 of 2 Tokens/)).toBeTruthy();
  click('Read Exemplar 034');
  expect(screen.getByRole('article').textContent).toContain(agent.featured.example);
  expect(screen.getByRole('link', { name: 'Why does WCC wait?' }).getAttribute('href'))
    .toBe('/doctrine/shell?component=wcc#referral-plans');
});

it('opens recorded investigations from the gallery even when the current search is empty', () => {
  render(<DoctrineWorkbench collection={collection} />);
  fireEvent.change(screen.getByRole('searchbox'), { target: { value: 'missing question' } });
  click(/Follow a row/);
  click('Default batch 3, row 7');
  expect(screen.getByRole('button', { name: 'Plan batch 2, row 7' }).getAttribute('aria-pressed')).toBe('true');
  click(/Look past an empty batch/);
  expect(screen.getByText(/No score passed/)).toBeTruthy();
  click('Filtered batch 2, 3 rows');
  expect(screen.getByText(/ID 4 → 21/)).toBeTruthy();
  click(/Study the collection/);
  click('All examples');
  expect(screen.getByText(/dark squares/)).toBeTruthy();
  click('Query result');
  expect(screen.getByText(/Outlines mark/)).toBeTruthy();
});

it('keeps sentence and candidate independent and shows the Agent the same three Links', async () => {
  render(<DoctrineWorkbench collection={collection} />);
  for (const [sentence, verb, attested, links] of [
    ['Birds sing.', 'fly', false, ['p1', 'a2', 'r1']],
    ['Birds fly.', 'fly', true, ['p2', 'a2', 'r2']],
    ['Birds fly.', 'sing', false, ['p2', 'a1', 'r2']],
    ['Birds sing.', 'sing', true, ['p1', 'a1', 'r1']],
  ] as const) {
    click(sentence);
    click(verb);
    expect(screen.getByText('“' + verb + '” ' + (attested ? 'appears in this sentence' : 'is only a candidate here'))).toBeTruthy();
    const href = screen.getByRole('link', { name: 'Agent evidence' }).getAttribute('href')!;
    const agent = await GET(new Request(new URL(href, 'http://localhost'))).json();
    expect(agent.reading).toMatchObject({ sentence: { text: sentence }, candidate: { text: verb }, attested });
    expect(agent.context.facts.map((f: { value: { id: string } }) => f.value.id)).toEqual(links);
    const [p, a, r] = agent.context.facts.map((f: { value: object }) => f.value);
    expect(p.source).toBe(r.source);
    expect(p.target).toBe(a.source);
    expect(a.target === r.target).toBe(attested);
  }
  click('Count observations');
  click('Test a verb');
  expect(screen.getByRole('button', { name: 'sing' }).getAttribute('aria-pressed')).toBe('true');
  click('Read Exemplar 036');
  const article = screen.getByRole('article');
  expect(article.textContent).toContain('dataset_bf_path_gql_scope');
  expect(article.querySelector('pre')?.textContent).not.toContain('WHERE EXISTS');
  expect(within(article).getAllByText('fly · a2')).toHaveLength(2);
  fireEvent.click(within(article).getByRole('checkbox'));
  expect(article.querySelector('pre')?.textContent).toContain('WHERE EXISTS');
  expect(within(article).getByText('fly · r2')).toBeTruthy();
  expect(within(article).getByText('sing · r1')).toBeTruthy();
});

it('rejects a mislabeled witness and invalid or ambiguous Agent selections', () => {
  const study = structuredClone(collection.language.study);
  study.sentences[0].verbId = study.sentences[1].verbId;
  expect(SentenceStudy.safeParse(study).success).toBe(false);
  const url = 'http://localhost/doctrine/context?example=dataset_bf_path_gql_scope';
  for (const query of ['sentence=s1', 'verb=v2', 'sentence=s1&verb=v3',
    'sentence=s1&sentence=s2&verb=v2', 'sentence=s1&verb=v2&verb=v1']) {
    expect(GET(new Request(url + '&' + query)).status).toBe(400);
  }
});
