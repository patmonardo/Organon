// @vitest-environment jsdom
import { readFileSync } from 'node:fs';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { CorpusStudy, LanguageStudy, LogicStudy } from '@data/schema/logic-study';
import { logicExercises } from '@model/analytics-readings';
import { logicStudy } from '@model/logic-study';
import Study from '../(controller)/doctrine/logicframe/[component]/page';
import { GET } from '../(controller)/doctrine/logicframe/[component]/context/route';

afterEach(cleanup);

it.each([
  ['corpus', 'original', '9 accepted', 'refused'],
  ['corpus', 'revised', '10 accepted', 'accepted'],
  ['language', 'unassessed', 'null', 'unassessed'],
  ['language', 'café', 'false', 'café'],
  ['language', 'judgment', 'true', 'judgment'],
  ['logic', 'all', 'all x.Long(x)', 'A counterexample · café'],
  ['logic', 'exists', 'exists x.Long(x)', 'A witness · judgment'],
])('shares the selected %s evidence for %s with the Agent', async (component, select, result, detail) => {
  const params = Promise.resolve({ component });
  render(await Study({ params, searchParams: Promise.resolve({ select }) }));
  expect(screen.getByRole('region', { name: 'Recorded result' }).textContent).toContain(result);
  expect(screen.getByRole('main').textContent).toContain(detail);
  const href = screen.getByRole('link', { name: 'Agent evidence' }).getAttribute('href')!;
  const agent = await (await GET(new Request(new URL(href, 'http://localhost')), { params })).json();
  expect(agent.selected).toBe(select);
  const fact = agent.context.facts[0].value;
  expect(fact).toEqual(logicStudy(component, select)?.evidence);
  if (component === 'language') {
    expect(String(fact.row.decision)).toBe(result);
    expect(screen.getByText(fact.row.source)).toBeTruthy();
  } else if (component === 'corpus') {
    expect(fact.verdict.accepted + fact.verdict.refused).toBe(fact.annotations);
    expect(fact.verdict.guideline === fact.pinned).toBe(select === 'original');
  } else {
    expect(fact.claim.truth).toBe(select === 'exists');
    expect(detail).toContain(fact.decisive.text);
  }
});

it('keeps the lessons paired with their producers and rejects inconsistent evidence', () => {
  const recordings = logicExercises.map(({ slug, example }) => {
    const { lesson, fixture } = logicStudy(slug)!;
    expect(lesson.text).toContain(example + '.rs');
    expect(lesson.text).toContain(fixture);
    return JSON.parse(readFileSync('../../gds/fixtures.old/' + fixture, 'utf8'));
  });
  const [corpus, language, logic] = recordings;
  corpus.revised.stale = [];
  expect(CorpusStudy.safeParse(corpus).success).toBe(false);
  language.rows.find((r: { decision: boolean | null }) => r.decision === null).decision = false;
  expect(LanguageStudy.safeParse(language).success).toBe(false);
  logic.claims[0].truth = true;
  expect(LogicStudy.safeParse(logic).success).toBe(false);
});

it('rejects ambiguous selections and unknown studies before opening files', async () => {
  for (const [component, query] of [['other', ''], ['logic', 'select=all&select=exists'], ['language', 'select=unknown']]) {
    const params = Promise.resolve({ component });
    expect((await GET(new Request('http://localhost/context?' + query), { params })).status).toBe(400);
  }
});

it('keeps a withheld judgment distinct from both Boolean results in the Language comparison', async () => {
  const params = Promise.resolve({ component: 'language' });
  render(await Study({ params, searchParams: Promise.resolve({}) }));
  const href = screen.getByRole('link', { name: 'Agent evidence' }).getAttribute('href')!;
  const agent = await (await GET(new Request(new URL(href, 'http://localhost')), { params })).json();
  const { row, comparison } = agent.context.facts[0].value;
  expect(comparison.map((r: { decision: boolean | null }) => r.decision)).toEqual([false, true, null]);
  for (const item of comparison) {
    const link = screen.getByRole('link', { name: item.text });
    expect(link.textContent).toBe(item.text + String(item.decision));
    expect(link.getAttribute('aria-current') === 'page').toBe(item.id === row.id);
  }
});
